import json
import os
import socket
import struct
from types import SimpleNamespace

import pytest

from vpn4hound.tunnel import config, crypto
from vpn4hound.tunnel.server import Server, invoking_user, IP_PKTINFO, IPV6_PKTINFO


class WirePeer:
    """Test-only peer messages; no client launcher, TUN setup or route logic."""
    def __init__(self, cfg, sock):
        self.private = crypto.unb64(cfg["private_key"])
        self.server_public = crypto.unb64(cfg["server_public_key"])
        self.sock, self.session, self.pending = sock, None, None

    def start_handshake(self):
        self.pending = crypto.Initiator(self.private, self.server_public)
        self.sock.send(self.pending.create())

    def on_udp(self, data):
        self.session = self.pending.consume(data)

    def on_tun(self, packet):
        self.sock.send(self.session.encrypt(packet))


class FakeSock:
    def __init__(self):
        self.out = []

    def sendto(self, d, a):
        self.out.append((d, a))

    def send(self, d):
        self.out.append((d, None))


def ip_packet(src, dst, payload=b"x" * 8):
    import ipaddress
    n = 20 + len(payload)
    hdr = bytes([0x45, 0]) + n.to_bytes(2, "big") + bytes(8) + ipaddress.ip_address(src).packed + ipaddress.ip_address(dst).packed
    return hdr[:12] + hdr[12:] + payload


def setup(tmp_path, monkeypatch):
    monkeypatch.setenv("VPN4HOUND_HOME", str(tmp_path))
    config.init_server()
    cli_cfg = config.add_peer("phone", "127.0.0.1:51821")
    r, w = os.pipe()
    srv_sock, cli_sock = FakeSock(), FakeSock()
    srv = Server(config.load(), w, srv_sock)
    cli = WirePeer(cli_cfg, cli_sock)
    cli.start_handshake()
    srv.on_udp(cli_sock.out[-1][0], ("1.2.3.4", 5555))
    cli.on_udp(srv_sock.out[-1][0])
    return srv, cli, srv_sock, cli_sock, r


def test_full_path_and_antispoof(tmp_path, monkeypatch):
    srv, cli, srv_sock, cli_sock, r = setup(tmp_path, monkeypatch)
    assert cli.session and srv.peers
    good = ip_packet("10.77.0.2", "8.8.8.8")
    cli.on_tun(good)
    srv.on_udp(cli_sock.out[-1][0], ("1.2.3.4", 5555))
    assert os.read(r, 100) == good  # llegó al TUN del servidor
    spoof = ip_packet("10.77.0.99", "8.8.8.8")
    cli.on_tun(spoof)
    srv.on_udp(cli_sock.out[-1][0], ("1.2.3.4", 5555))
    os.set_blocking(r, False)
    try:
        assert os.read(r, 100) == b""
    except BlockingIOError:
        pass  # descartado


def test_desktop_invoking_uid_is_recognized(monkeypatch):
    """Polkit's uid handoff must start the capture child like sudo does."""
    import pwd

    uid = os.getuid()
    monkeypatch.delenv("SUDO_UID", raising=False)
    monkeypatch.delenv("VPN4HOUND_UID", raising=False)
    monkeypatch.setenv("SNIFF4HOUND_INVOKING_UID", str(uid))
    assert invoking_user() == (uid, pwd.getpwuid(uid).pw_dir)


def test_return_path(tmp_path, monkeypatch):
    srv, cli, srv_sock, cli_sock, r = setup(tmp_path, monkeypatch)
    reply = ip_packet("8.8.8.8", "10.77.0.2")
    srv.on_tun(reply)
    d, addr = srv_sock.out[-1]
    assert addr == ("1.2.3.4", 5555)
    assert cli.session.decrypt(d) == reply
    assert srv.status()["peers"][0]["tx"] == len(reply)


def test_peer_reload_preserves_sessions_and_revokes_removed_peer(tmp_path, monkeypatch):
    srv, cli, srv_sock, cli_sock, _r = setup(tmp_path, monkeypatch)
    existing = next(iter(srv.peers.values()))
    session = existing.session
    config.add_peer("new", "127.0.0.1:51821")
    srv.reload_peers(config.load())
    assert len(srv.peers) == 2
    assert srv.peers[existing.pub] is existing
    assert existing.session is session
    assert srv.by_idx
    config.remove_peer(existing.name)
    srv.reload_peers(config.load())
    assert existing.pub not in srv.peers
    assert not srv.by_idx


def test_peer_rotation_keeps_old_session_during_dual_key_window(tmp_path, monkeypatch):
    srv, old_cli, srv_sock, old_sock, _r = setup(tmp_path, monkeypatch)
    old_idx = next(iter(srv.peers.values())).session.local_idx
    rotated = config.rotate_peer("phone", grace=60)
    srv.reload_peers(config.load())
    assert old_idx in srv.by_idx
    new_sock = FakeSock()
    new_cli = WirePeer(rotated, new_sock)
    new_cli.start_handshake()
    srv.on_udp(new_sock.out[-1][0], ("1.2.3.4", 5556))
    new_cli.on_udp(srv_sock.out[-1][0])
    assert new_cli.session and next(iter(srv.peers.values())).session.local_idx in srv.by_idx
    assert old_idx in srv.by_idx


def test_unauthorized_peer_ignored(tmp_path, monkeypatch):
    srv, *_ = setup(tmp_path, monkeypatch)
    priv, pub = crypto.generate_keypair()
    msg = crypto.Initiator(crypto.unb64(priv), crypto.unb64(config.load()["public_key"])).create()
    n = len(srv.by_idx)
    srv.on_udp(msg, ("9.9.9.9", 1))
    assert len(srv.by_idx) == n


def test_ipv6_and_garbage_are_dropped_quietly(tmp_path, monkeypatch):
    srv, cli, srv_sock, cli_sock, r = setup(tmp_path, monkeypatch)
    for junk in (b"\x60" + bytes(39), b"\x45", b"abc"):
        cli.on_tun(junk)
        srv.on_udp(cli_sock.out[-1][0], ("1.2.3.4", 5555))
    srv.on_udp(b"\x03", ("1.2.3.4", 1))
    srv.on_udp(b"\x01" + bytes(10), ("1.2.3.4", 1))
    os.set_blocking(r, False)
    try:
        assert os.read(r, 10) == b""
    except BlockingIOError:
        pass


def test_rekey_keeps_traffic_flowing(tmp_path, monkeypatch):
    srv, cli, srv_sock, cli_sock, r = setup(tmp_path, monkeypatch)
    old = cli.session
    cli.start_handshake()                              # lo que hace el cliente a los 120 s
    srv.on_udp(cli_sock.out[-1][0], ("1.2.3.4", 5555))
    in_flight = old.encrypt(ip_packet("10.77.0.2", "8.8.8.8"))  # paquete cifrado con la sesión vieja
    cli.on_udp(srv_sock.out[-1][0])
    assert cli.session is not old
    srv.on_udp(in_flight, ("1.2.3.4", 5555))           # la sesión previa sigue aceptándose
    cli.on_tun(ip_packet("10.77.0.2", "8.8.4.4"))      # y la nueva funciona
    srv.on_udp(cli_sock.out[-1][0], ("1.2.3.4", 5555))
    os.set_blocking(r, False)
    assert len(os.read(r, 4096)) == 2 * 28
    srv.on_tun(ip_packet("8.8.8.8", "10.77.0.2"))
    assert cli.session.decrypt(srv_sock.out[-1][0])


def test_transport_health_counts_only_valid_assigned_peer_packets(tmp_path, monkeypatch):
    srv, cli, _srv_sock, cli_sock, read_fd = setup(tmp_path, monkeypatch)
    def packet(src, dst, protocol, payload):
        raw = bytearray(ip_packet(src, dst, payload))
        raw[9] = protocol
        return bytes(raw)
    def send(raw):
        cli.on_tun(raw)
        srv.on_udp(cli_sock.out[-1][0], ("1.2.3.4", 5555))
    query = (12345).to_bytes(2, "big") + (53).to_bytes(2, "big") + (20).to_bytes(2, "big") + bytes(2) + b"\x12\x34\x01\x00" + bytes(8)
    reply = (53).to_bytes(2, "big") + (12345).to_bytes(2, "big") + (20).to_bytes(2, "big") + bytes(2) + b"\x12\x34\x81\x80" + bytes(8)
    syn, synack = bytearray(20), bytearray(20)
    syn[13], synack[13] = 0x02, 0x12
    try:
        send(packet("10.77.0.99", "192.0.2.53", 17, query))
        assert srv.traffic["spoofRejected"] == 1 and srv.traffic["dnsQueries"] == 0
        send(packet("10.77.0.2", "192.0.2.53", 17, query))
        srv.on_tun(packet("192.0.2.53", "10.77.0.2", 17, reply))
        send(packet("10.77.0.2", "192.0.2.1", 6, syn))
        srv.on_tun(packet("192.0.2.1", "10.77.0.2", 6, synack))
        srv.on_tun(packet("192.0.2.1", "10.77.0.2", 1, b"\x03\x01" + bytes(6)))
        fragment = bytearray(packet("10.77.0.2", "192.0.2.53", 17, query))
        fragment[7] = 1
        send(bytes(fragment))
        assert {key: srv.traffic[key] for key in ("dnsQueries", "dnsReplies", "tcpSyn", "tcpSynAck", "icmpErrors")} == {
            "dnsQueries": 1, "dnsReplies": 1, "tcpSyn": 1, "tcpSynAck": 1, "icmpErrors": 1}
        assert srv.status()["started"] <= srv.status()["updated"]
    finally:
        os.close(read_fd)
        os.close(srv.tun_fd)


def test_malformed_ipv4_header_lengths_are_rejected():
    from vpn4hound.tunnel.server import ipv4_addrs
    good = ip_packet("10.77.0.2", "192.0.2.1")
    assert ipv4_addrs(good)
    for header, length in ((0x44, 28), (0x4f, 28), (0x45, 0), (0x45, 19), (0x45, 29)):
        raw = bytearray(good)
        raw[0] = header
        raw[2:4] = length.to_bytes(2, "big")
        assert ipv4_addrs(raw) is None


@pytest.mark.parametrize("interface,expected", [(1, 0), (7, 7)])
def test_transport_preserves_received_source_and_physical_interface(interface, expected):
    route = struct.pack("=I4s4s", interface, socket.inet_aton("192.0.2.1"), socket.inet_aton("192.0.2.1"))
    srv = object.__new__(Server)
    srv.loopback_index = 1
    srv.sock = SimpleNamespace(recvmsg=lambda *_: (b"fixture", [(socket.IPPROTO_IP, IP_PKTINFO, route)], 0, ("192.0.2.2", 5555)))
    packet, address, selected = srv._receive_udp()
    assert packet == b"fixture" and address == ("192.0.2.2", 5555)
    assert struct.unpack("=I4s4s", selected) == (expected, socket.inet_aton("192.0.2.1"), bytes(4))


@pytest.mark.parametrize("interface,expected", [(1, 0), (7, 7)])
def test_ipv6_transport_preserves_received_source_and_physical_interface(interface, expected):
    local = socket.inet_pton(socket.AF_INET6, "2001:db8::1")
    route = struct.pack("=16sI", local, interface)
    srv = object.__new__(Server)
    srv.loopback_index = 1
    srv.sock = SimpleNamespace(recvmsg=lambda *_: (b"fixture", [(socket.IPPROTO_IPV6, IPV6_PKTINFO, route)], 0,
                                                                ("2001:db8::2", 5555, 0, 0)))
    packet, address, selected = srv._receive_udp()
    assert packet == b"fixture" and address[:2] == ("2001:db8::2", 5555)
    assert selected[:2] == (socket.IPPROTO_IPV6, IPV6_PKTINFO)
    assert struct.unpack("=16sI", selected[2]) == (local, expected)


def test_ipv6_authenticated_route_is_used_for_reply(tmp_path, monkeypatch):
    srv, cli, server_sock, client_sock, read_fd = setup(tmp_path, monkeypatch)
    messages = []
    server_sock.sendmsg = lambda buffers, ancillary, flags, address: (messages.append((ancillary, address)),
                                                                      server_sock.out.append((buffers[0], address)))
    route = (socket.IPPROTO_IPV6, IPV6_PKTINFO,
             struct.pack("=16sI", socket.inet_pton(socket.AF_INET6, "2001:db8::1"), 4))
    endpoint = ("2001:db8::2", 5555, 0, 0)
    try:
        cli.start_handshake()
        srv.on_udp(client_sock.out[-1][0], endpoint, route)
        cli.on_udp(server_sock.out[-1][0])
        assert messages[-1] == ([route], endpoint)
    finally:
        os.close(read_fd)
        os.close(srv.tun_fd)


@pytest.mark.parametrize("flags,ancillary", [(socket.MSG_CTRUNC, []), (socket.MSG_TRUNC, []), (0, [])])
def test_missing_or_truncated_transport_metadata_is_rejected(flags, ancillary):
    srv = object.__new__(Server)
    srv.sock = SimpleNamespace(recvmsg=lambda *_: (b"fixture", ancillary, flags, ("192.0.2.2", 5555)))
    with pytest.raises(ValueError):
        srv._receive_udp()


def test_only_authenticated_roaming_changes_transport_egress(tmp_path, monkeypatch):
    srv, cli, server_sock, client_sock, read_fd = setup(tmp_path, monkeypatch)
    messages = []
    def sendmsg(buffers, ancillary, flags, address):
        messages.append((ancillary, address))
        server_sock.out.append((buffers[0], address))
    server_sock.sendmsg = sendmsg
    first = struct.pack("=I4s4s", 3, socket.inet_aton("192.0.2.1"), bytes(4))
    second = struct.pack("=I4s4s", 4, socket.inet_aton("198.51.100.1"), bytes(4))
    try:
        cli.start_handshake()
        srv.on_udp(client_sock.out[-1][0], ("192.0.2.2", 5555), first)
        cli.on_udp(server_sock.out[-1][0])
        peer = next(iter(srv.peers.values()))
        assert peer.transport_route == first
        assert messages[-1] == ([(socket.IPPROTO_IP, IP_PKTINFO, first)], ("192.0.2.2", 5555))
        keepalive = cli.session.encrypt(b"")
        corrupted = keepalive[:-1] + bytes([keepalive[-1] ^ 1])
        srv.on_udp(corrupted, ("198.51.100.2", 6666), second)
        assert peer.transport_route == first and peer.endpoint == ("192.0.2.2", 5555)
        srv.on_udp(keepalive, ("198.51.100.2", 6666), second)
        assert peer.transport_route == second and peer.endpoint == ("198.51.100.2", 6666)
        reply = ip_packet("203.0.113.1", "10.77.0.2")
        srv.on_tun(reply)
        assert messages[-1] == ([(socket.IPPROTO_IP, IP_PKTINFO, second)], ("198.51.100.2", 6666))
        assert cli.session.decrypt(server_sock.out[-1][0]) == reply
    finally:
        os.close(read_fd)
        os.close(srv.tun_fd)


def test_captured_msg1_is_rejected_after_server_restart(tmp_path, monkeypatch):
    srv, cli, srv_sock, cli_sock, _r = setup(tmp_path, monkeypatch)
    captured = cli_sock.out[0][0]  # Msg1 an attacker could have recorded
    restarted_sock = FakeSock()
    restarted = Server(config.load(), os.pipe()[1], restarted_sock)  # fresh process state, same config dir
    restarted.on_udp(captured, ("6.6.6.6", 9))
    assert not restarted_sock.out and not restarted.by_idx
    assert restarted.traffic["handshakesRejected"] == 1 and restarted.traffic["handshakesAccepted"] == 0
    assert next(iter(restarted.peers.values())).endpoint is None  # the attacker could not hijack the endpoint


def test_msg1_flood_is_rate_limited_before_any_crypto(tmp_path, monkeypatch):
    srv, *_ = setup(tmp_path, monkeypatch)
    calls = []
    monkeypatch.setattr(crypto, "respond", lambda *a, **k: calls.append(1) or (_ for _ in ()).throw(crypto.HandshakeError("x")))
    for _ in range(50):
        srv.on_udp(bytes([crypto.MSG_INIT]) + os.urandom(100), ("7.7.7.7", 1))
    assert 8 <= len(calls) <= 12  # per-IP burst (10), not 50
    srv.on_udp(bytes([crypto.MSG_INIT]) + os.urandom(100), ("8.8.4.4", 1))  # another source still served
    assert len(calls) > 8 and srv.traffic["handshakesRejected"] >= 50


def test_unauthenticated_flood_does_not_starve_a_known_peer(tmp_path, monkeypatch):
    srv, cli, srv_sock, cli_sock, _r = setup(tmp_path, monkeypatch)
    for i in range(1000):  # junk from many (possibly spoofed) sources exhausts the global budget
        srv.on_udp(bytes([crypto.MSG_INIT]) + os.urandom(100), (f"10.{i // 250}.{i % 250}.9", 1))
    assert srv.init_buckets["*"][0] < 1
    cli.start_handshake()  # the authenticated peer re-handshakes from its known endpoint
    srv.on_udp(cli_sock.out[-1][0], ("1.2.3.4", 5555))
    assert srv.traffic["handshakesAccepted"] == 2
    assert len(srv.init_buckets) <= 4096


def test_status_json_is_private_to_root_and_the_operator(tmp_path, monkeypatch):
    from vpn4hound.tunnel import server as server_module
    srv, *_ = setup(tmp_path, monkeypatch)
    run = tmp_path / "run"
    run.mkdir()
    os.chmod(run, 0o755)  # directory left by an older version
    (run / "status.json.tmp").write_text("{}")
    os.chmod(run / "status.json.tmp", 0o644)
    chowned = []
    monkeypatch.setenv("VPN4HOUND_RUN", str(run))
    monkeypatch.setattr(server_module, "invoking_user", lambda: (1234, "/home/operator"))
    monkeypatch.setattr(server_module, "_chown", lambda path, uid: chowned.append((os.path.basename(path), uid)))
    srv.write_status()
    assert (run.stat().st_mode & 0o777, (run / "status.json").stat().st_mode & 0o777) == (0o711, 0o600)
    assert chowned == [("status.json.tmp", 1234)]
    assert json.loads((run / "status.json").read_text())["peers"][0]["name"] == "phone"

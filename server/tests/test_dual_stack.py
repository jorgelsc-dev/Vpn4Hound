import ipaddress
import os

from vpn4hound import policy
from vpn4hound.tunnel import config
from vpn4hound.tunnel.packet import parse_packet
from test_server_logic import setup


def ipv6_packet(src="fd00:77::2", dst="2001:db8::1", proto=17, sport=40000, dport=53, payload=b""):
    transport = sport.to_bytes(2, "big") + dport.to_bytes(2, "big") + bytes(8) + payload
    return (bytes([0x60, 0, 0, 0]) + len(transport).to_bytes(2, "big") + bytes([proto, 64])
            + ipaddress.IPv6Address(src).packed + ipaddress.IPv6Address(dst).packed + transport)


def test_ipv6_parser_handles_transport_and_extension_headers():
    raw = ipv6_packet()
    info = parse_packet(raw)
    assert info and info.family == 6 and str(info.src) == "fd00:77::2" and info.protocol == 17
    assert info.transport_offset == 40 and not info.fragmented

    extension = bytes([17, 0]) + bytes(6)
    raw = bytes([0x60, 0, 0, 0]) + (len(extension) + len(ipv6_packet()[40:])).to_bytes(2, "big") + bytes([0, 64])
    raw += ipaddress.IPv6Address("fd00:77::2").packed + ipaddress.IPv6Address("2001:db8::1").packed
    raw += extension + ipv6_packet()[40:]
    info = parse_packet(raw)
    assert info and info.protocol == 17 and info.transport_offset == 48


def test_ipv6_parser_rejects_truncated_or_unbounded_extension_chain():
    assert parse_packet(b"\x60" + bytes(38)) is None
    extension = bytes([0, 31]) + bytes(6)  # claims 256 bytes, but only 8 are present
    raw = bytes([0x60, 0, 0, 0]) + len(extension).to_bytes(2, "big") + bytes([0, 64])
    raw += bytes(32) + extension
    assert parse_packet(raw) is None


def test_policy_matches_ipv6_destination_and_ports():
    packet = ipv6_packet(proto=6, dport=443)
    compiled = policy.compile_policy({"default": "allow", "rules": [
        {"id": "block-v6-web", "action": "drop", "dst": ["2001:db8::/32"], "proto": ["tcp"], "ports": [[443, 443]]}
    ]})
    assert policy.Enforcer(compiled).decide("phone", packet) == (False, "block-v6-web")


def test_dual_stack_peer_config_allocates_ipv6_without_changing_ipv4(tmp_path, monkeypatch):
    monkeypatch.setenv("VPN4HOUND_HOME", str(tmp_path))
    config.init_server(subnet6="fd00:77::/64")
    client = config.add_peer("phone", "127.0.0.1:51821")
    server_peer = config.load()["peers"][0]
    assert client["address"].startswith("10.77.0.")
    assert client["address6"].startswith("fd00:77::")
    assert server_peer["ip6"] == client["address6"].split("/", 1)[0]
    assert config.list_peers() == [{"name": "phone", "ip": "10.77.0.2", "ip6": "fd00:77::2"}]
    assert config.validate_client(client) == client


def test_server_accepts_assigned_ipv6_and_rejects_ipv6_spoof(tmp_path, monkeypatch):
    srv, cli, _srv_sock, cli_sock, read_fd = setup(tmp_path, monkeypatch)
    peer = next(iter(srv.peers.values()))
    peer.ip6 = "fd00:77::2"
    peer.ip6_raw = ipaddress.IPv6Address(peer.ip6).packed
    srv.by_ip[peer.ip6_raw] = peer
    try:
        good = ipv6_packet()
        cli.on_tun(good)
        srv.on_udp(cli_sock.out[-1][0], ("1.2.3.4", 5555))
        assert os.read(read_fd, 4096) == good

        spoof = ipv6_packet(src="fd00:77::99")
        cli.on_tun(spoof)
        srv.on_udp(cli_sock.out[-1][0], ("1.2.3.4", 5555))
        os.set_blocking(read_fd, False)
        try:
            assert os.read(read_fd, 4096) == b""
        except BlockingIOError:
            pass
        assert srv.traffic["spoofRejected"] == 1
    finally:
        os.close(read_fd)
        os.close(srv.tun_fd)

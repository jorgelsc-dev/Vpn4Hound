import errno
import http.server
import json
import os
import socket
import threading
import time
import urllib.request

import pytest

from vpn4hound_cli import cli, config, contracts, crypto, client, browser_client


@pytest.fixture(autouse=True)
def journal(tmp_path, monkeypatch):
    path = tmp_path / "run" / "undo.json"
    monkeypatch.setattr(client, "JOURNAL", path)
    return path


@pytest.fixture(autouse=True)
def net(monkeypatch):
    """Fake rtnetlink: records successful ("add"|"del", spec) changes; `fail` makes that spec's add raise."""
    state = {"calls": [], "rules": [], "routes": 0, "fail": None}

    def apply(spec, add):
        if add and spec == state["fail"]:
            raise OSError(errno.EINVAL, "simulated route failure")
        state["calls"].append(("add" if add else "del", spec))

    monkeypatch.setattr(client.netlink, "apply", apply)
    monkeypatch.setattr(client.netlink, "rules", lambda family: state["rules"] if family == 4 else [])
    monkeypatch.setattr(client.netlink, "routes", lambda _table: state["routes"])
    return state


CHANGES = [{"kind": "rule", "family": 6, "priority": 1},
           {"kind": "route", "table": 51820, "dev": "vpn4h1"},
           {"kind": "rule", "family": 4, "priority": 1, "dst": "192.0.2.44/32", "table": 254},
           {"kind": "rule", "family": 4, "priority": 2, "table": 51820}]


@pytest.fixture
def profile(tmp_path):
    server_private, server_public = crypto.generate_keypair()
    private, public = crypto.generate_keypair()
    value = {"server": "192.0.2.44:51821", "server_public_key": server_public, "private_key": private,
             "address": "10.77.0.2/24", "mtu": 1380, "full_tunnel": False, "iface": "vpn4h1"}
    path = tmp_path / "peer.json"
    path.write_text(json.dumps(value))
    path.chmod(0o600)
    return path, value, server_private, public


def test_profile_is_always_full_without_rewriting_keys(profile):
    path, value, *_ = profile
    before = path.read_bytes()
    loaded = config.load(str(path))
    assert loaded["full_tunnel"] is True
    assert loaded["private_key"] == value["private_key"]
    assert path.read_bytes() == before


@pytest.mark.parametrize("field,value", [("iface", "../escape"), ("mtu", "1380"), ("mtu", 9001), ("mtu", 65535), ("mtu", 575), ("private_key", "fake"), ("full_tunnel", {}), ("server", "0.0.0.0:51821")])
def test_invalid_imports_are_rejected_before_connect(profile, field, value):
    with pytest.raises(ValueError, match="Invalid peer"):
        config.validate({**profile[1], field: value})
    with pytest.raises(ValueError):
        config.validate({"private_key": profile[1]["private_key"], "peers": []})


@pytest.mark.parametrize("address", [
    "127.0.0.1/8", "0.0.0.0/0", "0.0.0.0/24", "224.0.0.5/8", "169.254.1.1/16", "240.0.0.1/8", "255.255.255.255/8",
    "10.77.0.0/24", "10.77.0.255/24", "10.77.0.2/7", "10.77.0.2/31", "10.77.0.2/32", "10.77.0.2", "fd00::2/64"])
def test_unusable_peer_addresses_are_rejected(profile, address):
    with pytest.raises(ValueError, match="Invalid peer"):
        config.validate({**profile[1], "address": address})


@pytest.mark.parametrize("dns", [["0.0.0.0"], ["127.0.0.53"], ["224.0.0.251"], ["255.255.255.255"], ["1.1.1.1"] * 5, [16843009], ["::1"]])
def test_unusable_dns_is_rejected(profile, dns):
    with pytest.raises(ValueError, match="Invalid peer"):
        config.validate({**profile[1], "dns": dns})


@pytest.mark.parametrize("address", ["10.77.0.2/24", "10.0.0.2/8", "172.16.0.5/30", "192.168.1.1/16"])
def test_current_style_profiles_remain_valid(profile, address):
    assert config.validate({**profile[1], "address": address, "dns": ["1.1.1.1", "10.77.0.1", "9.9.9.9", "8.8.8.8"]})["address"] == address
    assert config.validate({**profile[1], "dns": "1.1.1.1"})["dns"] == "1.1.1.1"


@pytest.mark.parametrize("field,value", [("device_id", "wrong"), ("expires_at", 1), ("revoked", True)])
def test_invalid_identity_lifecycle_is_rejected(profile, field, value):
    with pytest.raises(ValueError, match="Invalid peer"):
        config.validate({**profile[1], field: value})


def test_identity_metadata_is_derived_for_legacy_profiles(profile):
    loaded = config.validate(profile[1])
    assert loaded["device_id"] == crypto.device_id(profile[1]["private_key"])
    assert loaded["credential_version"] == 1


def test_dual_stack_profile_accepts_ipv6_address_dns_and_endpoint(profile):
    value = {**profile[1], "server": "[2001:db8::44]:51821", "address6": "fd00:77::2/64",
             "dns": ["1.1.1.1", "2606:4700:4700::1111"]}
    loaded = config.validate(value)
    assert loaded["address6"] == "fd00:77::2/64" and loaded["dns"][-1].endswith("::1111")


def test_dual_stack_policy_routes_both_ip_families_through_the_tun(profile):
    changes = client._network_changes({**profile[1], "address6": "fd00:77::2/64"}, "2001:db8::44", 6)
    assert changes == [
        {"kind": "route", "family": 4, "table": 51820, "dev": "vpn4h1"},
        {"kind": "rule", "family": 6, "priority": 1, "dst": "2001:db8::44/128", "table": 254},
        {"kind": "route", "family": 6, "table": 51820, "dev": "vpn4h1"},
        {"kind": "rule", "family": 4, "priority": 2, "table": 51820},
        {"kind": "rule", "family": 6, "priority": 2, "table": 51820},
    ]


def test_open_transport_can_use_ipv6_endpoint(profile, monkeypatch):
    class Socket:
        family = client.socket.AF_INET6

        def connect(self, endpoint):
            assert endpoint == ("2001:db8::44", 51821, 0, 0)

        def setblocking(self, _value):
            pass

    monkeypatch.setattr(client.socket, "getaddrinfo", lambda *_args: [(client.socket.AF_INET6, client.socket.SOCK_DGRAM, 0, "", ("2001:db8::44", 51821, 0, 0))])
    monkeypatch.setattr(client.socket, "socket", lambda *_args: Socket())
    sock, address = client.open_transport({**profile[1], "server": "[2001:db8::44]:51821"})
    assert address == "2001:db8::44" and sock.family == client.socket.AF_INET6


def test_large_profile_is_rejected(tmp_path):
    path = tmp_path / "large.json"
    path.write_bytes(b"x" * 65537)
    path.chmod(0o600)
    with pytest.raises(ValueError, match="64 KiB"):
        config.load(str(path))


@pytest.mark.parametrize("mode", [0o644, 0o664, 0o640, 0o620, 0o601])
def test_profile_with_group_or_other_access_is_rejected_without_leaking_key(profile, mode):
    profile[0].chmod(mode)
    with pytest.raises(ValueError, match="chmod 600") as error:
        config.load(str(profile[0]))
    assert profile[1]["private_key"] not in str(error.value)


def test_profile_owned_by_someone_else_is_rejected(profile, monkeypatch):
    monkeypatch.setattr(config, "_owners", lambda: {os.getuid() + 1})
    with pytest.raises(ValueError, match="owned by you or root"):
        config.load(str(profile[0]))


def test_sudo_invoker_may_own_profile_only_while_root(profile, monkeypatch):
    monkeypatch.setenv("SUDO_UID", "4242")
    monkeypatch.setattr(config.os, "geteuid", lambda: 0)
    assert 4242 in config._owners()
    monkeypatch.setattr(config.os, "geteuid", lambda: 1000)
    assert 4242 not in config._owners()


def test_profile_must_be_a_regular_file(tmp_path):
    fifo = tmp_path / "peer.fifo"
    os.mkfifo(fifo, 0o600)
    for path in (tmp_path, fifo):
        with pytest.raises(ValueError, match="regular file"):
            config.load(str(path))


@pytest.mark.parametrize("url", ["http://192.0.2.44/profile", "https://user:password@example.com/profile", "file:///etc/passwd"])
def test_remote_cleartext_and_credential_urls_rejected(url):
    with pytest.raises(ValueError):
        config._url(url)


def test_insecure_redirect_is_blocked_before_following():
    with pytest.raises(ValueError, match="HTTPS"):
        config._Redirects().redirect_request(None, None, 302, "", {}, "http://192.0.2.44/profile")


def test_https_redirects_cannot_downgrade_to_local_http_but_may_stay_https():
    redirects = config._Redirects(https_only=True)
    request = urllib.request.Request("https://peers.example/p")
    followed = redirects.redirect_request(request, None, 302, "", {}, "https://cdn.example/p")
    assert followed.full_url == "https://cdn.example/p"
    for target in ("http://localhost/p", "http://127.0.0.1/p", "http://192.0.2.44/p"):
        with pytest.raises(ValueError, match="HTTPS"):
            redirects.redirect_request(request, None, 302, "", {}, target)


@pytest.fixture
def local_http(profile):
    body = profile[0].read_bytes()

    class Handler(http.server.BaseHTTPRequestHandler):
        def do_GET(self):
            if self.path == "/final":
                self.send_response(200)
                self.end_headers()
                self.wfile.write(body)
            else:
                self.send_response(302)
                self.send_header("Location", "/final" if self.path == "/start" else self.path)
                self.end_headers()

        log_message = lambda *_args: None

    server = http.server.HTTPServer(("127.0.0.1", 0), Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    yield f"http://127.0.0.1:{server.server_port}"
    server.shutdown()
    server.server_close()


def test_local_http_origin_may_redirect_to_local_http(local_http, profile):
    assert config.load(local_http + "/start")["private_key"] == profile[1]["private_key"]


def test_redirect_loops_are_capped(local_http):
    with pytest.raises(OSError):
        config.load(local_http + "/loop")


def test_cli_only_asks_for_profile_and_dispatches_full(profile, monkeypatch, capsys):
    monkeypatch.setenv("SUDO_UID", str(os.getuid()))
    monkeypatch.setattr("builtins.input", lambda prompt: str(profile[0]) if prompt == "[peer file or URL] > " else pytest.fail(prompt))
    monkeypatch.setattr(cli.os, "geteuid", lambda: 0)
    received = []
    monkeypatch.setattr(client, "connect", received.append)
    cli.main([])
    assert received[0]["full_tunnel"] is True
    output = capsys.readouterr().out
    assert profile[1]["private_key"] not in output


def test_cli_reports_when_a_full_tunnel_profile_is_dual_stack(profile, monkeypatch, capsys):
    dual_stack = {**profile[1], "address6": "fd00:77::2/64"}
    monkeypatch.setattr(cli.config, "load", lambda _source: dual_stack)
    monkeypatch.setattr(cli.os, "geteuid", lambda: 0)
    monkeypatch.setattr(client, "connect", lambda _cfg: None)
    cli.main([str(profile[0])])
    assert "dual-stack" in capsys.readouterr().out


def test_sudo_uses_client_only_and_never_passes_keys(profile, monkeypatch):
    uid = os.getuid() or 1000  # any non-root uid that owns the profile (CI runners are not 1000)
    monkeypatch.setattr(cli.os, "geteuid", lambda: uid)
    calls = []
    monkeypatch.setattr(cli.os, "execvp", lambda program, args: calls.append((program, args)))
    cli.main([str(profile[0])])
    assert calls[0][0] == "sudo"
    assert "vpn4hound_cli.cli" in calls[0][1]
    assert not any(profile[1]["private_key"] in arg for arg in calls[0][1])


def test_socks_mode_never_restarts_server(profile, monkeypatch):
    monkeypatch.setenv("SUDO_UID", str(os.getuid()))
    monkeypatch.setattr(cli.os, "geteuid", lambda: 0)
    received = []
    monkeypatch.setattr(browser_client, "connect_browser", received.append)
    cli.main([str(profile[0]), "--socks"])
    assert received[0]["full_tunnel"] is True


def test_client_reports_real_handshake_and_link_loss(profile):
    messages, states = [], []

    class Socket:
        def send(self, message):
            messages.append(message)

    peer = client.Client(config.validate(profile[1]), 123, Socket(), lambda status, _details: states.append(status))
    peer.start_handshake()
    response, _session, *_ = crypto.respond(crypto.unb64(profile[2]), messages[-1], {crypto.unb64(profile[3]): 0})
    peer.on_udp(response)
    assert states == ["connected"] and peer.session is not None
    peer.last_rx = time.monotonic() - client.DEAD - 1
    peer.tick()
    assert peer.session is None and states == ["connected", "reconnecting"]


def test_client_negotiates_control_plane_and_falls_back_to_v1(profile, monkeypatch):
    messages, states = [], []

    class Socket:
        def send(self, message):
            messages.append(message)

    now = 1000.0
    monkeypatch.setattr(client.time, "monotonic", lambda: now)
    peer = client.Client(config.validate(profile[1]), 123, Socket(), lambda status, _details: states.append(status))
    peer.start_handshake()
    response, server, *_ = crypto.respond(crypto.unb64(profile[2]), messages[-1], {crypto.unb64(profile[3]): 0})
    peer.on_udp(response)
    kind, payload = server.decrypt_frame(messages[-1])
    hello = contracts.decode(payload, now=int(__import__("time").time()))
    assert kind == crypto.MSG_CTRL and hello["type"] == "ClientHello"
    peer.control_deadline = now - 1
    peer.next_hs = now + 100
    peer.tick()
    assert peer.protocol == 1 and peer.metrics["control_fallbacks"] == 1


def test_client_accepts_authenticated_server_hello(profile):
    messages = []

    class Socket:
        def send(self, message):
            messages.append(message)

    peer = client.Client(config.validate(profile[1]), 123, Socket())
    peer.start_handshake()
    response, server, *_ = crypto.respond(crypto.unb64(profile[2]), messages[-1], {crypto.unb64(profile[3]): 0})
    peer.on_udp(response)
    server_hello = contracts.encode("ServerHello", {"version": 2, "capabilities": ["control.v1"]}, 0)
    peer.on_udp(server.encrypt(server_hello, crypto.MSG_CTRL))
    assert peer.control_deadline is None and peer.protocol == 2


@pytest.mark.parametrize("fail", [False, True])
@pytest.mark.parametrize("resolved", [False, True])
def test_full_routes_ipv6_block_and_cleanup_are_scoped(profile, monkeypatch, net, fail, resolved):
    commands, closed = [], []
    monkeypatch.setattr(client.os, "geteuid", lambda: 0)
    monkeypatch.setattr(client.socket, "getaddrinfo", lambda *_args: [(None, None, None, None, ("192.0.2.44", 51821))])
    monkeypatch.setattr(client.signal, "signal", lambda *_args: None)

    class Socket:
        def connect(self, address):
            assert address == ("192.0.2.44", 51821)

        def setblocking(self, _value):
            pass

        def close(self):
            closed.append("socket")

    monkeypatch.setattr(client.socket, "socket", lambda *_args: Socket())
    monkeypatch.setattr(client.tun, "open_tun", lambda *_args: 123)
    monkeypatch.setattr(client.os, "close", lambda fd: closed.append(fd))
    monkeypatch.setattr(client.Client, "loop", lambda *_args: None)
    monkeypatch.setattr(client.shutil, "which", lambda *_args: "/bin/resolvectl" if resolved else None)
    monkeypatch.setattr(client.tun, "sh", lambda *args, **_kwargs: commands.append(args) or "")
    if fail:
        net["fail"] = CHANGES[3]
        with pytest.raises(OSError, match="simulated"):
            client.connect(profile[1])
    else:
        client.connect(profile[1])
    made = CHANGES[:3] if fail else CHANGES
    assert [spec for op, spec in net["calls"] if op == "add"] == made
    assert [spec for op, spec in net["calls"] if op == "del"] == list(reversed(made))
    if resolved and not fail:
        assert ("resolvectl", "dns", "vpn4h1", "1.1.1.1", "9.9.9.9") in commands
        assert ("resolvectl", "domain", "vpn4h1", "~.") in commands
        assert ("resolvectl", "revert", "vpn4h1") in commands
    assert all(command[0] == "resolvectl" for command in commands)  # no ip/iproute2 subprocess at all
    assert closed == [123, "socket"]


def test_full_tunnel_refuses_existing_policy_without_changing_routes(profile, monkeypatch, net):
    monkeypatch.setattr(client.os, "geteuid", lambda: 0)
    net["rules"] = [{"priority": 1, "table": 100}]
    with pytest.raises(ValueError, match="priorities"):
        client.connect(profile[1])
    net["rules"], net["routes"] = [], 1
    with pytest.raises(ValueError, match="51820"):
        client.connect(profile[1])
    assert net["calls"] == []


def test_tun_collision_aborts_before_any_route_change(profile, monkeypatch, net):
    calls, closed = [], []
    monkeypatch.setattr(client.os, "geteuid", lambda: 0)
    monkeypatch.setattr(client.socket, "getaddrinfo", lambda *_args: [(None, None, None, None, ("192.0.2.44", 51821))])
    monkeypatch.setattr(client.tun, "sh", lambda *args, **_kwargs: calls.append(args) or "")

    class Socket:
        def connect(self, _address):
            pass

        def setblocking(self, _value):
            pass

        def close(self):
            closed.append("socket")

    def collide(*_args):
        raise RuntimeError("Interface vpn4h1 already exists")

    monkeypatch.setattr(client.socket, "socket", lambda *_args: Socket())
    monkeypatch.setattr(client.tun, "open_tun", collide)
    with pytest.raises(RuntimeError, match="already exists"):
        client.connect(profile[1])
    assert net["calls"] == [] and calls == []
    assert closed == ["socket"]


@pytest.fixture
def endpoint(profile, monkeypatch):
    """Loopback-only endpoints: 127.0.0.2 silent, 127.0.0.3 a real responder, 127.0.0.4 nothing bound (ICMP refused)."""
    sockets = []

    def start(addresses, answering=()):
        free = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        free.bind(("127.0.0.2", 0))
        port = free.getsockname()[1]
        free.close()
        for ip in {"127.0.0.2", *answering}:
            sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
            sock.bind((ip, port))
            sockets.append(sock)
            if ip in answering:
                def answer(sock=sock):
                    data, peer = sock.recvfrom(65535)
                    reply, *_ = crypto.respond(crypto.unb64(profile[2]), data, {crypto.unb64(profile[3]): 0})
                    sock.sendto(reply, peer)
                threading.Thread(target=answer, daemon=True).start()
        monkeypatch.setattr(client.socket, "getaddrinfo", lambda *_args: [(None, None, None, None, (ip, port)) for ip in addresses])
        monkeypatch.setattr(client, "PROBE_TIMEOUT", 0.3)
        return {**profile[1], "server": f"example.test:{port}"}, port

    yield start
    for sock in sockets:
        sock.close()


def test_dead_first_record_is_skipped_for_the_one_that_answers(endpoint):
    cfg, port = endpoint(["127.0.0.4", "127.0.0.2", "127.0.0.3", "127.0.0.3"], answering=("127.0.0.3",))
    sock, ip = client.open_transport(cfg)
    with sock:
        assert ip == "127.0.0.3" and sock.getpeername() == ("127.0.0.3", port) and not sock.getblocking()


def test_first_routable_record_is_used_when_none_answers(endpoint):
    cfg, _port = endpoint(["127.0.0.4", "127.0.0.2"])
    sock, ip = client.open_transport(cfg)
    with sock:
        assert ip == "127.0.0.4"


def test_single_record_is_not_probed(profile, monkeypatch):
    monkeypatch.setattr(client.socket, "getaddrinfo", lambda *_args: [(None, None, None, None, ("127.0.0.2", 9))])
    monkeypatch.setattr(client, "_answers", lambda *_args: pytest.fail("probe"))
    sock, ip = client.open_transport(profile[1])
    sock.close()
    assert ip == "127.0.0.2"


def test_error_lists_every_unreachable_record(profile, monkeypatch):
    class Unreachable:
        def connect(self, _address):
            raise OSError(errno.ENETUNREACH, "Network is unreachable")

        def close(self):
            pass

    monkeypatch.setattr(client.socket, "getaddrinfo", lambda *_args: [(None, None, None, None, (ip, 51821)) for ip in ("192.0.2.1", "192.0.2.2")])
    monkeypatch.setattr(client.socket, "socket", lambda *_args: Unreachable())
    with pytest.raises(OSError, match=r"192\.0\.2\.1: Network.*192\.0\.2\.2: Network"):
        client.open_transport(profile[1])


def test_browser_mode_uses_the_same_endpoint_policy(profile, monkeypatch):
    calls = []
    monkeypatch.setattr(browser_client.os, "geteuid", lambda: 0)
    monkeypatch.setattr(browser_client, "open_transport", lambda cfg: calls.append(cfg) or (_ for _ in ()).throw(OSError("stop")))
    with pytest.raises(OSError, match="stop"):
        browser_client.connect_browser(profile[1])
    assert calls == [profile[1]]


@pytest.fixture
def dns_calls(monkeypatch):
    """Records resolvectl calls; `fail` names the subcommand that errors, as a stopped or refusing resolved would."""
    state = {"calls": [], "fail": None}

    def sh(*args, check=True):
        state["calls"].append(args)
        if args[0] == "resolvectl" and args[1] == state["fail"]:
            raise RuntimeError(f"{' '.join(args)}: Unit dbus-org.freedesktop.resolve1.service not found.")
        return ""

    monkeypatch.setattr(client.tun, "sh", sh)
    monkeypatch.setattr(client.shutil, "which", lambda *_args: "/bin/resolvectl")
    return state


def test_missing_resolvectl_falls_back_without_running_it(profile, dns_calls, monkeypatch, caplog):
    monkeypatch.setattr(client.shutil, "which", lambda *_args: None)
    undo = []
    client._configure_dns(profile[1], undo)
    assert dns_calls["calls"] == [] and undo == [] and "current resolver" in caplog.text


def test_installed_but_stopped_resolved_falls_back_without_aborting(profile, dns_calls, caplog):
    dns_calls["fail"] = "status"
    undo = []
    client._configure_dns(profile[1], undo)
    assert [call[1] for call in dns_calls["calls"]] == ["status"] and undo == []
    assert "systemd-resolved is not available" in caplog.text


def test_working_resolved_is_configured_and_queued_for_revert(profile, dns_calls):
    undo = []
    client._configure_dns({**profile[1], "dns": "10.77.0.1"}, undo)
    assert [call[1:] for call in dns_calls["calls"]] == [("status",), ("dns", "vpn4h1", "10.77.0.1"), ("domain", "vpn4h1", "~."), ("default-route", "vpn4h1", "yes")]
    assert undo == [{"kind": "dns", "iface": "vpn4h1"}]


@pytest.mark.parametrize("failing", ["dns", "domain", "default-route"])
def test_partial_dns_failure_is_reported_as_dns_and_still_reverted(profile, dns_calls, net, monkeypatch, failing):
    dns_calls["fail"] = failing
    monkeypatch.setattr(client.os, "geteuid", lambda: 0)
    monkeypatch.setattr(client.socket, "getaddrinfo", lambda *_args: [(None, None, None, None, ("192.0.2.44", 51821))])
    monkeypatch.setattr(client.signal, "signal", lambda *_args: None)

    class Socket:
        connect = setblocking = close = lambda *_args: None

    monkeypatch.setattr(client.socket, "socket", lambda *_args: Socket())
    monkeypatch.setattr(client.tun, "open_tun", lambda *_args: 123)
    monkeypatch.setattr(client.os, "close", lambda _fd: None)
    with pytest.raises(RuntimeError, match="DNS configuration through systemd-resolved failed"):
        client.connect(profile[1])
    calls = [call for call in dns_calls["calls"] if call[0] == "resolvectl"]
    assert calls[-1] == ("resolvectl", "revert", "vpn4h1")
    assert ("del", CHANGES[3]) in net["calls"]


@pytest.mark.parametrize("mtu", [576, 1380, 9000])
def test_supported_mtu_range_is_accepted(profile, mtu):
    assert config.validate({**profile[1], "mtu": mtu})["mtu"] == mtu


def test_emsgsize_drops_the_packet_and_warns_once_with_a_hint(profile, caplog):
    sent = []

    class Socket:
        def send(self, message):
            if len(message) > 1350:  # the post-quantum Msg1 (1293 bytes) fits; a 1400-byte packet does not
                raise OSError(errno.EMSGSIZE, "Message too long")
            sent.append(message)

        def getsockopt(self, level, option):
            assert option == client.IP_MTU
            return 1500

    peer = client.Client(config.validate(profile[1]), 123, Socket())
    peer.start_handshake()
    response, session, *_ = crypto.respond(crypto.unb64(profile[2]), sent[-1], {crypto.unb64(profile[3]): 0})
    peer.on_udp(response)
    last_tx = peer.last_tx
    for _ in range(3):
        peer.on_tun(bytes(1400))  # must not raise or take the loop down
    assert caplog.text.count("Dropped a 1400-byte packet") == 1
    assert f"MTU of about {1500 - crypto.DATA_OVERHEAD}" in caplog.text and peer.last_tx == last_tx
    peer.on_tun(bytes(20))
    assert peer.last_tx > last_tx and peer.session is not None


def test_other_send_errors_still_surface(profile):
    class Socket:
        def send(self, _message):
            raise OSError(errno.ENETUNREACH, "Network is unreachable")

    peer = client.Client(config.validate(profile[1]), 123, Socket())
    peer.session = crypto.Initiator(peer.init.priv, peer.init.server_pub)  # any object with encrypt()
    peer.session.encrypt = lambda packet: packet
    with pytest.raises(OSError, match="unreachable"):
        peer.on_tun(b"x")


def test_isolated_dns_excludes_host_stubs():
    assert browser_client.dns_servers({"dns": ["127.0.0.53", "198.18.0.1", "::1", "2001:4860:4860::8888"]}) == ["198.18.0.1", "2001:4860:4860::8888"]
    assert browser_client.dns_servers({"dns": ["127.0.0.53"]}) == ["1.1.1.1", "9.9.9.9"]


def test_package_has_no_server_dependency():
    import tomllib
    from pathlib import Path
    project = tomllib.loads((Path(__file__).resolve().parents[1] / "pyproject.toml").read_text())
    assert project["project"]["dependencies"] == ["cryptography>=47"]  # ML-KEM


def test_handshake_that_does_not_fit_the_path_warns_with_the_needed_size(profile, caplog):
    class Socket:
        def send(self, message):
            raise OSError(errno.EMSGSIZE, "Message too long")

    peer = client.Client(config.validate(profile[1]), 123, Socket())
    peer.start_handshake()
    peer.start_handshake()
    assert caplog.text.count(f"{crypto.INIT_LEN}-byte post-quantum handshake") == 1


def test_socks_names_go_to_the_vpn_resolver_instead_of_failing_as_non_ip(monkeypatch):
    from vpn4hound_cli import browser_client
    asked = []

    class Resolver:
        def __init__(self, family, kind):
            pass

        def __enter__(self):
            return self

        def __exit__(self, *exc):
            return False

        def settimeout(self, value):
            pass

        def connect(self, endpoint):
            asked.append(endpoint)

        def send(self, query):
            self.query = query

        def recv(self, size):
            question = self.query[12:]
            return (self.query[:2] + b"\x81\x80\x00\x01\x00\x01\x00\x00\x00\x00" + question
                    + b"\xc0\x0c\x00\x01\x00\x01\x00\x00\x00\x3c\x00\x04" + bytes([10, 77, 0, 1]))

    monkeypatch.setattr(browser_client.socket, "socket", Resolver)
    assert browser_client.resolve_ip("echo.test", ["10.77.0.1"]) == "10.77.0.1"
    assert asked == [("10.77.0.1", 53)]
    assert browser_client.dns_servers({"dns": ["not-an-ip", "10.77.0.1"]}) == ["10.77.0.1"]


def test_update_check_never_runs_for_non_interactive_or_privileged_starts(monkeypatch):
    from vpn4hound_cli import updates
    monkeypatch.setattr(updates, "check", lambda *a, **k: pytest.fail("no network check expected"))
    monkeypatch.setattr(cli.sys.stderr, "isatty", lambda: False, raising=False)
    cli._notice()  # pytest's stderr is not a terminal
    monkeypatch.setenv("VPN4HOUND_NO_UPDATE_CHECK", "1")
    cli._notice()


def test_check_update_reports_without_installing(monkeypatch, capsys):
    from vpn4hound_cli import updates
    monkeypatch.setattr(updates, "check", lambda current, package, timeout=5: {
        "current": "0.1.0", "latest": "0.2.0", "available": True, "installable": True, "reason": "",
        "releaseUrl": "https://github.com/x/releases/tag/v0.2.0"})
    monkeypatch.setattr(updates, "download", lambda *a: pytest.fail("--check-update must not download"))
    assert cli.main(["--check-update"]) == 0
    assert "0.2.0 is available (installed 0.1.0)" in capsys.readouterr().out

"""Server/CLI separation using simulated namespaces, routes, devices and NAT."""
from contextlib import contextmanager
import json
import os
import signal
import socket
import time

import pytest

from vpn4hound import cli
from vpn4hound.tunnel import config, nat, network, server


@pytest.fixture
def server_config(tmp_path, monkeypatch):
    monkeypatch.setenv("VPN4HOUND_HOME", str(tmp_path / "config"))
    monkeypatch.setenv("VPN4HOUND_RUN", str(tmp_path / "run"))
    monkeypatch.setenv("VPN4HOUND_DATA", str(tmp_path / "data"))
    return config.init_server()


@pytest.fixture
def simulation(monkeypatch):
    state = {"scope": "host", "events": [], "closed": [], "routes": [{"dst": "default", "dev": "eth-test"}, {"dst": "192.0.2.0/24", "dev": "eth-test"}], "routes6": [], "fail": None}
    monkeypatch.setattr(network.secrets, "token_hex", lambda _length: "aabbccdd")
    @contextmanager
    def isolated(name):
        assert state["scope"] == "host"
        state["scope"] = name
        try:
            yield
        finally:
            state["scope"] = "host"
    monkeypatch.setattr(network, "namespace", isolated)
    def sh(*args, **_kwargs):
        state["events"].append((state["scope"], args))
        if args == ("ip", "-j", "-4", "route", "show", "table", "all"):
            return json.dumps(state["routes"])
        if args == ("ip", "-j", "-6", "route", "show", "table", "all"):
            return json.dumps(state["routes6"])
        if args[:3] == ("ip", "link", "add") and state["fail"] == "existing-link":
            raise RuntimeError("simulated link already exists")
        return ""
    monkeypatch.setattr(network.tun, "sh", sh)
    def device(name, *_args):
        assert state["scope"] != "host", "Server TUN/TAP must never be opened on the host"
        state["events"].append((state["scope"], ("device", name)))
        if name == "vpn4m0" and state["fail"] == "mirror":
            raise RuntimeError("simulated mirror failure")
        return 700 if name == "vpn4h0" else 701
    monkeypatch.setattr(network.tun, "open_tun", device)
    monkeypatch.setattr(network.tun, "open_mirror", device)
    original_close = os.close
    def close(fd):
        if fd in (700, 701):
            state["closed"].append(fd)
        else:
            original_close(fd)
    monkeypatch.setattr(network.os, "close", close)
    class FakeNat:
        def __init__(self, interface, subnet, wan=None):
            self.interface, self.subnet, self.wan = interface, subnet, wan or "eth-test"
            self.active = False
        def up(self):
            self.active = True
            state["events"].append((state["scope"], ("nat-up", self.interface, self.subnet, self.wan)))
            if state["fail"] == "host-nat" and state["scope"] == "host":
                raise RuntimeError("simulated host NAT failure")
        def down(self):
            if self.active:
                state["events"].append((state["scope"], ("nat-down", self.interface)))
            self.active = False
    monkeypatch.setattr(network, "Nat", FakeNat)
    return state


def test_server_devices_default_route_and_inner_nat_are_isolated(server_config, simulation):
    backend = network.ServerNetwork(server_config)
    assert backend.up() == (700, 701)
    assert simulation["scope"] == "host"
    assert not any(scope == "host" and args[:3] in (("ip", "route", "add"), ("ip", "rule", "add")) for scope, args in simulation["events"])
    defaults = [(scope, args) for scope, args in simulation["events"] if args[:4] == ("ip", "route", "add", "default")]
    assert len(defaults) == 1 and defaults[0][0] == backend.name
    assert all(scope == backend.name for scope, args in simulation["events"] if args[0] == "device")
    assert not any("resolvectl" in args or "nmcli" in args for _scope, args in simulation["events"])
    backend.close()
    events = list(simulation["events"])
    backend.close()
    assert simulation["events"] == events
    assert simulation["closed"] == [700, 701]
    assert ("host", ("ip", "link", "del", "v4hhaabbccdd")) in events
    assert ("host", ("ip", "netns", "del", "v4hs-aabbccdd")) in events


@pytest.mark.parametrize("failure", ["mirror", "host-nat", "existing-link"])
def test_partial_server_setup_rolls_back_only_its_own_resources(server_config, simulation, failure):
    simulation["fail"] = failure
    backend = network.ServerNetwork(server_config)
    with pytest.raises(RuntimeError, match="simulated"):
        backend.up()
    assert simulation["scope"] == "host"
    assert simulation["closed"] == ([700] if failure == "mirror" else [] if failure == "existing-link" else [700, 701])
    assert not backend.created_link and not backend.created_namespace
    before = list(simulation["events"])
    backend.close()
    assert simulation["events"] == before
    if failure == "existing-link":
        assert not any(args[:3] == ("ip", "link", "del") for _scope, args in before)
    assert all(args[-1] in {backend.host_link, backend.name} for _scope, args in before if args[:3] in (("ip", "link", "del"), ("ip", "netns", "del")))


def test_transit_subnet_avoids_existing_host_routes(server_config, simulation):
    simulation["routes"].append({"dst": "172.16.0.0/12", "dev": "enterprise"})
    assert str(network.transit_network(server_config)) == "10.255.252.0/30"
    simulation["routes"].extend([{"dst": "10.0.0.0/8"}, {"dst": "192.168.0.0/16"}])
    with pytest.raises(ValueError, match="No unused transit"):
        network.ServerNetwork(server_config).up()
    assert all(args[:2] != ("ip", "netns") for _scope, args in simulation["events"])


def test_dual_stack_network_assigns_both_veth_ends_and_separate_nat_uplinks(server_config, simulation, monkeypatch):
    server_config.update({"subnet6": "fd00:77::/64", "server_ip6": "fd00:77::1"})
    base_nat = network.Nat
    class DualNat(base_nat):
        def __init__(self, interface, subnet, wan=None, subnet6=None, wan6=None):
            super().__init__(interface, subnet, wan)
            self.subnet6, self.wan6 = subnet6, wan6 or wan or "eth6-test"
    monkeypatch.setattr(network, "Nat", DualNat)
    backend = network.ServerNetwork(server_config)
    assert backend.up() == (700, 701)
    assert backend.transit6 == network.transit6_network(server_config)
    assert ("host", ("ip", "addr", "add", f"{backend.transit6[1]}/126", "dev", backend.host_link)) in simulation["events"]
    assert (backend.name, ("ip", "-6", "addr", "add", f"{backend.transit6[2]}/126", "dev", backend.peer_link)) in simulation["events"]
    assert (backend.name, ("ip", "-6", "route", "add", "default", "via", str(backend.transit6[1]), "dev", backend.peer_link)) in simulation["events"]
    assert backend.host_nat.subnet6 == str(backend.transit6)
    assert backend.inner_nat.subnet6 == server_config["subnet6"]
    assert backend.details()["ipv6"] == {"configured": True, "egress": "nat66", "wan": "eth6-test",
                                         "transitSubnet": str(backend.transit6), "reason": ""}
    backend.close()


def test_namespace_context_restores_the_original_thread_network(monkeypatch):
    calls = []
    monkeypatch.setattr(network.os, "open", lambda path, _flags: 900 if str(path) == "/proc/self/ns/net" else 901)
    monkeypatch.setattr(network.os, "setns", lambda fd, _flags: calls.append(("enter", fd)))
    monkeypatch.setattr(network.os, "close", lambda fd: calls.append(("close", fd)))
    with pytest.raises(RuntimeError):
        with network.namespace("v4hs-aabbccdd"):
            raise RuntimeError("temporary fixture failure")
    assert calls == [("enter", 901), ("enter", 900), ("close", 901), ("close", 900)]


def test_active_namespace_requires_fresh_server_role_and_owned_name(tmp_path, monkeypatch):
    monkeypatch.setattr(network, "NETNS_DIR", tmp_path / "namespaces")
    network.NETNS_DIR.mkdir()
    (network.NETNS_DIR / "v4hs-aabbccdd").touch()
    status = {"role": "server", "network_namespace": "v4hs-aabbccdd", "updated": time.time()}
    path = tmp_path / "status.json"
    path.write_text(json.dumps(status))
    assert network.active_namespace(tmp_path) == "v4hs-aabbccdd"
    for invalid in ({"role": "client"}, {"network_namespace": "../../host"}, {"updated": time.time() - 30}):
        path.write_text(json.dumps({**status, **invalid}))
        with pytest.raises(ValueError, match="MITM will not run in the host"):
            network.active_namespace(tmp_path)


def test_gateway_nat_is_scoped_and_does_not_install_client_routes(tmp_path, monkeypatch):
    forwarding = tmp_path / "ip_forward"
    forwarding.write_text("0")
    monkeypatch.setattr(nat, "FWD", str(forwarding))
    calls = []
    monkeypatch.setattr(nat, "sh", lambda *args, **_kwargs: calls.append(args) or "")
    gateway = nat.Nat("v4hhaabbccdd", "172.31.252.0/30", wan="eth-test")
    gateway.up()
    assert forwarding.read_text() == "1"
    assert all(args[0] == "iptables" for args in calls)
    for args in calls:
        assert "172.31.252.0/30" in args and "eth-test" in args
    assert any("-i" in args and "v4hhaabbccdd" in args for args in calls)
    gateway.down()
    assert forwarding.read_text() == "0"
    before = len(calls)
    gateway.down()
    assert len(calls) == before


def test_gateway_nat_uses_independent_ipv4_and_ipv6_uplinks(tmp_path, monkeypatch):
    forwarding4, forwarding6 = tmp_path / "ip_forward", tmp_path / "ipv6_forwarding"
    forwarding4.write_text("0")
    forwarding6.write_text("0")
    monkeypatch.setattr(nat, "FWD", str(forwarding4))
    monkeypatch.setattr(nat, "FWD6", str(forwarding6))
    calls = []
    monkeypatch.setattr(nat, "sh", lambda *args, **_kwargs: calls.append(args) or "")
    gateway = nat.Nat("v4hhaabbccdd", "172.31.252.0/30", wan="eth4-test",
                      subnet6="fd00:ffff:fc00::/126", wan6="eth6-test")
    gateway.up()
    ipv4 = [args for args in calls if args[0] == "iptables"]
    ipv6 = [args for args in calls if args[0] == "ip6tables"]
    assert ipv4 and all("eth4-test" in args and "eth6-test" not in args for args in ipv4)
    assert ipv6 and all("eth6-test" in args and "eth4-test" not in args for args in ipv6)
    assert forwarding4.read_text() == forwarding6.read_text() == "1"
    gateway.down()
    assert forwarding4.read_text() == forwarding6.read_text() == "0"


def test_missing_ipv6_uplink_degrades_without_blocking_ipv4_nat(tmp_path, monkeypatch):
    forwarding4, forwarding6 = tmp_path / "ip_forward", tmp_path / "ipv6_forwarding"
    forwarding4.write_text("0")
    forwarding6.write_text("0")
    monkeypatch.setattr(nat, "FWD", str(forwarding4))
    monkeypatch.setattr(nat, "FWD6", str(forwarding6))
    def uplink(family=4):
        if family == 6:
            raise ValueError("no IPv6 route")
        return "eth4-test"
    monkeypatch.setattr(nat, "default_iface", uplink)
    calls = []
    monkeypatch.setattr(nat, "sh", lambda *args, **_kwargs: calls.append(args) or "")
    gateway = nat.Nat("v4hhaabbccdd", "172.31.252.0/30", subnet6="fd00:ffff:fc00::/126")
    gateway.up()
    assert gateway.wan == "eth4-test" and gateway.wan6 is None and gateway.ipv6_error == "no IPv6 route"
    assert forwarding4.read_text() == "1" and forwarding6.read_text() == "0"
    assert calls and all(args[0] == "iptables" for args in calls)
    gateway.down()


def test_server_udp_listener_stays_on_host_while_devices_use_backend(server_config, monkeypatch):
    events = []
    class Socket:
        def bind(self, address): events.append(("listen", address))
        def setblocking(self, value): pass
        def close(self): events.append(("socket-close",))
    class Backend:
        name = "v4hs-aabbccdd"
        def __init__(self, cfg): assert cfg == server_config
        def up(self): events.append(("isolated-devices",)); return 700, 701
        def close(self): events.append(("backend-close",))
    monkeypatch.setattr(server.socket, "socket", lambda *_args: Socket())
    monkeypatch.setattr(server.os, "geteuid", lambda: 0)
    monkeypatch.setattr(server.signal, "signal", lambda *_args: None)
    monkeypatch.setenv("SNIFF4HOUND_DESKTOP", "0")
    monkeypatch.setattr(server, "ServerNetwork", Backend)
    monkeypatch.setattr(server, "start_capture", lambda cfg, name: events.append(("capture", name)))
    def loop(instance, _stop, reload_config=None):
        assert instance.status()["role"] == "server"
        assert instance.status()["network_namespace"] == Backend.name
        assert instance.tun_fd == 700
    monkeypatch.setattr(server.Server, "loop", loop)
    server.serve(server_config)
    assert events == [("listen", ("0.0.0.0", 51821)), ("isolated-devices",), ("capture", Backend.name), ("backend-close",), ("socket-close",)]


def test_server_can_bind_dual_stack_udp_listener(server_config, monkeypatch):
    server_config["listen"] = "[::]:51821"
    events = []
    class Socket:
        def setsockopt(self, level, option, value): events.append(("option", level, option, value))
        def bind(self, address): events.append(("listen", address))
        def setblocking(self, value): pass
        def close(self): events.append(("socket-close",))
    class Backend:
        name = "v4hs-aabbccdd"
        def __init__(self, _cfg): pass
        def up(self): return 700, 701
        def close(self): events.append(("backend-close",))
        def details(self): return {}
    families = []
    monkeypatch.setattr(server.socket, "socket", lambda family, kind: (families.append((family, kind)), Socket())[1])
    monkeypatch.setattr(server.os, "geteuid", lambda: 0)
    monkeypatch.setattr(server.signal, "signal", lambda *_args: None)
    monkeypatch.setenv("SNIFF4HOUND_DESKTOP", "0")
    monkeypatch.setattr(server, "ServerNetwork", Backend)
    monkeypatch.setattr(server, "start_capture", lambda *_args: None)
    monkeypatch.setattr(server.Server, "loop", lambda *_args, **_kwargs: None)
    server.serve(server_config)
    assert families == [(socket.AF_INET6, socket.SOCK_DGRAM)]
    assert ("listen", ("::", 51821)) in events
    assert ("option", socket.IPPROTO_IPV6, socket.IPV6_V6ONLY, 0) in events
    assert ("option", socket.IPPROTO_IPV6, server.IPV6_RECVPKTINFO, 1) in events


def test_mitm_rules_and_listener_are_created_only_inside_server_namespace(server_config, monkeypatch):
    from vpn4hound.mitm.proxy import Proxy
    state = {"scope": "host", "calls": []}
    @contextmanager
    def isolated(_name):
        state["scope"] = "server"
        try:
            yield
        finally:
            state["scope"] = "host"
    monkeypatch.setattr(network, "active_namespace", lambda _run: "v4hs-aabbccdd")
    monkeypatch.setattr(network, "namespace", isolated)
    monkeypatch.setattr(cli.os, "geteuid", lambda: 0)
    monkeypatch.setattr("vpn4hound.tunnel.tun.sh", lambda *args, **_kwargs: state["calls"].append((state["scope"], args)))
    monkeypatch.setattr(Proxy, "serve", lambda *_args: state["calls"].append((state["scope"], ("listen",))))
    monkeypatch.setattr(signal, "signal", lambda *_args: None)
    cli.main(["mitm", "run"])
    assert state["scope"] == "host"
    assert state["calls"] and all(scope == "server" for scope, _args in state["calls"])
    assert any("-I" in args for _scope, args in state["calls"])
    assert any("-D" in args for _scope, args in state["calls"])
    # QUIC/DoT blocking is off by default and never leaves the server namespace when enabled.
    assert not any("853" in args for _scope, args in state["calls"])
    state["calls"].clear()
    (config.home() / "mitm.json").write_text(json.dumps({"domains": [], "port": 8443, "block_quic": True}))
    cli.main(["mitm", "run"])
    quic = [(scope, args) for scope, args in state["calls"] if "853" in args or "udp" in args]
    assert quic and all(scope == "server" for scope, _args in quic) and any("-D" in args for _scope, args in quic)


def test_terminal_mitm_has_no_fallback_to_host_network(server_config, tmp_path, monkeypatch):
    monkeypatch.setattr(cli.os, "geteuid", lambda: 0)
    monkeypatch.setattr("vpn4hound.tunnel.tun.sh", lambda *_args, **_kwargs: pytest.fail("Attempted to change host firewall"))
    with pytest.raises(SystemExit, match="Start the isolated server listener first"):
        cli.main(["mitm", "run"])
    assert not (tmp_path / "data/mitm.db").exists()

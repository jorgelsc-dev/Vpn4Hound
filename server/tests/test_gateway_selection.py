import json

import pytest

from vpn4hound.tunnel import nat


@pytest.mark.parametrize("routes,expected", [
    ([{"dst": "default", "dev": "wlan0"}], "wlan0"),
    ([{"dev": "slow0", "metric": 600}, {"dev": "eth0", "metric": 100}], "eth0"),
    ([{"dev": "down0", "flags": ["linkdown"]}, {"dev": "wlan0"}], "wlan0"),
    ([{"type": "blackhole"}, {"dev": "eth0"}], "eth0"),
    ([{"nexthops": [{"dev": "bad0", "flags": ["dead"]}, {"dev": "eth0"}]}], "eth0"),
])
def test_gateway_uses_main_table_even_with_local_client_policy(monkeypatch, routes, expected):
    calls = []
    def run(*args):
        calls.append(args)
        # A local route lookup is deliberately different, as with iif lo
        # policy routing installed by an already connected same-host CLI.
        return "1.1.1.1 dev vpn4h1 table 51820" if "get" in args else json.dumps(routes)
    monkeypatch.setattr(nat, "sh", run)
    assert nat.default_iface() == expected
    assert calls == [("ip", "-j", "-4", "route", "show", "table", "main", "default")]


@pytest.mark.parametrize("routes", [[], [{"dev": "bad name"}], [{"type": "unreachable"}], [{"dev": "eth0", "flags": ["linkdown"]}]])
def test_gateway_fails_without_guessing_an_interface(monkeypatch, routes):
    monkeypatch.setattr(nat, "sh", lambda *_: json.dumps(routes))
    with pytest.raises(ValueError, match="No usable IPv4 default gateway"):
        nat.default_iface()

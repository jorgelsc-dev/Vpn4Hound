import json

import pytest

from vpn4hound.cli import main
from vpn4hound.tunnel import config, endpoint


def test_explicit_listen_address_needs_no_network_probe(monkeypatch):
    monkeypatch.setattr(endpoint.socket, "socket", lambda *_args: pytest.fail("unnecessary network probe"))
    assert endpoint.endpoint_suggestion({"listen": "192.0.2.44:12345"}) == {
        "suggestedHost": "192.0.2.44", "suggestedPort": 12345, "addressSource": "listen",
    }


@pytest.mark.parametrize("source,expected", [("192.168.1.50", "192.168.1.50"), ("127.0.0.1", ""), ("0.0.0.0", "")])
def test_route_probe_only_connects_udp_without_sending(monkeypatch, source, expected):
    class Probe:
        def __enter__(self):
            return self

        def __exit__(self, *_args):
            pass

        def connect(self, address):
            assert address == ("192.0.2.1", 9)

        def getsockname(self):
            return source, 12345

    monkeypatch.setattr(endpoint.socket, "socket", lambda *_args: Probe())
    hint = endpoint.endpoint_suggestion({"listen": "0.0.0.0:23456"})
    assert hint["suggestedHost"] == expected
    assert hint["suggestedPort"] == 23456


def test_unavailable_route_leaves_host_empty(monkeypatch):
    def unavailable(*_args):
        raise OSError("offline")

    monkeypatch.setattr(endpoint.socket, "socket", unavailable)
    assert endpoint.endpoint_suggestion({})["suggestedHost"] == ""


def test_suggestion_cli_outputs_only_public_address_hints(tmp_path, monkeypatch, capsys):
    monkeypatch.setenv("VPN4HOUND_HOME", str(tmp_path))
    server = config.init_server(listen="192.0.2.44:12345")
    main(["suggest-endpoint", "--json"])
    output = capsys.readouterr()
    assert json.loads(output.out) == {
        "suggestedHost": "192.0.2.44", "suggestedPort": 12345, "addressSource": "listen",
    }
    assert server["private_key"] not in output.out + output.err

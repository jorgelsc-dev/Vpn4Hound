import json
import os
import subprocess
import sys

import pytest

from vpn4hound.desktop_export import endpoint_suggestion, export_credentials
from vpn4hound.tunnel import config


def test_missing_peer_requests_setup_without_creating_one(tmp_path, monkeypatch):
    monkeypatch.setenv("VPN4HOUND_HOME", str(tmp_path))
    config.init_server()
    result = export_credentials("peer")
    assert result["code"] == "no_peers"
    assert result["peers"] == []
    assert not config.load()["peers"]


def test_peer_setup_suggests_configured_server_address_and_port(tmp_path, monkeypatch):
    monkeypatch.setenv("VPN4HOUND_HOME", str(tmp_path))
    config.init_server(listen="192.0.2.44:12345")
    result = export_credentials("peer")
    assert result["suggestedHost"] == "192.0.2.44"
    assert result["suggestedPort"] == 12345
    assert result["addressSource"] == "listen"


def test_offline_lan_detection_leaves_host_empty_not_fabricated(monkeypatch):
    def unavailable(*_args):
        raise OSError("network unavailable")
    monkeypatch.setattr("vpn4hound.tunnel.endpoint.socket.socket", unavailable)
    assert endpoint_suggestion({"listen": "0.0.0.0:51821"})["suggestedHost"] == ""


def test_create_then_export_preserves_existing_client_key(tmp_path, monkeypatch):
    monkeypatch.setenv("VPN4HOUND_HOME", str(tmp_path))
    config.init_server()
    first = export_credentials("peer", "electron", "vpn.example.com:51821", create=True)
    again = export_credentials("peer")
    assert first["created"] and not again["created"]
    assert json.loads(first["content"]) == json.loads(again["content"])
    assert len(config.load()["peers"]) == 1
    assert again["filename"] == "vpn4hound-electron.json"


def test_multiple_peers_require_selection_not_silent_key_export(tmp_path, monkeypatch):
    monkeypatch.setenv("VPN4HOUND_HOME", str(tmp_path))
    config.init_server()
    config.add_peer("one", "vpn.example.com:51821")
    config.add_peer("two", "vpn.example.com:51821")
    result = export_credentials("peer")
    assert result["code"] == "choose_peer"
    assert result["peers"] == ["one", "two"]
    assert "content" not in result
    assert json.loads(export_credentials("peer", "two")["content"])["address"] == "10.77.0.3/24"


def test_exports_only_public_ca_and_preserves_it(tmp_path, monkeypatch):
    monkeypatch.setenv("VPN4HOUND_HOME", str(tmp_path))
    first = export_credentials("ca")
    assert "BEGIN CERTIFICATE" in first["content"]
    assert "PRIVATE KEY" not in first["content"]
    assert export_credentials("ca")["content"] == first["content"]
    assert (tmp_path / "mitm" / "ca.key").stat().st_mode & 0o777 == 0o600


@pytest.mark.parametrize("name,endpoint", [("../other", "vpn.example.com:51821"), ("valid", "0.0.0.0:51821"), ("valid", "example.com:99999")])
def test_invalid_creation_does_not_change_server(tmp_path, monkeypatch, name, endpoint):
    monkeypatch.setenv("VPN4HOUND_HOME", str(tmp_path))
    config.init_server()
    with pytest.raises(ValueError):
        export_credentials("peer", name, endpoint, create=True)
    assert not config.load()["peers"]


def test_desktop_command_uses_explicit_home_and_private_json_pipe(tmp_path, monkeypatch):
    monkeypatch.setenv("VPN4HOUND_HOME", str(tmp_path))
    config.init_server()
    config.add_peer("test", "vpn.example.com:51821")
    result = subprocess.run([sys.executable, "-m", "vpn4hound.cli", "desktop-export", "peer", "--home", str(tmp_path)],
                            capture_output=True, text=True, env={**os.environ, "VPN4HOUND_HOME": str(tmp_path / "unused")}, check=True)
    assert json.loads(result.stdout)["filename"] == "vpn4hound-test.json"
    assert not result.stderr

import json
import stat

import pytest

from vpn4hound.tunnel import config


@pytest.fixture
def server():
    config.init_server()
    return (config.home() / "server.json").read_bytes()


def fail_write_for(monkeypatch, filename):
    real = config._write

    def write(path, data):
        if path.name == filename:
            raise OSError("injected")
        real(path, data)

    monkeypatch.setattr(config, "_write", write)


def profile():
    return config.home() / "peers" / "phone.json"


def test_add_peer_fails_writing_profile_leaves_nothing(server, monkeypatch):
    fail_write_for(monkeypatch, "phone.json")
    with pytest.raises(OSError):
        config.add_peer("phone", "vpn.example.com:51821")
    assert not profile().exists() and (config.home() / "server.json").read_bytes() == server


def test_add_peer_fails_writing_server_rolls_back_profile(server, monkeypatch):
    fail_write_for(monkeypatch, "server.json")
    with pytest.raises(OSError):
        config.add_peer("phone", "vpn.example.com:51821")
    assert not profile().exists() and (config.home() / "server.json").read_bytes() == server


def test_add_peer_keeps_private_permissions():
    config.init_server()
    config.add_peer("phone", "vpn.example.com:51821")
    assert stat.S_IMODE(profile().stat().st_mode) == 0o600
    assert stat.S_IMODE(profile().parent.stat().st_mode) == 0o700


def test_orphan_profile_is_not_registered_and_is_replaced_by_add(server):
    profile().parent.mkdir(mode=0o700)
    profile().write_text(json.dumps({"private_key": "stale"}))
    assert config.list_peers() == []
    client = config.add_peer("phone", "vpn.example.com:51821")
    assert json.loads(profile().read_text()) == client and config.list_peers()[0]["name"] == "phone"


def test_remove_peer_fails_writing_server_keeps_both(server, monkeypatch):
    config.add_peer("phone", "vpn.example.com:51821")
    before = (config.home() / "server.json").read_bytes(), profile().read_bytes()
    fail_write_for(monkeypatch, "server.json")
    with pytest.raises(OSError):
        config.remove_peer("phone")
    assert ((config.home() / "server.json").read_bytes(), profile().read_bytes()) == before


def test_remove_peer_fails_deleting_profile_restores_registration(server, monkeypatch):
    config.add_peer("phone", "vpn.example.com:51821")
    before = (config.home() / "server.json").read_bytes()
    real = config.Path.unlink

    def unlink(self, *args, **kwargs):
        if self.name == "phone.json":
            raise OSError("injected")
        real(self, *args, **kwargs)

    monkeypatch.setattr(config.Path, "unlink", unlink)
    with pytest.raises(OSError):
        config.remove_peer("phone")
    assert profile().exists() and json.loads((config.home() / "server.json").read_text()) == json.loads(before)


def test_remove_peer_cleans_orphan_profile_and_is_idempotent(server):
    profile().parent.mkdir(mode=0o700)
    profile().write_text("{}")
    config.remove_peer("phone")
    config.remove_peer("phone")
    assert not profile().exists()


def test_revoke_peer_keeps_record_but_marks_credential(server):
    config.add_peer("phone", "vpn.example.com:51821")
    config.revoke_peer("phone", "lost device")
    peer = config.load()["peers"][0]
    assert peer["revoked"] is True and peer["revocation_reason"] == "lost device"
    assert config.list_peers() == [{"name": "phone", "ip": peer["ip"]}]


def test_rotate_peer_changes_key_and_retains_previous_during_grace(server):
    original = config.add_peer("phone", "vpn.example.com:51821")
    old_public = config.load()["peers"][0]["public_key"]
    rotated = config.rotate_peer("phone", grace=60)
    current = config.load()["peers"][0]
    assert rotated["private_key"] != original["private_key"]
    assert current["public_key"] != old_public
    assert current["credential_version"] == 2
    assert old_public in current["previous_public_keys"]

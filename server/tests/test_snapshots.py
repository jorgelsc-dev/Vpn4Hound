import json
import stat

import pytest

from test_web_service import lab, certificates, web_request  # noqa: F401  (fixtures)
from vpn4hound import snapshots
from vpn4hound.cli import main
from vpn4hound.tunnel import config

JSON = {"Content-Type": "application/json"}


def test_take_dedupes_is_private_and_excludes_ca_and_keylog():
    config.init_server()
    version = snapshots.current_version()
    assert version and len(version) == 64
    (config.home() / "keylog.txt").write_text("CLIENT_RANDOM secret")
    assert snapshots.current_version() == version
    first = snapshots.take("test")
    assert first and snapshots.take("again") is None
    path = snapshots.root() / first["id"]
    assert stat.S_IMODE(path.stat().st_mode) == 0o700 and stat.S_IMODE((path / "server.json").stat().st_mode) == 0o600
    assert set(first["files"]) == {"server.json"} and not list(path.rglob("keylog*")) and not (path / "mitm").exists()
    config.add_peer("phone", "vpn.example.com:51821")
    assert snapshots.current_version() != version


def test_restore_rolls_back_peers_and_is_itself_reversible():
    config.init_server()
    before = snapshots.take("baseline")["id"]
    config.add_peer("phone", "vpn.example.com:51821")
    snapshots.restore(before)
    assert config.list_peers() == [] and not (config.home() / "peers" / "phone.json").exists()
    undo = next(m for m in snapshots.list_snapshots() if m["reason"] == f"before restoring {before}")
    snapshots.restore(undo["id"])
    assert [p["name"] for p in config.list_peers()] == ["phone"]


def test_tampered_or_unknown_snapshot_is_refused_and_nothing_changes():
    config.init_server()
    snap = snapshots.take("t")["id"]
    live = (config.home() / "server.json").read_bytes()
    (snapshots.root() / snap / "server.json").write_text('{"private_key": "attacker"}')
    for bad in (snap, "../x", "nope"):
        with pytest.raises(ValueError):
            snapshots.restore(bad)
    assert (config.home() / "server.json").read_bytes() == live


def test_retention_keeps_the_newest(monkeypatch):
    monkeypatch.setattr(snapshots, "KEEP", 3)
    config.init_server()
    for i in range(6):
        (config.home() / "web.json").write_text(json.dumps({"port": 9000 + i}))
        snapshots.take(f"v{i}")
    assert [m["reason"] for m in snapshots.list_snapshots()] == ["v5", "v4", "v3"]


def test_cli_rollback_works_without_the_panel(capsys):
    config.init_server()
    main(["snapshots", "take"])
    snap = capsys.readouterr().out.strip()
    config.add_peer("phone", "vpn.example.com:51821")
    main(["snapshots", "verify", snap])
    main(["snapshots", "restore", snap])
    assert config.list_peers() == []


def test_panel_changes_are_snapshotted_and_restore_needs_confirmation(lab):
    with lab() as (ui, _proxy, _origin):
        config.init_server()
        assert web_request(ui, "/api/manage/peers", method="POST", body=json.dumps({"name": "phone", "endpoint": "vpn.example.com:51821"}), headers=JSON)[0] == 200
        listed = json.loads(web_request(ui, "/api/manage/snapshots")[2])["snapshots"]
        assert listed[0]["reason"] == "before POST /api/manage/peers" and listed[0]["author"] == "bootstrap"
        assert "PRIVATE" not in json.dumps(listed) and "private_key" not in json.dumps(listed)
        restore = lambda payload: web_request(ui, "/api/manage/snapshots/restore", method="POST", body=json.dumps(payload), headers=JSON)[0]
        assert restore({"id": listed[0]["id"]}) == 400 and config.list_peers()
        assert restore({"id": listed[0]["id"], "confirm": "restore"}) == 200 and config.list_peers() == []

import base64
import json
import time

import pytest
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.hazmat.primitives import serialization

from test_web_service import lab, certificates, web_request  # noqa: F401  (fixtures)
from test_web_rbac import login
from vpn4hound import changes, cli, snapshots
from vpn4hound.tunnel import config, network

JSON = {"Content-Type": "application/json"}
GOOD = {"default": "allow", "rules": []}


@pytest.fixture
def staged(monkeypatch):
    launched = []
    monkeypatch.setattr(changes, "launch_watchdog", lambda: launched.append(1))
    config.init_server()
    config._write(config.home() / "policy.json", GOOD)
    return launched


def fake_clock(start=1000.0):
    now = [start]
    return now, (lambda: now[0]), (lambda seconds: now.__setitem__(0, now[0] + seconds))


def test_invalid_change_is_never_staged_and_activation_is_manual(staged):
    with pytest.raises(ValueError):
        changes.prepare("policy.json", {"default": "maybe"}, "admin")
    with pytest.raises(ValueError):
        changes.prepare("server.json", {}, "admin")
    item = changes.prepare("policy.json", {"default": "drop", "rules": []}, "admin", "lock down")
    with pytest.raises(ValueError, match="manual"):
        changes.activate(item["id"], "admin", "yes")
    assert json.loads((config.home() / "policy.json").read_text()) == GOOD  # nothing changed yet


def test_tampered_staged_change_is_refused(staged):
    item = changes.prepare("policy.json", {"default": "drop", "rules": []}, "admin")
    path = config.home() / "staged" / f"{item['id']}.json"
    data = json.loads(path.read_text())
    data["document"]["default"] = "allow"
    path.write_text(json.dumps(data))
    with pytest.raises(ValueError, match="altered"):
        changes.activate(item["id"], "admin", "activate")


def test_failed_health_window_rolls_back_and_records_it(staged):
    item = changes.prepare("policy.json", {"default": "drop", "rules": []}, "admin", "test")
    changes.activate(item["id"], "admin", "activate")
    assert staged == [1] and json.loads((config.home() / "policy.json").read_text())["default"] == "drop"
    _now, clock, sleep = fake_clock(time.time())
    config._write(config.home() / "web.json", {"port": 9999})  # unrelated change during the window
    checks = iter([None, None, "VPN server stopped publishing status"])
    result = changes.run_window(sleep=sleep, clock=clock, check=lambda _baseline: next(checks))
    assert result["state"] == "rolled_back"
    assert json.loads((config.home() / "policy.json").read_text()) == GOOD
    assert json.loads((config.home() / "web.json").read_text()) == {"port": 9999}
    events = [e["event"] for e in changes.history()]
    assert events == ["prepared", "activated", "rolled_back"]
    assert "document" not in json.dumps(changes.history())


def test_crashing_health_check_rolls_back(staged):
    item = changes.prepare("policy.json", {"default": "drop", "rules": []}, "admin")
    changes.activate(item["id"], "admin", "activate")
    _now, clock, sleep = fake_clock(time.time())
    result = changes.run_window(sleep=sleep, clock=clock, check=lambda _b: 1 / 0)
    assert result["state"] == "rolled_back" and "ZeroDivisionError" in result["reason_failed"]
    assert json.loads((config.home() / "policy.json").read_text()) == GOOD


def test_healthy_window_passes_and_a_second_activation_waits(staged):
    first = changes.prepare("policy.json", {"default": "drop", "rules": []}, "admin")
    second = changes.prepare("dns.json", {"enabled": False}, "admin")
    changes.activate(first["id"], "admin", "activate")
    with pytest.raises(ValueError, match="validation window"):
        changes.activate(second["id"], "admin", "activate")
    _now, clock, sleep = fake_clock(time.time())
    assert changes.run_window(sleep=sleep, clock=clock, check=lambda _b: None)["state"] == "passed"
    assert json.loads((config.home() / "policy.json").read_text())["default"] == "drop"
    changes.activate(second["id"], "admin", "activate")


def test_health_only_flags_regressions(tmp_path, monkeypatch):
    run = tmp_path / "server-run"
    run.mkdir(exist_ok=True)
    (run / "status.json").write_text(json.dumps({"role": "server", "updated": time.time(), "policy": {"error": "old"}}))
    assert changes.health({"serverFresh": True, "policyError": True}) is None
    (run / "status.json").write_text(json.dumps({"role": "server", "updated": time.time() - 60}))
    assert "stopped" in changes.health({"serverFresh": True})
    assert changes.health({"serverFresh": False}) is None
    assert "panel" in changes.health({"panelPort": 1})


def test_probes_flag_only_targets_that_worked_before(monkeypatch):
    import socket
    listener = socket.socket()
    listener.bind(("127.0.0.1", 0))
    listener.listen()
    port = listener.getsockname()[1]
    config._write(config.home() / "watchdog.json", {"tcp": [f"127.0.0.1:{port}"]})
    baseline = {"probes": [name for name, ok in changes.probes({}).items() if ok]}
    assert baseline["probes"] == [f"tcp 127.0.0.1:{port}"] and changes.health(baseline) is None
    listener.close()
    assert "probe failed" in changes.health(baseline)
    config._write(config.home() / "watchdog.json", {"https": ["http://plain"]})
    with pytest.raises(ValueError):
        changes.probe_targets()


def test_panel_stages_simulates_and_activates_with_roles(lab, monkeypatch):
    monkeypatch.setattr(changes, "launch_watchdog", lambda: None)
    with lab() as (ui, _proxy, _origin):
        config.init_server()
        post = lambda path, body: web_request(ui, path, method="POST", body=json.dumps(body), headers=JSON)
        status, _h, body = post("/api/manage/changes", {"file": "policy.json", "document": GOOD, "reason": "r"})
        staged = json.loads(body)
        assert status == 200 and "simulation" in staged
        assert post("/api/manage/changes/activate", {"id": staged["id"]})[0] == 400
        assert post("/api/manage/changes/activate", {"id": staged["id"], "confirm": "activate"})[0] == 200
        state = json.loads(web_request(ui, "/api/manage/changes")[2])
        assert state["window"]["state"] == "validating" and state["window"]["baseline"]["panelPort"] == ui.server_port
        assert login(ui, "operator")("/api/manage/changes/activate", "POST", {"id": "x", "confirm": "activate"}) == 403


def test_crashed_server_resources_are_recovered_and_only_its_own(monkeypatch):
    calls = []
    monkeypatch.setattr(network.tun, "sh", lambda *args, check=True: calls.append(args) or "")
    path = network.journal_path()
    path.parent.mkdir(parents=True, exist_ok=True)
    tag = ["-m", "comment", "--comment", "vpn4hound"]
    path.write_text(json.dumps({"pid": 999999999, "namespace": "v4hs-0123abcd", "hostLink": "v4hh0123abcd", "forwarding": {},
                                "hostRules": [["iptables", "-t", "nat", "-D", "POSTROUTING", "-j", "MASQUERADE", *tag],
                                              ["iptables", "-F"], ["ip", "link", "del", "eth0", *tag]]}))
    removed = network.recover_crashed()
    assert removed == {"rules": 1, "namespace": "v4hs-0123abcd", "hostLink": "v4hh0123abcd"}
    assert ("iptables", "-F") not in calls and not path.exists()
    assert ("ip", "netns", "del", "v4hs-0123abcd") in calls
    assert network.recover_crashed() is None


def test_signed_update_is_verified_never_installed(tmp_path, capsys):
    key = Ed25519PrivateKey.generate()
    (config.home()).mkdir(parents=True, exist_ok=True)
    (config.home() / "update-signing.pub").write_bytes(key.public_key().public_bytes(
        serialization.Encoding.PEM, serialization.PublicFormat.SubjectPublicKeyInfo))
    artifact = tmp_path / "vpn4hound-9.9.9.whl"
    artifact.write_bytes(b"release bytes")
    (tmp_path / "good.sig").write_text(base64.b64encode(key.sign(artifact.read_bytes())).decode())
    (tmp_path / "bad.sig").write_bytes(Ed25519PrivateKey.generate().sign(artifact.read_bytes()))
    assert changes.verify_update(artifact, tmp_path / "good.sig")["bytes"] == 13
    with pytest.raises(ValueError, match="do not install"):
        changes.verify_update(artifact, tmp_path / "bad.sig")
    cli.main(["update-verify", str(artifact), str(tmp_path / "good.sig")])
    assert "Signature valid" in capsys.readouterr().out

import json
import os
import socket

import pytest

from test_server_logic import setup, ip_packet
from test_web_service import lab, certificates, web_request  # noqa: F401  (fixtures)
from test_web_rbac import login
from vpn4hound import evidence


def frames(n, start=1000.0):
    return [(start + i, b"\x02" * 12 + b"\x08\x00" + ip_packet("10.77.0.2", "8.8.8.8", bytes([i % 256]) * 8)) for i in range(n)]


def test_recorder_seals_window_with_hash_and_operator(monkeypatch):
    recorder = evidence.Recorder()
    clock = [1000.0]
    monkeypatch.setattr(evidence.time, "time", lambda: clock[0])
    for ts, frame in frames(200, start=900.0):  # 900..1099
        clock[0] = ts
        recorder.add(frame)
    recorder.trigger({"reason": "alert 42", "operator": "abc"})  # at 1099
    started = []
    monkeypatch.setattr(evidence.threading, "Thread", lambda target, args, daemon: type("T", (), {"start": lambda self: started.append(target(*args))})())
    recorder.tick(now=1099 + evidence.POST - 1)
    assert not started  # post-trigger window still open
    recorder.tick(now=1099 + evidence.POST)
    [manifest] = started
    assert manifest["packets"] == 31 and not manifest["truncated"] and manifest["operator"] == "abc"
    checked, data = evidence.verify(manifest["id"])
    assert checked == manifest and len(evidence.read_pcap(data)) == 31
    assert (evidence.directory() / f"{manifest['id']}.pcap").stat().st_mode & 0o777 == 0o600


def test_ring_overflow_marks_truncation(monkeypatch):
    monkeypatch.setattr(evidence, "RING_FRAMES", 10)
    recorder = evidence.Recorder()
    clock = [0.0]
    monkeypatch.setattr(evidence.time, "time", lambda: clock[0])
    for ts, frame in frames(50, start=100.0):
        clock[0] = ts
        recorder.add(frame)
    when = clock[0]
    manifest = evidence.seal(list(recorder.ring), when, {}, recorder.overflowed_since >= when - evidence.PRE)
    assert manifest["truncated"] and manifest["packets"] == 10


def test_tampered_or_cut_evidence_is_rejected():
    manifest = evidence.seal(frames(5), 1000.0, {"reason": "t"}, False)
    path = evidence.directory() / f"{manifest['id']}.pcap"
    path.write_bytes(path.read_bytes()[:-3])
    with pytest.raises(ValueError):
        evidence.verify(manifest["id"])
    for bad in ("../x", "nope"):
        with pytest.raises(ValueError):
            evidence.verify(bad)


def test_replay_never_opens_a_network_path(monkeypatch):
    manifest = evidence.seal(frames(3), 1000.0, {}, False)
    monkeypatch.setattr(socket, "socket", lambda *a, **k: pytest.fail("replay tried to open a socket"))
    monkeypatch.setattr(os, "open", lambda *a, **k: pytest.fail("replay tried to open a device"))
    rows = evidence.replay(manifest["id"])
    assert [r["dst"] for r in rows] == ["8.8.8.8"] * 3


def test_retention_quota(monkeypatch):
    monkeypatch.setattr(evidence, "KEEP", 2)
    for i in range(4):
        evidence.seal(frames(2, start=1000.0 + i * 100), 1000.0 + i * 100, {}, False)
    assert len(evidence.list_evidence()) == 2 and len(list(evidence.directory().glob("*.pcap"))) == 2


def test_server_feeds_the_ring_and_signal_request_is_validated(tmp_path, monkeypatch):
    srv, cli, _srv_sock, cli_sock, _r = setup(tmp_path, monkeypatch)
    srv.mirror_fd = os.pipe()[1]
    cli.on_tun(ip_packet("10.77.0.2", "8.8.8.8"))
    srv.on_udp(cli_sock.out[-1][0], ("1.2.3.4", 5555))
    assert len(srv.evidence.ring) == 1
    with pytest.raises(ValueError, match="No running"):
        evidence.request("x", "y")


def test_panel_lists_downloads_audited_and_auditor_is_denied(lab, monkeypatch):
    with lab() as (ui, _proxy, _origin):
        manifest = evidence.seal(frames(4), 1000.0, {"reason": "case-7"}, False)
        listed = json.loads(web_request(ui, "/api/manage/evidence")[2])["evidence"]
        assert listed[0]["sha256"] == manifest["sha256"]
        status, headers, body = web_request(ui, f"/api/manage/evidence/{manifest['id']}.pcap")
        assert status == 200 and body[:4] == b"\xd4\xc3\xb2\xa1"
        assert login(ui, "auditor")(f"/api/manage/evidence/{manifest['id']}.pcap") == 403
        assert login(ui, "analyst")(f"/api/manage/evidence/{manifest['id']}.pcap") == 200
        assert login(ui, "analyst")("/api/manage/evidence", "POST", {"reason": "x"}) == 403
        killed = []
        monkeypatch.setattr(evidence.os, "kill", lambda pid, sig: killed.append((pid, sig)))
        run = evidence.request_path().parent
        run.mkdir(parents=True, exist_ok=True)
        (run / "status.json").write_text(json.dumps({"role": "server", "updated": __import__("time").time(), "pid": 4242}))
        assert web_request(ui, "/api/manage/evidence", method="POST", body=json.dumps({"reason": "case-8"}), headers={"Content-Type": "application/json"})[0] == 200
        assert killed and killed[0][0] == 4242 and json.loads(evidence.request_path().read_text())["reason"] == "case-8"
        events = json.loads(web_request(ui, "/api/manage/audit?limit=1000")[2])["events"]
        assert any(e["action"].endswith(".pcap") and e["result"] == 200 for e in events)

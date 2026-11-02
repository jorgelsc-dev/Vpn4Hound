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
    class Inline:  # run the single sealing worker synchronously
        def __init__(self, target, args, daemon):
            self.run = lambda: target(*args)

        def start(self):
            self.run()

        def is_alive(self):
            return False

    monkeypatch.setattr(evidence.threading, "Thread", Inline)
    recorder.tick(now=1099 + evidence.POST - 1)
    assert not evidence.list_evidence()  # post-trigger window still open
    recorder.tick(now=1099 + evidence.POST)
    [manifest] = evidence.list_evidence()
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


def test_pcapng_filter_redaction_and_alert_chain_are_verified():
    mixed = frames(2) + [(1003.0, b"\x02" * 12 + b"\x08\x00" + ip_packet("10.77.0.9", "1.1.1.1", b"secret!!"))]
    manifest = evidence.seal(mixed, 1000.0, {"format": "pcapng", "peer": "phone", "peer_ip": "10.77.0.2",
                                                       "redaction": "payload", "alert_id": "alert-42",
                                                       "policy_version": "p1"}, False)
    assert manifest["format"] == "pcapng" and manifest["packets"] == 2
    assert manifest["alertId"] == "alert-42" and manifest["policyVersion"] == "p1" and manifest["filter"]["peer"] == "phone"
    checked, data = evidence.verify(manifest["id"])
    assert checked == manifest and len(evidence.read_pcapng(data)) == 2
    assert b"secret!!" not in data and (evidence.directory() / f"{manifest['id']}.pcapng").is_file()
    assert len(evidence.replay(manifest["id"])) == 2


def test_flow_filter_keeps_only_matching_addresses():
    selected = frames(2) + [(1003.0, b"\x02" * 12 + b"\x08\x00" + ip_packet("10.77.0.9", "1.1.1.1"))]
    manifest = evidence.seal(selected, 1000.0, {"flow": {"src": "10.77.0.2", "dst": "8.8.8.8"}}, False)
    assert manifest["packets"] == 2 and manifest["filter"]["flow"]["src"] == "10.77.0.2"


def test_quota_refuses_new_captures_instead_of_deleting_old_ones(monkeypatch):
    monkeypatch.setattr(evidence, "KEEP", 2)
    kept = [evidence.seal(frames(2, start=1000.0 + i * 100), 1000.0 + i * 100, {}, False)["id"] for i in range(2)]
    with pytest.raises(ValueError, match="quota"):
        evidence.seal(frames(2, start=1500.0), 1500.0, {}, False)
    assert sorted(m["id"] for m in evidence.list_evidence()) == sorted(kept)
    evidence.delete(kept[0])
    evidence.seal(frames(2, start=1600.0), 1600.0, {}, False)
    assert len(evidence.list_evidence()) == 2


def test_overlapping_requests_merge_into_one_window_and_one_worker(monkeypatch):
    recorder = evidence.Recorder()
    assert recorder.trigger({"reason": "a"}) and not recorder.trigger({"reason": "b"})
    assert len(recorder.pending) == 1
    started = []

    class Worker:
        def __init__(self, target, args, daemon):
            started.append(args)

        def start(self):
            pass

        def is_alive(self):
            return True

    monkeypatch.setattr(evidence.threading, "Thread", Worker)
    when = recorder.pending[0][0]
    recorder.tick(now=when + evidence.POST)
    assert recorder.trigger({"reason": "c"})
    recorder.tick(now=when + 10 * evidence.POST)  # previous seal still running: wait
    assert len(started) == 1 and len(recorder.pending) == 1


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
        assert web_request(ui, "/api/manage/evidence", method="POST", body=json.dumps({"reason": "again"}), headers={"Content-Type": "application/json"})[0] == 400  # one pending at a time
        assert login(ui, "operator")("/api/manage/evidence/delete", "POST", {"id": manifest["id"], "confirm": "delete"}) == 403
        assert web_request(ui, "/api/manage/evidence/delete", method="POST", body=json.dumps({"id": manifest["id"]}), headers={"Content-Type": "application/json"})[0] == 400
        assert web_request(ui, "/api/manage/evidence/delete", method="POST", body=json.dumps({"id": manifest["id"], "confirm": "delete"}), headers={"Content-Type": "application/json"})[0] == 200
        events = json.loads(web_request(ui, "/api/manage/audit?limit=1000")[2])["events"]
        assert any(e["action"].endswith(".pcap") and e["result"] == 200 for e in events)
        assert any(e["action"].endswith("/evidence/delete") and e["result"] == 200 and e["role"] == "admin" for e in events)


def test_non_admins_cannot_consume_the_admin_reserve_and_are_rate_limited(monkeypatch):
    monkeypatch.setattr(evidence, "KEEP", 5)
    for i in range(4):  # 80 % of 5
        evidence.seal(frames(1, start=2000.0 + i), 2000.0 + i, {"role": "operator"}, False)
    with pytest.raises(ValueError, match="reserved"):
        evidence.seal(frames(1, start=2100.0), 2100.0, {"role": "operator"}, False)
    assert evidence.seal(frames(1, start=2200.0), 2200.0, {"role": "admin"}, False)  # admin slot still free
    from vpn4hound import diagnostics
    assert any(c["code"] == "evidence_storage" for c in diagnostics.diagnose()["checks"])


def test_non_admin_requests_are_rate_limited_per_actor(monkeypatch):
    import time as clock
    run = evidence.request_path().parent
    run.mkdir(parents=True, exist_ok=True)
    (run / "status.json").write_text(json.dumps({"role": "server", "updated": clock.time(), "pid": 4242}))
    monkeypatch.setattr(evidence.os, "kill", lambda pid, sig: None)
    monkeypatch.setattr(evidence, "_last_request", {})
    evidence.request("first", "op1", "operator")
    evidence.request_path().unlink()  # consumed by the server
    with pytest.raises(ValueError, match="per 10 minutes"):
        evidence.request("second", "op1", "operator")
    evidence.request("other actor", "op2", "operator")
    evidence.request_path().unlink()
    evidence.request("admin is not limited", "boot", "admin")

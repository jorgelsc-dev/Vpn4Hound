import json
import sqlite3
import time
from datetime import datetime, timezone
from types import SimpleNamespace

import pytest

from vpn4hound import cli, diagnostics
from vpn4hound.inspect import capture_service
from vpn4hound.paths import packet_db
from vpn4hound.tunnel import config, server
from test_web_service import lab, certificates, web_request


@pytest.fixture
def isolated(tmp_path, monkeypatch):
    monkeypatch.setenv("VPN4HOUND_HOME", str(tmp_path / "config"))
    monkeypatch.setenv("VPN4HOUND_RUN", str(tmp_path / "run"))
    monkeypatch.setenv("VPN4HOUND_DATA", str(tmp_path / "data"))
    monkeypatch.setenv("SNIFF4HOUND_DB_PATH", str(tmp_path / "packets.db"))
    return tmp_path


def test_event_fields_rotation_filters_and_permissions(isolated, monkeypatch):
    monkeypatch.setattr(diagnostics, "MAX_BYTES", 700)
    for n in range(25):
        diagnostics.emit("vpn", "traffic.summary", rx=n, private_key="temporary-fake-secret", token="temporary-token", body={"secret": True})
    diagnostics.emit("capture", "capture.state", "ERROR", state="idle")
    result = diagnostics.events("capture", 2, "WARNING")
    assert result["rows"][-1]["event"] == "capture.state"
    directory = config.home() / "logs"
    assert (directory / "vpn.ndjson.1").exists()
    for file in directory.iterdir():
        assert file.stat().st_mode & 0o777 == 0o600
        assert file.stat().st_size < 1000
        assert "temporary-fake-secret" not in file.read_text()
        assert "temporary-token" not in file.read_text()
    assert len(list(directory.glob("vpn.ndjson*"))) <= 4
    with pytest.raises(ValueError):
        diagnostics.events("../../server")
    with pytest.raises(ValueError):
        diagnostics.events(limit=501)


def test_event_tail_skips_partial_lines_and_refuses_symlinks(isolated):
    diagnostics.emit("web", "service.started")
    file = config.home() / "logs/web.ndjson"
    with file.open("ab") as output:
        output.write(b"not-json\n")
    assert len(diagnostics.events("web")["rows"]) == 1
    (config.home() / "logs/vpn.ndjson").symlink_to(file)
    with pytest.raises(OSError):
        diagnostics.events("vpn")


def test_capture_heartbeat_io_failure_does_not_stop_capture(isolated, monkeypatch):
    def fail(*_args):
        raise OSError("simulated storage failure")
    monkeypatch.setattr(config, "_write", fail)
    state = diagnostics.publish_capture({"sniffer": {"running": True}})
    assert state["running"] is True
    assert diagnostics.events("capture")["rows"][-1]["event"] == "heartbeat.failed"


def test_diagnosis_identifies_idle_capture_and_empty_tls_scope(isolated, monkeypatch, capsys):
    config._write(diagnostics.run_path() / "status.json", {"role": "server", "updated": time.time(), "peers": [{"rx": 100, "tx": 200}], "private_key": "fake-server-secret"})
    monkeypatch.setattr(diagnostics, "read_capture", lambda: {"available": True, "running": False, "state": "idle", "pipeline": {"persist_mode": "alerts"}})
    report = diagnostics.diagnose()
    checks = {row["code"]: row for row in report["checks"]}
    assert checks["server"]["level"] == checks["peer_traffic"]["level"] == "ok"
    assert checks["capture"]["level"] == "error"
    assert checks["tls_scope"]["level"] == checks["persistence"]["level"] == "warning"
    assert "fake-server-secret" not in json.dumps(report)
    assert report["storage"]["evidence"]["percent"] == 0 and report["storage"]["mitmDb"]["quotaBytes"] == 1024 << 20
    assert report["storage"]["total"]["quotaBytes"] == 1024 << 20 and "storage_total" not in checks
    monkeypatch.setenv("VPN4HOUND_STORAGE_QUOTA_MB", "64")
    big = config.home() / "large-packets.db"
    big.parent.mkdir(parents=True, exist_ok=True)
    with open(big, "wb") as f:
        f.truncate(70 << 20)  # sparse: logical size only
    monkeypatch.setattr(diagnostics, "packet_db", lambda: big)
    flagged = {row["code"]: row for row in diagnostics.diagnose()["checks"]}
    assert flagged["storage_total"]["level"] == "error"
    cli.main(["diagnostics", "--json"])
    assert json.loads(capsys.readouterr().out)["server"]["rx"] == 100


def test_cli_logs_outputs_reusable_ndjson_and_filters(isolated, capsys):
    diagnostics.emit("vpn", "traffic.summary", rx=12)
    diagnostics.emit("capture", "capture.state", "ERROR", state="idle")
    cli.main(["logs", "--component", "capture", "--level", "WARNING", "--json"])
    rows = [json.loads(line) for line in capsys.readouterr().out.splitlines()]
    assert len(rows) == 1 and rows[0]["component"] == "capture" and rows[0]["level"] == "ERROR"


def test_diagnostic_cli_requests_sudo_on_protected_logs(isolated, monkeypatch):
    monkeypatch.setattr(cli.os, "geteuid", lambda: 1000)
    def denied(*_args, **_kwargs):
        raise PermissionError("protected logs")
    monkeypatch.setattr(diagnostics, "events", denied)
    class Elevated(Exception):
        pass
    def elevate(argv):
        assert argv == ["logs", "--json"]
        raise Elevated
    monkeypatch.setattr(cli, "_retry_export_with_sudo", elevate)
    with pytest.raises(Elevated):
        cli.main(["logs", "--json"])


def test_capture_heartbeat_exposes_drops_and_mismatched_datastore(isolated, monkeypatch):
    monkeypatch.setenv("SNIFF4HOUND_DB_PATH", str(isolated / "writer.db"))
    runtime = {"sniffer": {"running": True, "capture_state": "capturing", "ready_interfaces": ["vpn4m0"], "packets_seen": 30,
               "packet_pipeline": {"persist_mode": "all", "processed": 25, "persisted": 20, "cache_dropped": 5}}}
    diagnostics.publish_capture(runtime, paused=True)
    config._write(config.home() / "web.json", {"packets_db": str(isolated / "reader.db")})
    report = diagnostics.diagnose()
    checks = {row["code"]: row for row in report["checks"]}
    assert checks["database_path"]["level"] == checks["resource_guard"]["level"] == "error"
    assert checks["pipeline"]["level"] == "warning"
    assert report["capture"]["source"] == "heartbeat" and report["capture"]["packetsSeen"] == 30


def test_diagnostics_uses_only_read_only_legacy_rpc(isolated, monkeypatch):
    from vpn4hound.inspect.ipc import IpcClient
    run = diagnostics.run_path()
    run.mkdir()
    (run / "capture.sock").touch()
    (run / "capture.token").write_text("temporary-auth-token")
    calls = []
    monkeypatch.setattr(IpcClient, "connect", lambda self: calls.append("connect"))
    monkeypatch.setattr(IpcClient, "call", lambda self, method: calls.append(method) or {"sniffer": {"running": False}})
    monkeypatch.setattr(IpcClient, "close", lambda self: calls.append("close"))
    result = diagnostics.read_capture()
    assert result["source"] == "IPC" and calls == ["connect", "snapshot", "close"]
    assert "temporary-auth-token" not in json.dumps(result)


def test_capture_auto_start_no_longer_waits_for_legacy_frontend(monkeypatch):
    calls = []
    runtime = SimpleNamespace(start=lambda **kwargs: calls.append(kwargs))
    monkeypatch.setattr(capture_service, "CAPTURE_AUTO_START", True)
    monkeypatch.setenv("VPN4HOUND_SERVER_CAPTURE", "1")
    capture_service.start_runtime_capture(runtime)
    assert calls == [{"engine": "sniffer"}]
    monkeypatch.setattr(capture_service, "CAPTURE_AUTO_START", False)
    capture_service.start_runtime_capture(runtime)
    assert len(calls) == 1


def test_server_capture_without_sudo_uid_uses_the_same_explicit_database(isolated, monkeypatch):
    import subprocess
    monkeypatch.setattr(server, "invoking_user", lambda: None)
    monkeypatch.setattr(server, "_chown", lambda *_: None)
    calls = []
    monkeypatch.setattr(subprocess, "Popen", lambda command, **kwargs: calls.append((command, kwargs)) or "child")
    assert server.start_capture({"mirror": "vpn4m0"}, "v4hs-aabbccdd") == "child"
    command, options = calls[0]
    assert command[:4] == ["ip", "netns", "exec", "v4hs-aabbccdd"]
    assert options["env"]["SNIFF4HOUND_DB_PATH"] == str(packet_db())
    assert options["env"]["VPN4HOUND_SERVER_CAPTURE"] == options["env"]["SNIFF4HOUND_CAPTURE_AUTO_START"] == "1"
    assert "SNIFF4HOUND_IPC_TOKEN=" not in " ".join(command)


def test_server_capture_persists_normal_packets_without_rewriting_legacy_setting(isolated, monkeypatch):
    from vpn4hound.inspect.store import SniffStore
    store = SniffStore(isolated / "temporary.db")
    try:
        store.set_packet_pipeline_config({"persist_mode": "alerts"})
        monkeypatch.setenv("VPN4HOUND_SERVER_CAPTURE", "1")
        assert store.get_packet_pipeline_config()["persist_mode"] == "all"
        monkeypatch.delenv("VPN4HOUND_SERVER_CAPTURE")
        assert store.get_packet_pipeline_config()["persist_mode"] == "alerts"
    finally:
        store.close()


def test_diagnostic_web_routes_validate_filters_and_keep_secrets_out(lab):
    with lab() as (ui, _proxy, _origin):
        diagnostics.emit("vpn", "traffic.summary", rx=42, token="temporary-token")
        response = web_request(ui, "/api/manage/diagnostics")
        assert response[0] == 200
        assert "checks" in json.loads(response[2]) and b"temporary-token" not in response[2]
        filtered = json.loads(web_request(ui, "/api/manage/events?component=vpn&limit=1")[2])
        assert filtered["rows"][0]["rx"] == 42
        assert web_request(ui, "/api/manage/events?component=../../server")[0] == 400
        assert web_request(ui, "/api/manage/events?limit=invalid")[0] == 400


def packet_history(path, rows):
    with sqlite3.connect(path) as db:
        db.execute("CREATE TABLE packets (id INTEGER PRIMARY KEY,created_at TEXT,src_ip TEXT,dst_ip TEXT,src_port INTEGER,dst_port INTEGER,proto TEXT,length INTEGER,summary TEXT)")
        db.execute("CREATE INDEX idx_packets_created ON packets(created_at)")
        db.executemany("INSERT INTO packets VALUES (?,?,?,?,?,?,?,?,?)", [
            (i, datetime.fromtimestamp(timestamp, timezone.utc).isoformat(), "10.77.0.2", "192.0.2.53", src, dst, "dns", 70, "temporary-sensitive-domain")
            for i, (timestamp, src, dst) in enumerate(rows, 1)])


@pytest.mark.parametrize("tx", [0, 80, 720])
def test_diagnosis_flags_missing_returns_despite_healthy_capture(isolated, monkeypatch, tx):
    now = time.time()
    packet_history(packet_db(), [(now - 5, 12345, 53)] * 7)
    config._write(diagnostics.run_path() / "status.json", {"role": "server", "updated": now, "started": now - 90,
                  "peers": [{"rx": 80980, "tx": tx}], "traffic": {"spoofRejected": 2, "tcpSyn": 6, "tcpSynAck": 0},
                  "network": {"wan": "vpn4h1", "routeTable": "main"}})
    monkeypatch.setattr("vpn4hound.tunnel.nat.default_iface", lambda: "wlan0")
    monkeypatch.setattr(diagnostics, "read_capture", lambda: {"available": True, "running": True, "pipeline": {"persist_mode": "all"}})
    report = diagnostics.diagnose()
    checks = {row["code"]: row for row in report["checks"]}
    assert checks["capture"]["level"] == "ok"
    assert checks["return_traffic"]["level"] == checks["peer_source"]["level"] == checks["tcp_return"]["level"] == "warning"
    assert checks["dns_return"]["level"] == checks["gateway"]["level"] == "error"
    assert report["packetHealth"]["dnsQueries"] == 7 and report["packetHealth"]["dnsReplies"] == 0
    assert "temporary-sensitive-domain" not in json.dumps(report)
    assert "192.0.2.53" not in json.dumps(report)


def test_packet_health_is_recent_bounded_read_only_and_ignores_history(isolated):
    from vpn4hound.web.capture import Packets
    now = time.time()
    path = isolated / "health.db"
    packet_history(path, [(now - 100, 53, 12345), (now - 20, 12345, 53), (now - 10, 53, 12345), (now + 10, 12345, 53)])
    before = path.read_bytes()
    result = Packets(path).health(now - 60, now)
    assert result["sampledPackets"] == 2 and result["dnsQueries"] == result["dnsReplies"] == 1
    assert result["available"] is True and result["limited"] is False
    assert path.read_bytes() == before
    assert Packets(isolated / "missing.db").health(now - 60, now)["available"] is False
    assert not (isolated / "missing.db").exists()
    with sqlite3.connect(path) as db:
        db.executemany("INSERT INTO packets(created_at,src_port,dst_port) VALUES (?,?,?)", [(datetime.fromtimestamp(now - 1, timezone.utc).isoformat(), 12345, 53)] * 5001)
    result = Packets(path).health(now - 60, now)
    assert result["sampledPackets"] == 5000 and result["limited"] is True


def test_coverage_separates_current_session_from_retained_flows(isolated):
    from vpn4hound.mitm.proxy import Log
    from vpn4hound.web.capture import MitmFlows
    now = time.time()
    path = isolated / "flows.db"
    log = Log(str(path))
    log.flow({"time": now - 1000, "mode": "TLS encrypted passthrough"})
    log.flow({"time": now - 900, "mode": "TLS/connection failed", "error": "TimeoutError"})
    flows = MitmFlows(path)
    active = {"role": "server", "updated": now, "started": now - 60}
    coverage = diagnostics.session_coverage(flows, active)
    assert coverage["scope"] == "active server session" and coverage["sampledConnections"] == 0
    assert coverage["historyCounts"]["failed"] == coverage["historyCounts"]["tlsEncrypted"] == 1
    log.flow({"time": now - 1, "mode": "TLS decrypted"})
    assert diagnostics.session_coverage(flows, active)["counts"]["tlsDecrypted"] == 1
    assert len(flows.read()["rows"]) == 3 and flows.read(1)["mode"] == "TLS encrypted passthrough"
    assert "retained history" in diagnostics.session_coverage(flows, {**active, "updated": now - 20})["scope"]


def test_old_listener_has_explicit_unavailable_session_and_gateway(isolated, monkeypatch):
    config._write(diagnostics.run_path() / "status.json", {"role": "server", "updated": time.time(), "peers": []})
    monkeypatch.setattr(diagnostics, "read_capture", lambda: {"running": False})
    report = diagnostics.diagnose()
    assert "server start time unavailable" in report["coverage"]["scope"]
    assert next(check for check in report["checks"] if check["code"] == "gateway")["level"] == "warning"


def test_transport_health_counters_survive_event_allowlist(isolated):
    diagnostics.emit("vpn", "traffic.summary", dnsQueries=12, dnsReplies=0, tcpSyn=3, tcpSynAck=0, icmpErrors=2)
    row = diagnostics.events("vpn")["rows"][-1]
    assert row["dnsQueries"] == 12 and row["dnsReplies"] == 0 and row["icmpErrors"] == 2


def test_packet_store_byte_quota_evicts_oldest_unflagged_first(isolated):
    from vpn4hound.inspect.store import SniffStore
    store = SniffStore(isolated / "quota.db")
    try:
        empty = store.live_bytes()
        with store._lock:
            for i in range(400):
                stamp = f"2026-11-01T00:00:{i % 60:02d}"
                store._conn.execute("INSERT INTO packets (created_at, updated_at, summary) VALUES (?, ?, ?)", (stamp, stamp, "x" * 2000))
            store._conn.execute("INSERT INTO tags (packet_id, key, value, severity, created_at, updated_at) VALUES (1, 'alert', 'keep', 'high', '', '')")
            store._conn.commit()
        before = store.live_bytes()
        quota = empty + (before - empty) // 2
        evicted = store._enforce_byte_quota(quota)
        assert 0 < evicted < 400 and store.live_bytes() <= quota
        remaining = [row[0] for row in store._conn.execute("SELECT id FROM packets ORDER BY id")]
        assert remaining[0] == 1 and remaining[-1] == 400  # flagged evidence and the newest rows survive
        assert store._conn.execute("SELECT COUNT(*) FROM tags WHERE packet_id NOT IN (SELECT id FROM packets)").fetchone()[0] == 0
        assert store.get_retention_config()["retention_max_mb"] == 512
        assert store._enforce_byte_quota(0) == 0  # 0 disables the quota
        store._enforce_byte_quota(1)  # impossible quota: everything unflagged goes, flagged evidence stays
        assert [row[0] for row in store._conn.execute("SELECT id FROM packets")] == [1]
    finally:
        store.close()

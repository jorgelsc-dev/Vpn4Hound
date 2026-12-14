"""Bounded operational events and read-only traffic-path diagnosis.

Events accept only known scalar fields. No packets, URLs, headers, credentials,
configuration dictionaries or exception messages enter this log stream.
"""
from datetime import datetime, timezone
import json
import logging
from logging.handlers import RotatingFileHandler
import os
from pathlib import Path
import re
import subprocess
import threading
import time

from .paths import packet_db
from .tunnel import config

COMPONENTS = ("web", "vpn", "capture", "mitm")
LEVELS = {"INFO": 20, "WARNING": 30, "ERROR": 40}
MAX_BYTES, BACKUPS = 1024 * 1024, 3
_handlers, _lock = {}, threading.RLock()
_FIELDS = {"state", "errorType", "namespace", "interface", "pid", "peer", "rx", "tx", "running", "exitCode",
           "packetsSeen", "packetsStored", "processed", "persisted", "dropped", "errors", "writeErrors",
           "persistMode", "udpReceived", "handshakesAccepted", "handshakesRejected", "unknownSession",
           "decryptRejected", "invalidIpv4", "spoofRejected", "tunWriteDropped", "tunReceived", "unroutableTun",
           "mirrorWritten", "mirrorDropped", "mode", "upBytes", "downBytes", "port", "allDomains", "domainCount",
           "status", "method", "action", "paused", "dnsQueries", "dnsReplies", "tcpSyn", "tcpSynAck", "icmpErrors", "errorStage", "errorNumber", "policyDropped", "version"}


class _PrivateHandler(RotatingFileHandler):
    def _open(self):
        fd = os.open(self.baseFilename, os.O_WRONLY | os.O_APPEND | os.O_CREAT | os.O_NOFOLLOW, 0o600)
        os.fchmod(fd, 0o600)
        return os.fdopen(fd, "a", encoding="utf-8")


def emit(component, event, level="INFO", **fields):
    if component not in COMPONENTS or level not in LEVELS or not re.fullmatch(r"[a-z][a-z0-9_.]{0,63}", event):
        raise ValueError("Invalid diagnostic event.")
    clean = {key: value for key, value in fields.items() if key in _FIELDS and
             (type(value) in (int, bool) or value is None or isinstance(value, str) and
              len(value) <= 100 and re.fullmatch(r"[A-Za-z0-9 _./:;()+,=-]*", value))}
    row = {"time": datetime.now(timezone.utc).isoformat(), "pid": os.getpid(), "component": component,
           "level": level, "event": event, **clean}
    try:
        with _lock:
            directory = config.home() / "logs"
            key = (os.getpid(), str(directory), component)
            handler = _handlers.get(key)
            if handler is None:
                directory.mkdir(parents=True, exist_ok=True, mode=0o700)
                handler = _PrivateHandler(directory / f"{component}.ndjson", maxBytes=MAX_BYTES, backupCount=BACKUPS)
                _handlers[key] = handler
            handler.emit(logging.LogRecord("diagnostics", LEVELS[level], "", 0, json.dumps(row), (), None))
    except OSError:
        # Diagnostics must never interrupt packet forwarding.
        logging.getLogger("vpn4hound.diagnostics").warning("Diagnostic event could not be persisted (%s).", component)


def events(component="all", limit=100, level="INFO"):
    if component not in (*COMPONENTS, "all") or level not in LEVELS or type(limit) is not int or not 1 <= limit <= 500:
        raise ValueError("Use component all/web/vpn/capture/mitm, level INFO/WARNING/ERROR and limit 1–500.")
    rows = []
    for name in COMPONENTS if component == "all" else (component,):
        for suffix in (".1", ""):
            path = config.home() / "logs" / (name + ".ndjson" + suffix)
            try:
                fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW)
                with os.fdopen(fd, "rb") as stream:
                    size = stream.seek(0, 2)
                    stream.seek(max(0, size - 262144))
                    data = stream.read(262144)
                for line in data.splitlines()[1 if size > 262144 else 0:]:
                    try:
                        row = json.loads(line)
                        if isinstance(row, dict) and LEVELS.get(row.get("level"), 0) >= LEVELS[level]:
                            rows.append({key: value for key, value in row.items() if key in _FIELDS | {"time", "component", "level", "event"}})
                    except (ValueError, TypeError):
                        continue
            except FileNotFoundError:
                pass
    return {"rows": sorted(rows, key=lambda row: row.get("time", ""))[-limit:],
            "rotation": {"bytesPerFile": MAX_BYTES, "backups": BACKUPS}, "directory": str(config.home() / "logs")}


def _read(path):
    try:
        with Path(path).open("rb") as stream:
            value = json.loads(stream.read(262144))
        return value if isinstance(value, dict) else {}
    except (OSError, ValueError):
        return {}


def run_path():
    return Path(os.environ.get("VPN4HOUND_RUN", "/run/vpn4hound"))


def capture_summary(snapshot):
    sniffer = snapshot.get("sniffer", {})
    pipeline = sniffer.get("packet_pipeline", {})
    errors = []
    for field in ("startup_errors", "errors"):
        for interface, message in sniffer.get(field, {}).items():
            text = str(message).lower()
            category = "permission_denied" if "permission" in text else "interface_missing" if "no such device" in text or "unknown interface" in text else "socket_failure" if "socket" in text or "bind" in text else "capture_error"
            errors.append({"interface": interface, "category": category})
    return {"running": bool(sniffer.get("running")), "state": sniffer.get("capture_state", "unknown"),
            "interfaces": sniffer.get("ready_interfaces", []), "packetsSeen": sniffer.get("packets_seen", 0),
            "packetsStored": sniffer.get("packets_stored", 0),
            "pipeline": {key: pipeline.get(key) for key in ("persist_mode", "processed", "persisted", "cache_depth", "cache_dropped", "errors", "write_errors")},
            "errors": errors[:16], "lastPacketAt": sniffer.get("last_packet_at"),
            "startupErrorCount": len(sniffer.get("startup_errors", {})), "errorCount": len(sniffer.get("errors", {}))}


def publish_capture(snapshot, *, paused=False):
    summary = {**capture_summary(snapshot), "updated": time.time(), "pid": os.getpid(),
               "database": str(packet_db()), "paused": bool(paused)}
    try:
        config._write(run_path() / "capture-status.json", summary)
    except OSError as exc:
        emit("capture", "heartbeat.failed", "ERROR", errorType=type(exc).__name__)
    return summary


def read_capture():
    status = _read(run_path() / "capture-status.json")
    if status and 0 <= time.time() - status.get("updated", 0) < 15:
        return {**status, "source": "heartbeat", "available": True}
    # Compatibility with a running older capture process. Read-only RPC only;
    # never call start/stop or mutate the user's live capture while diagnosing.
    client = None
    try:
        from .inspect.ipc import IpcClient
        token = (run_path() / "capture.token").read_text().strip()
        if not (run_path() / "capture.sock").exists():
            raise FileNotFoundError
        client = IpcClient(str(run_path() / "capture.sock"), token, connect_timeout=1, call_timeout=1)
        client.connect()
        return {**capture_summary(client.call("snapshot")), "available": True, "source": "IPC", "database": str(packet_db())}
    except Exception as exc:
        return {"available": False, "running": False, "state": "unreachable", "errorType": type(exc).__name__}
    finally:
        if client is not None:
            client.close()


def session_coverage(flows, status=None):
    """Keep retained records separate from the current listener's lifetime."""
    status = _read(run_path() / "status.json") if status is None else status
    now = time.time()
    fresh = status.get("role") == "server" and 0 <= now - status.get("updated", 0) < 15
    started = status.get("started")
    since = started if fresh and isinstance(started, (int, float)) and 0 < started <= now else None
    result = flows.coverage(since=since)
    if since is None and fresh:
        result["scope"] = "retained history (server start time unavailable; restart updated listener)"
    if since is not None:
        result["historyCounts"] = flows.coverage()["counts"]
    return result


def diagnose(inspector=None):
    from .web.capture import Packets, MitmFlows
    from .mitm.proxy import db_quota_mb
    status = _read(run_path() / "status.json")
    age = time.time() - status.get("updated", 0)
    fresh = status.get("role") == "server" and 0 <= age < 15
    capture = read_capture()
    settings = _read(config.home() / "mitm.json")
    reader_path = inspector.packets.path if inspector else Path(_read(config.home() / "web.json").get("packets_db") or packet_db())
    packet_reader = Packets(reader_path)
    packets = packet_reader.read()
    flows_path = Path(os.environ.get("VPN4HOUND_DATA", "/var/lib/vpn4hound")) / "mitm.db"
    coverage = session_coverage(MitmFlows(flows_path), status)
    now = time.time()
    started = status.get("started", 0)
    health = packet_reader.health(max(now - 60, started), now) if fresh else {"available": False}
    peers = status.get("peers", [])
    rx, tx = sum(p.get("rx", 0) for p in peers), sum(p.get("tx", 0) for p in peers)
    checks = []
    def check(code, level, message):
        checks.append({"code": code, "level": level, "message": message})
    check("server", "ok" if fresh else "error", "Server heartbeat is current." if fresh else "No current server heartbeat. Start the server listener or check VPN logs.")
    check("peer_traffic", "ok" if fresh and rx else "warning", f"Authenticated VPN bytes: received {rx}, sent {tx}. Receipt confirms the tunnel, not Internet reachability." if fresh and rx else "No current authenticated peer traffic. Check the CLI handshake and endpoint.")
    if fresh and rx and (not tx or rx >= 8192 and tx < rx * 0.02):
        check("return_traffic", "warning", "No or very little return traffic compared with peer uploads. This can indicate a gateway/NAT, firewall or DNS failure; capture running alone does not prove navigation works.")
    counters = status.get("traffic", {})
    if fresh:
        queries, replies = health.get("dnsQueries", 0), health.get("dnsReplies", 0)
        # Recent capture reveals ongoing outages even if an earlier DNS reply
        # makes the cumulative tunnel counters nonzero.
        missing_dns = health.get("available") and queries >= 5 and not replies
        cumulative_dns = counters.get("dnsQueries", 0) >= 5 and not counters.get("dnsReplies", 0)
        if missing_dns or cumulative_dns:
            check("dns_return", "error", "DNS queries reach the server but no DNS replies were observed. Check gateway/NAT, upstream DNS reachability and firewall rules before troubleshooting HTTPS or CA trust.")
        elif queries and replies:
            check("dns_return", "ok", "DNS queries and replies were observed in the recent capture window; this does not validate every lookup.")
        if counters.get("tcpSyn", 0) >= 5 and not counters.get("tcpSynAck", 0):
            check("tcp_return", "warning", "TCP connection attempts arrive but no SYN-ACK replies were sent. Check routing, the upstream firewall and destination availability.")
        if counters.get("icmpErrors", 0):
            check("upstream_errors", "warning", "ICMP network/port unreachable, TTL or parameter errors were returned to peers. Inspect VPN packets for details.")
        network = status.get("network", {})
        if network.get("wan"):
            try:
                from .tunnel.nat import default_iface
                expected = default_iface()
                mismatch = network["wan"] != expected
                check("gateway", "error" if mismatch else "ok",
                      f"Server NAT uplink: {network['wan']}; current main-table uplink: {expected}." +
                      (" Uplink changed or was selected incorrectly; restart the listener when ready." if mismatch else ""))
            except (OSError, ValueError, subprocess.SubprocessError):
                check("gateway", "warning", "Could not read a usable main-table IPv4 uplink. Check the server's network connection.")
        else:
            check("gateway", "warning", "This listener does not report its NAT uplink. Restart the updated listener to expose gateway selection and DNS/TCP counters.")
    if counters.get("spoofRejected"):
        check("peer_source", "warning", "Packets with a source different from the assigned peer IP were rejected. Applications bound before tunnel activation may need reconnecting; anti-spoofing remains enabled.")
    if counters.get("handshakesRejected") or counters.get("decryptRejected") or counters.get("unknownSession"):
        check("authentication", "warning", "Some UDP handshakes/data were rejected. Check rejection counters, the client's peer profile and server identity; counters are cumulative since server start.")
    if counters.get("mirrorDropped") or counters.get("tunWriteDropped"):
        check("tunnel_drops", "warning", "The tunnel or capture mirror dropped packets. Check tunWriteDropped/mirrorDropped counters and capture health.")
    if status.get("capture", {}).get("exitCode") is not None:
        check("capture_process", "error", "The server's capture child exited. Inspect capture and VPN logs for startup failures.")
    from . import evidence
    count, used = evidence._usage()
    if count >= evidence.KEEP * (1 - evidence.ADMIN_RESERVE) or used >= evidence.QUOTA * (1 - evidence.ADMIN_RESERVE):
        check("evidence_storage", "error", f"Evidence storage holds {count}/{evidence.KEEP} captures, {used >> 20} MiB: non-admin captures are refused and only the admin reserve remains. Review and delete old evidence.")
    check("capture", "ok" if capture.get("running") else "error", "Packet capture is running." if capture.get("running") else "Capture is idle/unreachable: VPN transport can work while the packet view stays empty. Check capture events; the updated server starts capture automatically.")
    pipeline = capture.get("pipeline", {})
    if capture.get("paused"):
        check("resource_guard", "error", "Resource guard paused capture. Check CPU, memory and storage limits in capture logs.")
    if pipeline.get("persist_mode") == "alerts":
        check("persistence", "warning", "Legacy capture stores alerts only; ordinary VPN traffic may never reach the packet database. Updated server capture uses all-packet persistence.")
    if any(pipeline.get(key) for key in ("cache_dropped", "errors", "write_errors")):
        check("pipeline", "warning", "Capture reports queue drops or processing/write errors. Inspect the pipeline counters and capture events.")
    if capture.get("database") and Path(capture["database"]).absolute() != Path(reader_path).absolute():
        check("database_path", "error", "Capture writer and web reader use different SQLite files. Set Packet SQLite path to the writer database shown below.")
    check("packet_store", "ok" if packets.get("rows") else "warning", f"Packet view reads {len(packets.get('rows', []))} retained rows; these may predate the active server." if packets.get("rows") else "Packet view has no readable rows. Check capture state, persistence mode and writer/reader paths.")
    if fresh and rx and health.get("available") and not health.get("sampledPackets"):
        check("recent_capture", "warning", "No packets were stored in the last 60 seconds of this server session. Retained history does not confirm that the current capture is receiving traffic.")
    scope = bool(settings.get("all_domains") or settings.get("domains"))
    quota = db_quota_mb(settings.get("db_quota_mb", 1024)) * 1024 * 1024
    size = flows_path.stat().st_size if flows_path.exists() else 0
    if size >= quota * 0.9:
        check("mitm_storage", "warning", f"MITM database uses {size * 100 // quota}% of its {quota >> 20} MiB quota: the oldest metadata, then the oldest retained bodies, are evicted. Raise db_quota_mb or lower body retention.")
    check("tls_scope", "ok" if scope else "warning", "Saved TLS inspection scope is configured; the client must trust the public CA. Restart transparent MITM after scope changes." if scope else "Saved TLS inspection scope is empty. HTTPS is forwarded encrypted unless an external MITM used --all-domains. Select domains or explicitly enable all compatible TLS domains in Settings.")
    if inspector is not None:
        running = inspector.manager.services()["mitm"]["running"]
        check("mitm_process", "ok" if running else "warning", "Panel-owned MITM is running." if running else "No panel-owned MITM is running. An external MITM may exist; inspect TCP/TLS records and MITM logs.")
    if inspector is not None:
        from .web.proxy import resolvers
        failed = [row for row in inspector.captures.rows() if row.get("errorStage") == "dns" and now - row.get("time", 0) < 600]
        if failed:
            check("proxy_dns", "warning", f"The explicit proxy could not resolve names {len(failed)} time(s) in the last 10 minutes (resolvers: {', '.join(resolvers()) or 'none'}). "
                  "This is the host's DNS, not the VPN: check the network, the nameserver reachability and /etc/resolv.conf.")
    packet_bytes = Path(reader_path).stat().st_size if Path(reader_path).exists() else 0
    storage = {"mitmDb": {"bytes": size, "quotaBytes": quota, "percent": size * 100 // quota},
               "evidence": {"bytes": used, "quotaBytes": evidence.QUOTA, "percent": used * 100 // evidence.QUOTA, "objects": count},
               # file size; the capture's own sweep enforces retention_max_mb (default 512) on live pages
               "packetDb": {"bytes": packet_bytes, "quotaBytes": 512 << 20, "percent": packet_bytes * 100 // (512 << 20)},
               "httpCache": inspector.proxy.cache.stats() if inspector is not None and getattr(inspector, "proxy", None) else None}
    total = size + used + packet_bytes
    try:
        global_quota = max(64, int(os.environ.get("VPN4HOUND_STORAGE_QUOTA_MB", "1024"))) << 20
    except ValueError:
        global_quota = 1024 << 20
    storage["total"] = {"bytes": total, "quotaBytes": global_quota, "percent": total * 100 // global_quota}
    if total >= global_quota * 0.9:
        check("storage_total", "error" if total >= global_quota else "warning",
              f"Traffic data uses {total >> 20} of {global_quota >> 20} MiB (packets {packet_bytes >> 20}, MITM {size >> 20}, evidence {used >> 20}). "
              "Lower the packet retention_max_mb first, then MITM db_quota_mb/body retention; evidence is never rotated automatically.")
    check("traffic_views", "info", "VPN packets = tunnel traffic; MITM = decoded transparent HTTP; TCP/TLS = completed connections; Proxy HTTP = explicit browser proxy or Fetch. Empty Proxy HTTP does not mean an empty VPN.")
    return {"time": datetime.now(timezone.utc).isoformat(), "checks": checks, "server": {"fresh": fresh, "ageSeconds": round(age, 1) if status else None,
            "networkNamespace": status.get("network_namespace"), "started": status.get("started"),
            "network": {key: status.get("network", {}).get(key) for key in ("wan", "hostLink", "transitSubnet", "routeTable")},
            "rx": rx, "tx": tx, "counters": status.get("traffic", {})},
            "capture": capture, "packetDatabase": {"reader": str(reader_path), "writer": capture.get("database"), "available": packets.get("available", False), "recentRows": len(packets.get("rows", [])),
            "latestPacketAt": packets.get("rows", [{}])[0].get("created_at") if packets.get("rows") else None},
            "packetHealth": health, "coverage": coverage, "storage": storage, "events": events(limit=60)}

"""Transparent TCP/TLS proxy with passive HTTP/1, HTTP/2 and WebSocket inspection."""
import json
import os
import select
import selectors
import logging
import socket
import sqlite3
import struct
import threading
import time

import ssl

from .ca import CA
from .sni import parse_sni
from .tls import Contexts, peek_hello

log = logging.getLogger("vpn4hound.mitm")
SO_ORIGINAL_DST = 80
# Never decrypted unless the user removes them: keeps the operator's own tooling (e.g. Claude Code) working behind their MITM.
DEFAULT_BYPASS = ('anthropic.com', 'claude.ai')
ORDER_RUNS = 512  # direction changes kept per passthrough flow; later bytes replay alternately
SCHEMA = """CREATE TABLE IF NOT EXISTS mitm_http (
  id INTEGER PRIMARY KEY AUTOINCREMENT, ts REAL NOT NULL, client TEXT, host TEXT, method TEXT,
  path TEXT, req_headers TEXT, status INTEGER, resp_headers TEXT, up_bytes INTEGER, down_bytes INTEGER)"""
MAX_HDR = 16384


def matches(host: str, domains) -> bool:
    return any(host == d or host.endswith("." + d) for d in domains)


def rules(action: str, subnet: str, port: int, domains_ports=(443,)) -> list[list[str]]:
    flag = {"on": "-I", "off": "-D"}[action]
    targets = [None] if domains_ports is None else domains_ports
    return [["iptables", "-t", "nat", flag, "PREROUTING", "-s", subnet, "-p", "tcp", *(["--dport", str(p)] if p is not None else []),
             "-j", "REDIRECT", "--to-ports", str(port), "-m", "comment", "--comment", "vpn4hound-mitm"]
            for p in targets]


def quic_rules(action: str, subnet: str) -> list[list[str]]:
    """Reject QUIC (UDP 443) and DNS-over-TLS (TCP 853) from peers so apps fall back to TCP+TLS, which the MITM can open."""
    flag = {"on": "-I", "off": "-D"}[action]
    tag = ["-m", "comment", "--comment", "vpn4hound-mitm"]
    return [["iptables", flag, "FORWARD", "-s", subnet, "-p", "udp", "--dport", "443", "-j", "REJECT", "--reject-with", "icmp-port-unreachable", *tag],
            ["iptables", flag, "FORWARD", "-s", subnet, "-p", "tcp", "--dport", "853", "-j", "REJECT", "--reject-with", "tcp-reset", *tag]]


RECORD_LIMITS = (200, 5000)


DB_QUOTA_MB = (16, 102400)  # whole mitm.db; default 1024 MiB, mitm.json "db_quota_mb"


def db_quota_mb(value) -> int:
    return max(DB_QUOTA_MB[0], min(DB_QUOTA_MB[1], value if type(value) is int else 1024))


def record_limit(value) -> int:
    return max(RECORD_LIMITS[0], min(RECORD_LIMITS[1], value if type(value) is int else RECORD_LIMITS[0]))


class Log:
    def __init__(self, path: str, limit: int = 200, quota_mb: int = 1024):
        self.path, self._lock, self.limit = path, threading.Lock(), record_limit(limit)
        self.quota = db_quota_mb(quota_mb) * 1024 * 1024
        with self._lock, sqlite3.connect(path) as c:
            c.execute(SCHEMA)
            if "detail" not in {row[1] for row in c.execute("PRAGMA table_info(mitm_http)")}:
                c.execute("ALTER TABLE mitm_http ADD COLUMN detail TEXT")
            if "mode" not in {row[1] for row in c.execute("PRAGMA table_info(mitm_http)")}:
                c.execute("ALTER TABLE mitm_http ADD COLUMN mode TEXT")
            if "url" not in {row[1] for row in c.execute("PRAGMA table_info(mitm_http)")}:
                c.execute("ALTER TABLE mitm_http ADD COLUMN url TEXT")
            c.execute("CREATE TABLE IF NOT EXISTS mitm_flows (id INTEGER PRIMARY KEY, ts REAL, detail TEXT NOT NULL)")
            if "summary" not in {row[1] for row in c.execute("PRAGMA table_info(mitm_flows)")}:
                c.execute("ALTER TABLE mitm_flows ADD COLUMN summary TEXT")
        os.chmod(path, 0o600)

    def add(self, **r) -> None:
        with self._lock, sqlite3.connect(self.path) as c:
            c.execute("INSERT INTO mitm_http (ts, client, host, method, path, req_headers, status, resp_headers,"
                      " up_bytes, down_bytes) VALUES (?,?,?,?,?,?,?,?,?,?)",
                      (time.time(), r["client"], r["host"], r["method"], r["path"], json.dumps(r["req"]),
                       r["status"], json.dumps(r["resp"]), r["up"], r["down"]))
            self._enforce_quota(c)

    def record(self, row, client):
        with self._lock, sqlite3.connect(self.path) as c:
            from urllib.parse import urlsplit
            parsed = urlsplit(row["url"])
            c.execute("INSERT INTO mitm_http (ts,client,host,method,path,req_headers,status,resp_headers,up_bytes,down_bytes,detail,mode,url) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?)",
                      (row["time"], client, parsed.netloc, row["method"], parsed.path + ("?" + parsed.query if parsed.query else ""),
                       json.dumps(dict(row["requestHeaders"])), row["status"], json.dumps(dict(row["responseHeaders"])),
                       row["upBytes"], row["downBytes"], json.dumps(row), row["mode"], row["url"]))
            # Preserve historical HTTP metadata while bounding new detailed
            # bodies. Older records remain readable through the legacy schema.
            c.execute("UPDATE mitm_http SET detail=NULL WHERE detail IS NOT NULL AND id NOT IN (SELECT id FROM mitm_http ORDER BY id DESC LIMIT ?)", (self.limit,))
            self._enforce_quota(c)

    def flow(self, row):
        with self._lock, sqlite3.connect(self.path) as c:
            summary = {key: value for key, value in row.items() if key not in {"requestBody", "responseBody", "order"}}
            c.execute("INSERT INTO mitm_flows (ts,detail,summary) VALUES (?,?,?)", (row["time"], json.dumps(row), json.dumps(summary)))
            c.execute("DELETE FROM mitm_flows WHERE id NOT IN (SELECT id FROM mitm_flows ORDER BY id DESC LIMIT ?)", (self.limit,))
            self._enforce_quota(c)

    def _enforce_quota(self, c) -> None:
        """Byte quota for the whole DB, inside the insert's transaction (a crash rolls back to a consistent file).
        Oldest metadata-only HTTP rows go first, then the oldest records with retained bodies. Freed pages are
        reused, so the file stays near the quota without VACUUM."""
        page, dropped = c.execute("PRAGMA page_size").fetchone()[0], 0
        for _ in range(256):
            live = (c.execute("PRAGMA page_count").fetchone()[0] - c.execute("PRAGMA freelist_count").fetchone()[0]) * page
            if live <= self.quota:
                break
            removed = c.execute("DELETE FROM mitm_http WHERE id IN (SELECT id FROM mitm_http WHERE detail IS NULL ORDER BY id LIMIT 500)").rowcount
            if not removed:
                # Bodies are large: evict ~5% per step so the newest records survive.
                removed = sum(c.execute(f"DELETE FROM {table} WHERE id IN (SELECT id FROM {table} ORDER BY id"
                                        f" LIMIT MAX(1, (SELECT COUNT(*) FROM {table}) / 20))").rowcount for table in ("mitm_flows", "mitm_http"))
            if not removed:
                break
            dropped += removed
        if dropped:
            from ..diagnostics import emit
            emit("mitm", "storage.quota_evicted", "WARNING", dropped=dropped)


SENSITIVE = {"authorization", "proxy-authorization", "cookie", "set-cookie", "x-api-key"}


def _head(buf: bytes):
    """(línea_inicial, {cabeceras}) del primer bloque HTTP/1.x en buf, o None."""
    end = buf.find(b"\r\n\r\n")
    if end < 0:
        return None
    lines = buf[:end].decode("latin-1").split("\r\n")
    hdrs = {}
    for ln in lines[1:]:
        k, _, v = ln.partition(":")
        k = k.strip().lower()
        hdrs[k] = "<redactado>" if k in SENSITIVE else v.strip()  # no persistimos credenciales
    return lines[0], hdrs


class Proxy:
    def __init__(self, ca: CA, log_db: Log, domains, upstream_ctx: ssl.SSLContext | None = None,
                 timeout: float = 120.0, all_domains: bool = False, retain_bodies=False, body_limit=65536, connector=None, bypass=()):
        self.ca, self.db, self.domains = ca, log_db, set(d.lower() for d in domains)
        self.bypass = {d.lower().strip('.') for d in bypass}
        self.upstream_ctx = upstream_ctx or ssl.create_default_context()  # verifica el cert real
        self.timeout = timeout
        self.all_domains = all_domains
        self.contexts = Contexts(self.upstream_ctx)
        self.retain_bodies, self.body_limit = retain_bodies, body_limit
        self.local = threading.local()
        self.slots = threading.BoundedSemaphore(64)
        self.connector = connector

    def _connect(self, dst):
        self.local.stage = "upstream_connect"
        return self.connector.connect(*dst) if self.connector else socket.create_connection(dst, timeout=10)

    def serve(self, host: str = "0.0.0.0", port: int = 8443) -> None:
        srv = socket.socket()
        srv.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        srv.bind((host, port))
        srv.listen(256)
        while True:
            conn, addr = srv.accept()
            try:
                raw = conn.getsockopt(socket.SOL_IP, SO_ORIGINAL_DST, 16)
                dst = (socket.inet_ntoa(raw[4:8]), struct.unpack("!H", raw[2:4])[0])
            except OSError:
                conn.close()
                continue
            if not self.slots.acquire(blocking=False):
                conn.close()
                continue
            def worker(connection=conn, client=addr[0], destination=dst):
                try:
                    self.handle(connection, client, destination)
                finally:
                    self.slots.release()
            threading.Thread(target=worker, daemon=True).start()

    def handle(self, conn: socket.socket, client: str, dst: tuple[str, int]) -> None:
        conn.settimeout(self.timeout)
        from .observe import entry, finish
        limit = self.body_limit if self.retain_bodies else 0
        row = entry("TCP", f"tcp://{dst[0]}:{dst[1]}", "TCP raw; application encryption possible", limit)
        row["client"] = client
        self.local.row = row
        self.local.stage = "client_hello"
        try:
            hello = peek_hello(conn, timeout=min(self.timeout, 0.5))
            sni, offers = hello if hello else (None, ())
            never = bool(sni and matches(sni, self.bypass))
            if hello and not never and (self.all_domains or (sni and matches(sni, self.domains))):
                self._intercept(conn, client, dst, sni or dst[0], offers)
            else:
                if hello:
                    row["mode"] = "TLS encrypted passthrough (" + ("never-decrypt list" if never else "outside domain scope") + ")"
                    row["sni"] = sni or ""  # who the encrypted connection is for
                self._tunnel(conn, dst)
        except (OSError, ValueError, ssl.SSLError) as exc:
            stage = self.local.stage
            moved = sum(getattr(row.get(side), "total", 0) for side in ("requestBody", "responseBody"))
            reason = self._closed_reason(exc, stage, moved)
            if reason:  # An idle keep-alive that simply expired is not a failure.
                row["closeReason"] = reason
                row["note"] = f"Connection closed ({reason}) after {moved} bytes; not a failure."
                return
            row["error"] = type(exc).__name__
            if isinstance(exc, ssl.SSLError) and stage == "client_hello":
                stage = "tls_handshake"
            row["errorStage"] = stage
            row["errorNumber"] = exc.errno if isinstance(exc, OSError) else None
            row["mode"] = "Connection failed: " + stage
            advice = {"upstream_connect": "Could not reach the upstream endpoint. Check gateway/NAT, DNS, firewall and destination availability.",
                      "upstream_tls": "Upstream TLS verification or negotiation failed. Check the origin certificate and protocol support.",
                      "client_tls": "Client TLS negotiation failed. Check client CA trust, pinning and client-certificate requirements.",
                      "relay": "TCP/TLS relay timed out or failed after connection. Check endpoint availability and the transport error type."}
            row["note"] = advice.get(stage, "TLS/client connection negotiation failed. Check CA trust, certificate requirements and protocol support.") + " No insecure retry was attempted."
            log.info("%s -> %s:%s: %s", client, dst[0], dst[1], type(exc).__name__)
        finally:
            conn.close()
            finish(row, self.db.flow, row.get("note", ""))
            from ..diagnostics import emit
            emit("mitm", "connection.completed", "WARNING" if row.get("error") else "INFO", mode=row["mode"],
                 errorType=row.get("error"), errorStage=row.get("errorStage"), errorNumber=row.get("errorNumber"),
                 upBytes=row.get("upBytes", 0), downBytes=row.get("downBytes", 0), port=dst[1])
            self.local.row = None

    @staticmethod
    def _closed_reason(exc, stage, moved):
        # Only an idle timeout is unambiguously normal teardown. Resets/broken pipes stay recorded as relay
        # errors: a write failure must never be reported as a clean connection.
        return "idle timeout" if stage == "relay" and isinstance(exc, TimeoutError) else ""

    def _tunnel(self, conn, dst) -> None:
        from .observe import Observer
        encrypted = "encrypted" in self.local.row["mode"]
        observer = None if encrypted else Observer(lambda row: self.db.record(row, self.local.row.get("client", "")), f"{dst[0]}:{dst[1]}", limit=self.body_limit if self.retain_bodies else 0)
        with self._connect(dst) as up:
            self.local.stage = "relay"
            try:
                self._relay(conn, up, lambda direction, data: self._observed(observer, direction, data))
            finally:
                if observer:
                    observer.close()

    @staticmethod
    def _pump(src, dst) -> None:
        try:
            while (d := src.recv(65536)):
                dst.sendall(d)
        except OSError:
            pass
        finally:
            try:
                dst.shutdown(socket.SHUT_WR)
            except OSError:
                pass

    def _intercept(self, conn, client, dst, sni, offers=()) -> None:
        # conexión al servidor real con verificación completa del certificado y del nombre
        raw = self._connect(dst)
        self.local.stage = "upstream_tls"
        try:
            up = self.contexts.for_alpn(offers).wrap_socket(raw, server_hostname=sni)
        except Exception:
            raw.close()
            raise
        protocol = up.selected_alpn_protocol()
        from .observe import Observer, entry, finish
        emitted = []
        def record(row):
            emitted.append(1)
            self.db.record(row, client)
        observer = Observer(record, sni, tls=True, protocol=protocol,
                            limit=self.body_limit if self.retain_bodies else 0)
        self.local.stage = "client_tls"
        with up, self.ca.server_context(sni, alpn=(protocol,) if protocol else ()).wrap_socket(conn, server_side=True) as cli:
            row = getattr(self.local, "row", None)
            own_row = row is None
            if own_row:
                row = entry("TLS", f"tls://{sni}:{dst[1]}", "TLS decrypted; inner application encryption possible", self.body_limit if self.retain_bodies else 0)
                self.local.row = row
            row.update(mode="TLS decrypted; inner application encryption possible", alpn=protocol, url=f"tls://{sni}:{dst[1]}")
            self.local.stage = "relay"
            try:
                self._relay(cli, up, lambda direction, data: self._observed(observer, direction, data))
            finally:
                observer.close()
                if observer.error:
                    row["note"] = f"Application decoder stopped ({observer.error}); raw byte relay continued."
                if own_row:
                    if not emitted or observer.error:
                        finish(row, lambda detail: self.db.record(detail, client), row.get("note", "Generic TLS payload; inner application encryption may remain."))
                    self.local.row = None

    def _observed(self, observer, direction, data):
        row = getattr(self.local, "row", None)
        if row:
            row["requestBody" if direction else "responseBody"].feed(data)
            if "passthrough" in row["mode"]:
                # Run-lengths [direction, bytes] in relay order, so a key log can replay request/response turns exactly.
                runs, side = row.setdefault("order", []), int(bool(direction))
                if runs and runs[-1][0] == side:
                    runs[-1][1] += len(data)
                elif len(runs) < ORDER_RUNS:
                    runs.append([side, len(data)])
        if observer:
            observer.feed(direction, data)
            if observer.error and row:
                row["note"] = f"Application decoder stopped ({observer.error}); raw byte relay continued."

    def _relay(self, cli, up, on_data) -> None:
        """Un solo hilo por conexión: un SSLSocket no admite leer y escribir desde hilos distintos."""
        with selectors.DefaultSelector() as sel:
            for s in (cli, up):
                s.setblocking(False)
                sel.register(s, selectors.EVENT_READ)
            while sel.get_map():
                # SSL may have decrypted bytes buffered after the socket stops
                # being readable. Always drain those before select().
                ready = [key for key in sel.get_map().values() if isinstance(key.fileobj, ssl.SSLSocket) and key.fileobj.pending()]
                events = [(key, selectors.EVENT_READ) for key in ready] or sel.select(self.timeout)
                if not events:
                    raise TimeoutError("Relay idle timeout")
                for key, _ in events:
                    src = key.fileobj
                    dst = up if src is cli else cli
                    try:
                        d = src.recv(65536)
                        if not d:
                            if isinstance(src, ssl.SSLSocket):
                                return
                            sel.unregister(src)
                            try:
                                dst.shutdown(socket.SHUT_WR)
                            except OSError:
                                pass  # The other side may already have closed.
                            continue
                        on_data(src is cli, d)
                        self._send_all(dst, d)
                    except (ssl.SSLWantReadError, BlockingIOError):
                        continue
                    except ssl.SSLWantWriteError:
                        select.select([], [src], [], self.timeout)
                        continue

    def _send_all(self, sock, data: bytes) -> None:
        view = memoryview(data)
        deadline = time.monotonic() + self.timeout
        while view:
            if time.monotonic() >= deadline:
                raise TimeoutError("Relay write timed out")
            try:
                sent = sock.send(view)
                if not sent:
                    raise ConnectionError("Relay closed")
                view = view[sent:]
            except ssl.SSLWantReadError:
                select.select([sock], [], [], self.timeout)
            except (ssl.SSLWantWriteError, BlockingIOError):
                select.select([], [sock], [], self.timeout)

    @staticmethod
    def _record(rec, side, head) -> None:
        line, hdrs = head
        parts = line.split(" ", 2)
        if side == "req" and len(parts) >= 2:
            rec["method"], rec["path"], rec["req"] = parts[0], parts[1][:2048], hdrs
        elif side == "resp" and len(parts) >= 2 and parts[1].isdigit():
            rec["status"], rec["resp"] = int(parts[1]), hdrs

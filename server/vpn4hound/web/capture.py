"""Bounded in-memory HTTP captures and read-only packet database access."""
import base64
import json
from collections import deque
from pathlib import Path
import sqlite3
import threading
import time
import zlib

from ..mitm.proxy import SENSITIVE


def headers_preview(headers):
    return [[name, "<redacted>" if name.lower() in SENSITIVE else value] for name, value in headers]


class Body:
    def __init__(self, limit=65536):
        self.limit, self.total = limit, 0
        self.data = bytearray()

    def feed(self, data):
        self.total += len(data)
        self.data.extend(data[:max(0, self.limit - len(self.data))])

    def preview(self, encoding=""):
        data = bytes(self.data)
        decoded = False
        if encoding.lower() in {"gzip", "deflate"} and self.total <= self.limit:
            try:
                decoder = zlib.decompressobj(31 if encoding.lower() == "gzip" else zlib.MAX_WBITS)
                unpacked = decoder.decompress(data, self.limit + 1)
                if len(unpacked) <= self.limit and decoder.eof:
                    data, decoded = unpacked, True
            except zlib.error:
                pass
        return {"text": data.decode("utf-8", errors="replace"), "hex": data.hex(" "),
                "base64": base64.b64encode(data).decode("ascii"), "bytes": self.total,
                "capturedBytes": len(self.data), "truncated": self.total > self.limit,
                "decoded": decoded, "contentEncoding": encoding}


class Captures:
    def __init__(self, limit=200):
        self._rows, self._lock, self._next = deque(maxlen=limit), threading.Lock(), 1

    def add(self, row):
        with self._lock:
            row = {**row, "id": self._next}
            self._next += 1
            self._rows.append(row)
            return row["id"]

    def rows(self, search=""):
        with self._lock:
            return [{key: value for key, value in row.items() if key not in {"requestBody", "responseBody", "requestHeaders", "responseHeaders"}}
                    for row in reversed(self._rows) if search.lower() in row.get("url", "").lower()]

    def detail(self, identifier):
        with self._lock:
            return next((dict(row) for row in self._rows if row["id"] == identifier), None)

    def clear(self):
        with self._lock:
            self._rows.clear()

    def resize(self, limit):
        with self._lock:
            self._rows = deque(self._rows, maxlen=limit)

    def export(self):
        with self._lock:
            return [dict(row) for row in self._rows]


class Packets:
    def __init__(self, path):
        self.path = Path(path)

    def query(self, filters):
        from .packet_query import query_packets
        return query_packets(self.path, filters)

    def health(self, since, until):
        """Bounded read-only transport totals, without packet contents/endpoints."""
        from datetime import datetime, timezone
        start, end = (datetime.fromtimestamp(value, timezone.utc).isoformat() for value in (since, until))
        result = {"available": False, "since": start, "until": end, "sampleLimit": 5000,
                  "sampledPackets": 0, "dnsQueries": 0, "dnsReplies": 0,
                  "note": "DNS counts use port 53; encrypted DNS is not included. Capture totals may lag the tunnel."}
        if not self.path.is_file():
            return result
        try:
            with sqlite3.connect(self.path.resolve().as_uri() + "?mode=ro", uri=True, timeout=1) as db:
                deadline = time.monotonic() + 1
                db.set_progress_handler(lambda: int(time.monotonic() > deadline), 1000)
                rows = db.execute("SELECT src_port,dst_port FROM packets WHERE created_at>=? AND created_at<=? "
                                  "ORDER BY created_at DESC LIMIT 5000", (start, end)).fetchall()
                result.update(available=True, sampledPackets=len(rows),
                              dnsQueries=sum(dst == 53 and src != 53 for src, dst in rows),
                              dnsReplies=sum(src == 53 for src, _dst in rows),
                              limited=len(rows) == 5000)
        except sqlite3.Error:
            pass
        return result

    def read(self, identifier=None):
        if not self.path.is_file():
            return {"available": False, "rows": [], "message": "No VPN packet database yet. Start the VPN in Overview and connect a peer. Check the SQLite path in Settings."}
        try:
            with sqlite3.connect(self.path.resolve().as_uri() + "?mode=ro", uri=True, timeout=2) as db:
                db.row_factory = sqlite3.Row
                if identifier is None:
                    rows = db.execute("SELECT id,created_at,src_ip,dst_ip,src_port,dst_port,proto,length,summary FROM packets ORDER BY id DESC LIMIT 200").fetchall()
                    return {"available": True, "rows": [dict(row) for row in rows]}
                columns = {r[1] for r in db.execute("PRAGMA table_info(packets)")}
                fields = ["id", "created_at", "src_ip", "dst_ip", "src_port", "dst_port", "proto", "length", "summary", "payload_text", "payload_hex"]
                fields += [field for field in ("interface", "direction", "ttl", "tcp_flags", "icmp_type", "domain", "domain_source", "http_host", "http_method", "details_json") if field in columns]
                row = db.execute("SELECT " + ",".join(fields) + " FROM packets WHERE id=?", (identifier,)).fetchone()
                if not row:
                    return None
                record = dict(row)
                # Passive TLS facts (JA3, ALPN, version, handshake) live in details_json; surface only that allowlist.
                try:
                    details = json.loads(record.pop("details_json", None) or "{}")
                except ValueError:
                    details = {}
                record.update({key: details[key] for key in ("tls_ja3", "tls_alpn", "tls_version", "tls_handshake", "dns_answer") if details.get(key)})
                return record
        except sqlite3.Error:
            return {"available": False, "rows": [], "message": "Packet database is unavailable or has an incompatible schema."}


class MitmRequests:
    """Read the transparent proxy's metadata log without creating a database."""
    def __init__(self, path):
        self.path, self.limit = Path(path), 200

    def read(self, identifier=None):
        if not self.path.is_file():
            return {"rows": [], "message": "No transparent MITM log yet. Start MITM in Overview, trust the public CA and visit a selected HTTPS domain."} if identifier is None else None
        try:
            with sqlite3.connect(self.path.resolve().as_uri() + "?mode=ro", uri=True, timeout=2) as db:
                db.row_factory = sqlite3.Row
                if identifier is None:
                    columns = {r[1] for r in db.execute("PRAGMA table_info(mitm_http)")}
                    mode_column = "mode" if "mode" in columns else "NULL AS mode"
                    url_column = "url" if "url" in columns else "NULL AS url"
                    rows = db.execute(f"SELECT id,host,method,path,status,ts,{mode_column},{url_column} FROM mitm_http ORDER BY id DESC LIMIT {int(self.limit)}").fetchall()
                    return {"rows": [{"id": r["id"], "method": r["method"], "url": r["url"] or "https://" + str(r["host"] or "") + str(r["path"] or ""),
                                      "status": r["status"], "mode": r["mode"] or "transparent MITM metadata", "durationMs": None, "timestamp": r["ts"]} for r in rows]}
                row = db.execute("SELECT * FROM mitm_http WHERE id=?", (identifier,)).fetchone()
                if row is None:
                    return None
                if "detail" in row.keys() and row["detail"]:
                    detail = json.loads(row["detail"])
                    for field in ("requestHeaders", "responseHeaders"):
                        detail[field] = headers_preview(detail.get(field, []))
                    return {**detail, "id": row["id"]}
                request, response = Body().preview(), Body().preview()
                request["bytes"], response["bytes"] = row["up_bytes"], row["down_bytes"]
                return {"id": row["id"], "method": row["method"], "url": "https://" + row["host"] + row["path"], "status": row["status"],
                        "mode": "transparent MITM metadata", "durationMs": None,
                        "requestHeaders": headers_preview(json.loads(row["req_headers"]).items()),
                        "responseHeaders": headers_preview(json.loads(row["resp_headers"]).items()),
                        "requestBody": request, "responseBody": response,
                        "note": "This record retains headers and byte totals, not bodies (disabled, legacy or evicted). Enable bounded MITM bodies in Settings or use the browser proxy."}
        except (sqlite3.Error, ValueError, TypeError, AttributeError):
            return {"rows": [], "message": "Transparent MITM database is unavailable or incompatible."} if identifier is None else None


class MitmFlows:
    def __init__(self, path):
        self.path, self.limit = Path(path), 200

    def read(self, identifier=None, *, since=None):
        if not self.path.is_file():
            return {"rows": [], "message": "No TCP/TLS connections yet. Start MITM in Overview and connect a VPN client."} if identifier is None else None
        try:
            with sqlite3.connect(self.path.resolve().as_uri() + "?mode=ro", uri=True, timeout=2) as db:
                if identifier is not None:
                    row = db.execute("SELECT detail FROM mitm_flows WHERE id=?", (identifier,)).fetchone()
                    return {**json.loads(row[0]), "id": identifier} if row else None
                columns = {r[1] for r in db.execute("PRAGMA table_info(mitm_flows)")}
                # Lists/coverage must not deserialize hundreds of retained
                # stream bodies on every poll. Legacy rows are projected in
                # SQLite; new rows have a small precomputed metadata summary.
                compact = "json_remove(detail,'$.requestBody','$.responseBody','$.order')"
                projection = f"COALESCE(summary,{compact})" if "summary" in columns else compact
                sql = "SELECT id," + projection + " FROM mitm_flows" + (" WHERE ts>=?" if since is not None else "") + " ORDER BY id DESC LIMIT " + str(int(self.limit))
                rows = [{**json.loads(detail), "id": key} for key, detail in db.execute(sql, (since,) if since is not None else ())]
                return {"rows": [{key: value for key, value in row.items() if key not in {"requestBody", "responseBody", "order"}} for row in rows]}
        except (sqlite3.Error, ValueError, TypeError):
            return {"rows": [], "message": "TCP/TLS datastore unavailable or not yet created."} if identifier is None else None

    def coverage(self, *, since=None):
        rows = self.read(since=since).get("rows", [])
        counts = {"tlsDecrypted": 0, "tlsEncrypted": 0, "failed": 0, "rawTcp": 0}
        closed, rejected = 0, {}
        for row in rows:
            mode = row.get("mode", "")
            key = "failed" if row.get("error") else "tlsEncrypted" if "passthrough" in mode else "tlsDecrypted" if "decrypted" in mode else "rawTcp"
            counts[key] += 1
            closed += bool(row.get("closeReason"))
            if row.get("errorStage") in ("client_tls", "tls_handshake") and row.get("client"):
                rejected[row["client"]] = rejected.get(row["client"], 0) + 1
        # `closed` = idle/peer-closed connections counted in `counts` by mode, never as failures.
        # `clientTlsRejected` = per client handshakes it refused (CA not trusted, pinning, mTLS).
        return {"sampledConnections": len(rows), "counts": counts, "closed": closed, "clientTlsRejected": rejected, "sampleLimit": self.limit, "since": since,
                "scope": "active server session" if since is not None else "retained history (no active session)",
                "supported": ["HTTP/1", "HTTP/2 with ALPN or prior knowledge", "WebSocket frames", "TLS/TCP on all selected TCP ports", "raw TCP relay", "raw VPN packet capture including UDP/DNS/ICMP"],
                "outsideDecryption": ["QUIC/HTTP3", "DTLS", "certificate pinning", "mTLS without client credentials", "STARTTLS upgrades", "inner end-to-end encryption"],
                "note": f"Counters cover completed TCP connections in the latest {self.limit} records. Packet capture is separate. No universal decryption percentage can be inferred."}

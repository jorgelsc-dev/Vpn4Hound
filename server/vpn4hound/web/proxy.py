"""Explicit HTTP(S) browsing proxy, with optional external SOCKS transport."""
import http.client
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import re
import select
import socket
import ssl
import struct
import time
from urllib.parse import urlsplit, urlunsplit

from ..mitm.proxy import matches, Proxy
from ..mitm.tls import peek_hello
from .capture import Body, headers_preview
from .http_cache import HTTPCache

HOP_HEADERS = {"connection", "proxy-connection", "proxy-authorization", "proxy-authenticate", "keep-alive", "transfer-encoding", "te", "trailer", "upgrade"}


def read_exact(connection, length):
    data = bytearray()
    while len(data) < length:
        part = connection.recv(length - len(data))
        if not part:
            raise ConnectionError("Connection closed.")
        data.extend(part)
    return bytes(data)


def target(url):
    parsed = urlsplit(url)
    host = (parsed.hostname or "").encode("idna").decode("ascii")
    if (parsed.scheme not in {"http", "https"} or not host or ":" in host
            or parsed.username is not None or parsed.password is not None or not re.fullmatch(r"[a-zA-Z0-9.-]+", host)):
        raise ValueError("Use an http:// or https:// URL without credentials (IPv4 only).")
    port = parsed.port or (443 if parsed.scheme == "https" else 80)
    if not 1 <= port <= 65535:
        raise ValueError("Invalid destination port.")
    return parsed, host, port


def resolvers():
    """Nameserver addresses only, so a DNS failure can be diagnosed without logging any URL."""
    try:
        with open("/etc/resolv.conf") as handle:
            return [line.split()[1] for line in handle if line.startswith("nameserver ") and len(line.split()) > 1][:3]
    except OSError:
        return []


def failure_fields(exc):
    """Stage, errno and a safe hint for a failed upstream connection. Never includes names, URLs or messages."""
    stage = getattr(exc, "v4h_stage", None) or ("upstream_tls" if isinstance(exc, ssl.SSLError) else "upstream_connect")
    number = exc.errno if isinstance(exc, OSError) else None
    if stage == "dns":
        note = (f"Name resolution failed on the server host (code {number}). Resolvers: {', '.join(resolvers()) or 'none configured'}. "
                "Check the host's network and DNS. If Vpn4HoundCli is connected on this same PC, name lookups travel through the tunnel, so the listener must be running.")
    elif stage == "upstream_connect":
        note = "Could not connect to the destination on any resolved address. Check the host's route, firewall and destination availability."
    elif isinstance(exc, ssl.SSLCertVerificationError):
        note = ("The destination's certificate is not trusted by this proxy. Check the origin certificate, hostname and configured upstream CA file. "
                "This proxy already trusts its own public MITM CA within its application context. No insecure retry was attempted.")
    else:
        note = "Upstream TLS failed. Check the origin certificate and protocol support. No insecure retry was attempted."
    return {"error": type(exc).__name__, "errorStage": stage, "errorNumber": number, "note": note}


class Connector:
    # Per-address cap; the whole attempt is bounded by MAX_ADDRESSES x this value.
    ADDRESS_TIMEOUT, MAX_ADDRESSES = 8, 4

    def __init__(self, socks=None, timeout=30):
        self.socks, self.timeout = socks, timeout

    def connect(self, host, port):
        if self.socks is None:
            for attempt in range(2):  # A dropped first UDP query is common; retry resolution once.
                try:
                    addresses = socket.getaddrinfo(host, port, socket.AF_INET, socket.SOCK_STREAM)
                    break
                except socket.gaierror as exc:
                    if attempt:
                        exc.v4h_stage = "dns"
                        raise
            last = None
            for address in list(dict.fromkeys(entry[4] for entry in addresses))[:self.MAX_ADDRESSES]:
                try:
                    return socket.create_connection(address, timeout=min(self.timeout, self.ADDRESS_TIMEOUT))
                except OSError as exc:
                    last = exc
            last.v4h_stage = "upstream_connect"
            raise last
        conn = socket.create_connection(self.socks, timeout=self.timeout)
        try:
            conn.sendall(b"\x05\x01\x00")
            if read_exact(conn, 2) != b"\x05\x00":
                raise OSError("External SOCKS proxy rejected authentication.")
            name = host.encode("idna")
            if not 1 <= len(name) <= 255:
                raise ValueError("Destination name is too long.")
            conn.sendall(b"\x05\x01\x00\x03" + bytes([len(name)]) + name + struct.pack("!H", port))
            version, status, reserved, kind = read_exact(conn, 4)
            if version != 5 or status or reserved:
                raise OSError("External SOCKS connection failed.")
            length = {1: 4, 4: 16}.get(kind)
            if kind == 3:
                length = read_exact(conn, 1)[0]
            if length is None:
                raise OSError("Invalid SOCKS reply.")
            read_exact(conn, length + 2)
            return conn
        except Exception:
            conn.close()
            raise


class ProxyServer(ThreadingHTTPServer):
    daemon_threads = True
    block_on_close = False

    def __init__(self, address, ca, captures, connector, domains=(), all_domains=False, upstream_ctx=None):
        self.ca, self.captures, self.connector = ca, captures, connector
        self.cache = HTTPCache()
        self.body_limit = 65536
        self.domains, self.all_domains = {domain.lower().strip(".") for domain in domains}, all_domains
        self.upstream_ctx = upstream_ctx or ssl.create_default_context()
        # When this host also runs the CLI, our upstream connection can pass
        # through this server's transparent MITM. Trust that owned authority
        # in this proxy's context only; the transparent hop still verifies
        # the origin using its normal upstream trust. No system store changes.
        self.upstream_ctx.load_verify_locations(cadata=self.ca.pem.decode("ascii"))
        self.upstream_ctx.set_alpn_protocols(["http/1.1"])
        self.bypass = set()  # never-decrypt names: tunnelled even when every domain is in scope
        super().__init__(address, ProxyHandler)


class ProxyHandler(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    rbufsize = 0  # A CONNECT/Upgrade must not consume subsequent TLS/frame bytes.
    timeout = 30

    def log_message(self, *_args):
        pass  # URLs and credentials never go to terminal logs.

    def do_CONNECT(self):
        if getattr(self, "tls_target", None):
            self.send_error(405)
            return
        self.answered = False  # True once a 200 was sent; before that the client must still get an error status.
        try:
            parsed, host, port = target("https://" + self.path)
            if parsed.path or parsed.query or parsed.fragment:
                raise ValueError("CONNECT requires host:port.")
            intercept = (self.server.all_domains or matches(host.lower(), self.server.domains)) and not matches(host.lower(), self.server.bypass)
            if not intercept:
                self._tunnel(host, port)
                return
            self.send_response(200, "Connection established")
            self.end_headers()
            self.wfile.flush()
            self.answered = True
            hello = peek_hello(self.connection)
            if hello is None:
                raise ValueError("CONNECT interception requires TLS.")
            class MemoryLog:
                def record(_self, row, _client):
                    self.server.captures.add(row)
            bridge = Proxy(self.server.ca, MemoryLog(), (), upstream_ctx=self.server.upstream_ctx,
                           timeout=self.timeout, retain_bodies=True, body_limit=self.server.body_limit,
                           connector=self.server.connector)
            bridge._intercept(self.connection, "browser", (host, port), host, hello[1])
        except (OSError, ValueError) as exc:
            self.server.captures.add({"time": time.time(), "method": "CONNECT", "url": "https://" + self.path,
                                      "status": 502, "mode": "TLS/connect failed", **failure_fields(exc),
                                      "upBytes": 0, "downBytes": 0, "durationMs": 0, "requestHeaders": [], "responseHeaders": [],
                                      "requestBody": Body().preview(), "responseBody": Body().preview()})
            if not self.answered:
                try:
                    self.send_error(400 if isinstance(exc, ValueError) and not isinstance(exc, OSError) else 502, "Upstream connection failed")
                except OSError:
                    pass
        finally:
            self.close_connection = True

    def _tunnel(self, host, port):
        started = time.time()
        up_bytes = down_bytes = 0
        with self.server.connector.connect(host, port) as upstream:
            self.send_response(200, "Connection established")
            self.end_headers()
            self.wfile.flush()
            self.answered = True
            while True:
                readable, _, _ = select.select([self.connection, upstream], [], [], self.timeout)
                if not readable:
                    break
                finished = False
                for source in readable:
                    data = source.recv(65536)
                    if not data:
                        finished = True
                        break
                    (upstream if source is self.connection else self.connection).sendall(data)
                    if source is self.connection:
                        up_bytes += len(data)
                    else:
                        down_bytes += len(data)
                if finished:
                    break
        self.server.captures.add({"time": started, "method": "CONNECT", "url": f"https://{host}:{port}",
                                  "status": 200, "mode": "encrypted tunnel", "upBytes": up_bytes, "downBytes": down_bytes,
                                  "durationMs": round((time.time() - started) * 1000), "requestHeaders": [], "responseHeaders": [],
                                  "requestBody": Body().preview(), "responseBody": Body().preview()})

    def _body(self, capture):
        lengths = self.headers.get_all("Content-Length", [])
        transfer = self.headers.get("Transfer-Encoding", "").lower()
        if len(lengths) > 1 or (lengths and transfer) or transfer not in {"", "chunked"}:
            raise ValueError("Ambiguous request framing.")
        if transfer:
            return self._chunks(capture), True
        length = int(lengths[0]) if lengths else 0
        if length < 0:
            raise ValueError("Invalid Content-Length.")

        def pieces():
            remaining = length
            while remaining:
                chunk = self.rfile.read(min(65536, remaining))
                if not chunk:
                    raise OSError("Request body ended early.")
                capture.feed(chunk)
                remaining -= len(chunk)
                yield chunk
        return pieces() if length else None, False

    def _chunks(self, capture):
        while True:
            line = self.rfile.readline(130)
            if len(line) > 128 or not line.endswith(b"\r\n"):
                raise ValueError("Invalid chunk framing.")
            size = int(line.split(b";", 1)[0], 16)
            if size < 0:
                raise ValueError("Invalid chunk size.")
            if not size:
                trailers = 0
                while True:
                    line = self.rfile.readline(16385)
                    trailers += len(line)
                    if trailers > 16384 or not line:
                        raise ValueError("Invalid trailers.")
                    if line == b"\r\n":
                        return
            remaining = size
            while remaining:
                chunk = self.rfile.read(min(65536, remaining))
                if not chunk:
                    raise OSError("Request body ended early.")
                capture.feed(chunk)
                remaining -= len(chunk)
                yield chunk
            if self.rfile.read(2) != b"\r\n":
                raise ValueError("Invalid chunk terminator.")

    def _send_cached(self, entry, marker):
        self.send_response(entry.status, entry.reason)
        for name, value in entry.headers:
            lowered = name.lower()
            if lowered in HOP_HEADERS or lowered in {"content-length", "age"}:
                continue
            self.send_header(name, value)
        self.send_header("Content-Length", str(len(entry.body)))
        self.send_header("Age", str(max(0, int(time.time() - entry.stored_at))))
        self.send_header("X-Vpn4Hound-Cache", marker)
        self.send_header("Connection", "close")
        self.end_headers()
        self.wfile.write(entry.body)

    def _forward(self):
        if self.headers.get("Upgrade", "").lower() == "websocket":
            return self._upgrade_websocket()
        started, req_body, resp_body = time.time(), Body(self.server.body_limit), Body(self.server.body_limit)
        row = {"time": started, "method": self.command, "url": self.path, "status": None,
               "mode": "HTTPS decrypted" if getattr(self, "tls_target", None) else "HTTP plaintext",
               "requestHeaders": headers_preview(self.headers.items()), "responseHeaders": []}
        upstream = None
        sent_headers = False
        cache_key = None
        stale_entry = None
        cache_body = bytearray()
        cache_overflow = False
        cache_reservation = False
        try:
            tls_target = getattr(self, "tls_target", None)
            url = self.path
            if tls_target and url.startswith("/"):
                url = f"https://{tls_target[0]}:{tls_target[1]}{url}"
            parsed, host, port = target(url)
            if tls_target and (parsed.scheme != "https" or (host, port) != tls_target):
                raise ValueError("Request destination differs from CONNECT.")
            if not tls_target and parsed.scheme != "http":
                raise ValueError("Use CONNECT for HTTPS.")
            row["url"] = urlunsplit((parsed.scheme, parsed.netloc, parsed.path or "/", parsed.query, ""))
            cacheable_request = HTTPCache.request_allowed(self.command, self.headers)
            if cacheable_request:
                cache_key = HTTPCache.make_key(parsed.scheme, host, port, parsed.path or "/", parsed.query)
                cached, fresh = self.server.cache.lookup(cache_key)
                if cached is not None and fresh:
                    self._send_cached(cached, "HIT")
                    row.update(status=cached.status, responseHeaders=headers_preview(cached.headers), mode="HTTP cache hit")
                    resp_body.feed(cached.body)
                    sent_headers = True
                    return
                stale_entry = cached
                cache_reservation = self.server.cache.reserve(cache_key, self.timeout)
                if not cache_reservation:
                    cached, fresh = self.server.cache.lookup(cache_key)
                    if cached is not None and fresh:
                        self._send_cached(cached, "COALESCED")
                        row.update(status=cached.status, responseHeaders=headers_preview(cached.headers), mode="HTTP cache coalesced")
                        resp_body.feed(cached.body)
                        sent_headers = True
                        return
                    stale_entry = cached
                    cache_reservation = self.server.cache.reserve(cache_key, 0)
            body, chunked = self._body(req_body)
            connection_fields = {part.strip().lower() for part in self.headers.get("Connection", "").split(",")}
            headers = {name: value for name, value in self.headers.items()
                       if name.lower() not in HOP_HEADERS | connection_fields | {"host", "expect"}}
            if stale_entry is not None:
                if stale_entry.etag:
                    headers["If-None-Match"] = stale_entry.etag
                if stale_entry.last_modified:
                    headers["If-Modified-Since"] = stale_entry.last_modified
            headers["Host"] = f"{host}:{port}" if port != (443 if tls_target else 80) else host
            headers["Connection"] = "close"
            upstream = http.client.HTTPConnection(host, port, timeout=self.timeout)
            upstream.sock = self.server.connector.connect(host, port)
            if tls_target:
                upstream.sock = self.server.upstream_ctx.wrap_socket(upstream.sock, server_hostname=host)
            upstream.request(self.command, (parsed.path or "/") + ("?" + parsed.query if parsed.query else ""), body=body, headers=headers, encode_chunked=chunked)
            response = upstream.getresponse()
            if response.status == 304 and stale_entry is not None:
                response.read()
                refreshed = self.server.cache.revalidated(stale_entry, response.getheaders())
                self._send_cached(refreshed, "REVALIDATED")
                row.update(status=refreshed.status, responseHeaders=headers_preview(refreshed.headers), mode="HTTP cache revalidated")
                resp_body.feed(refreshed.body)
                sent_headers = True
                return
            row["status"] = response.status
            response_headers = response.getheaders()
            row["responseHeaders"] = headers_preview(response_headers)
            self.send_response(response.status, response.reason)
            response_connection_fields = {part.strip().lower() for part in response.getheader("Connection", "").split(",")}
            for name, value in response_headers:
                if name.lower() not in HOP_HEADERS | response_connection_fields:
                    self.send_header(name, value)
            self.send_header("Connection", "close")
            self.end_headers()
            sent_headers = True
            while data := response.read(65536):
                resp_body.feed(data)
                if cacheable_request and not cache_overflow:
                    cache_body.extend(data)
                    if len(cache_body) > self.server.cache.object_limit:
                        cache_overflow = True
                self.wfile.write(data)
            if cacheable_request and not cache_overflow:
                self.server.cache.store(cache_key, response.status, response.reason, response_headers, bytes(cache_body))
        except (OSError, ValueError, http.client.HTTPException) as exc:
            row.update(failure_fields(exc) if isinstance(exc, OSError) else {"error": type(exc).__name__})
            if not sent_headers and stale_entry is not None and time.time() <= stale_entry.stale_until:
                self._send_cached(stale_entry, "STALE-IF-ERROR")
                row.update(status=stale_entry.status, responseHeaders=headers_preview(stale_entry.headers),
                           mode="HTTP cache stale-if-error", upstreamError=type(exc).__name__)
                resp_body.feed(stale_entry.body)
                sent_headers = True
            elif not sent_headers:
                row["status"] = 400 if isinstance(exc, ValueError) and not isinstance(exc, OSError) else 502
                self.send_error(row["status"], "Proxy request failed; check target, CA trust and upstream transport.")
        finally:
            if cache_reservation and cache_key:
                self.server.cache.release(cache_key)
            self.close_connection = True
            if upstream is not None:
                upstream.close()
            req_encoding = self.headers.get("Content-Encoding", "")
            resp_encoding = next((value for name, value in row["responseHeaders"] if name.lower() == "content-encoding"), "")
            row.update(requestBody=req_body.preview(req_encoding), responseBody=resp_body.preview(resp_encoding),
                       upBytes=req_body.total, downBytes=resp_body.total, durationMs=round((time.time() - started) * 1000))
            self.server.captures.add(row)

    def _upgrade_websocket(self):
        from ..mitm.observe import Observer
        observer = None
        try:
            parsed, host, port = target(self.path)
            if parsed.scheme != "http" or self.command != "GET":
                raise ValueError("Use CONNECT for secure WebSocket.")
            if self.headers.get("Transfer-Encoding") or self.headers.get("Content-Length", "0") != "0":
                raise ValueError("A WebSocket upgrade cannot carry a request body.")
            path = (parsed.path or "/") + ("?" + parsed.query if parsed.query else "")
            fields = [(key, value) for key, value in self.headers.items() if key.lower() not in {"proxy-authorization", "proxy-connection", "host", "connection"}]
            fields.extend([("Host", f"{host}:{port}"), ("Connection", "Upgrade")])
            request = (f"GET {path} HTTP/1.1\r\n" + "".join(f"{key}: {value}\r\n" for key, value in fields) + "\r\n").encode("latin-1")
            observer = Observer(self.server.captures.add, f"{host}:{port}", limit=self.server.body_limit)
            with self.server.connector.connect(host, port) as upstream:
                upstream.sendall(request)
                observer.feed(True, request)
                bridge = Proxy(self.server.ca, None, (), timeout=self.timeout)
                bridge._relay(self.connection, upstream, observer.feed)
        except (OSError, ValueError) as exc:
            self.server.captures.add({"time": time.time(), "method": "WS", "url": self.path, "status": 502,
                                      "mode": "WebSocket failed", "error": type(exc).__name__, "durationMs": 0,
                                      "requestHeaders": [], "responseHeaders": [], "requestBody": Body().preview(), "responseBody": Body().preview()})
        finally:
            if observer:
                observer.close()
                if observer.error:
                    self.server.captures.add({"time": time.time(), "method": "WS", "url": self.path, "status": None,
                                              "mode": "WebSocket raw relay", "error": observer.error, "durationMs": 0,
                                              "note": "Frame decoder reached its limits; the byte relay continued.",
                                              "requestHeaders": [], "responseHeaders": [], "requestBody": Body().preview(), "responseBody": Body().preview()})
            self.close_connection = True

    do_GET = do_POST = do_PUT = do_PATCH = do_DELETE = do_HEAD = do_OPTIONS = _forward

"""Synthetic wire streams and temporary loopback TLS; never system routes/CA."""
import http.client
import json
import socket
import sqlite3
import ssl
import threading
import time
import zlib

import pytest
from hpack import Encoder
from hyperframe.frame import HeadersFrame, DataFrame, ContinuationFrame, RstStreamFrame

from vpn4hound.mitm.ca import CA
from vpn4hound.mitm.observe import Observer, PREFACE, WebSocket
from vpn4hound.mitm.proxy import Log, Proxy, rules
from vpn4hound.mitm.tls import client_hello, peek_hello
from test_web_service import lab, certificates, web_request, captured, proxy_request


def headers(encoder, stream, values, end=False):
    frame = HeadersFrame(stream)
    frame.data = encoder.encode(values)
    frame.flags.add("END_HEADERS")
    if end:
        frame.flags.add("END_STREAM")
    return frame.serialize()


def data(stream, value, end=False):
    frame = DataFrame(stream)
    frame.data = value
    if end:
        frame.flags.add("END_STREAM")
    return frame.serialize()


def frame(payload, *, client=True, opcode=1, final=True, packed=False):
    mask = b"fake"
    first = (128 if final else 0) | (64 if packed else 0) | opcode
    if len(payload) >= 126:
        raise ValueError("Small test frames only")
    return bytes([first, len(payload) | (128 if client else 0)]) + (mask if client else b"") + (bytes(item ^ mask[i % 4] for i, item in enumerate(payload)) if client else payload)


def test_http1_keepalive_pipelining_chunked_trailers_and_body_limits():
    rows = []
    observer = Observer(rows.append, "example.test", limit=5)
    observer.feed(True, b"POST /one HTTP/1.1\r\nHost: example.test\r\nTransfer-Encoding: chunked\r\nCookie: temporary-secret\r\n\r\n6\r\nabcdef\r\n0\r\nX-End: yes\r\n\r\nGET /two HTTP/1.1\r\nHost: example.test\r\n\r\n")
    observer.feed(False, b"HTTP/1.1 200 OK\r\nContent-Length: 6\r\n\r\n123456HTTP/1.1 204 No Content\r\n\r\n")
    observer.close()
    assert observer.error is None
    assert [r["url"] for r in rows] == ["http://example.test/one", "http://example.test/two"]
    assert rows[0]["requestBody"]["text"] == "abcde" and rows[0]["requestBody"]["truncated"]
    assert rows[0]["responseBody"]["bytes"] == 6
    assert "temporary-secret" not in json.dumps(rows)
    assert ["x-end", "yes"] in rows[0]["requestHeaders"]


def test_http2_multiplexing_hpack_continuations_and_reset():
    rows, client, server = [], Encoder(), Encoder()
    observer = Observer(rows.append, "example.test", tls=True, protocol="h2", limit=4)
    block = client.encode([(":method", "POST"), (":scheme", "https"), (":authority", "example.test"), (":path", "/grpc"), ("authorization", "temporary-secret")])
    start, rest = HeadersFrame(1), ContinuationFrame(1)
    start.data, rest.data = block[:5], block[5:]
    rest.flags.add("END_HEADERS")
    request = PREFACE + start.serialize() + rest.serialize() + data(1, b"abcdef", True)
    for part in (request[:13], request[13:29], request[29:]):
        observer.feed(True, part)
    observer.feed(True, headers(client, 3, [(":method", "GET"), (":scheme", "https"), (":authority", "example.test"), (":path", "/second")], True))
    observer.feed(False, headers(server, 3, [(":status", "204")], True))
    observer.feed(False, headers(server, 1, [(":status", "200"), ("content-type", "application/grpc")]) + data(1, b"123456", True))
    observer.feed(True, headers(client, 5, [(":method", "GET"), (":scheme", "https"), (":authority", "example.test"), (":path", "/reset")], True))
    reset = RstStreamFrame(5)
    reset.error_code = 8
    observer.feed(False, reset.serialize())
    observer.close()
    assert observer.error is None
    assert [r["status"] for r in rows] == [204, 200, None]
    assert rows[1]["requestBody"]["text"] == "abcd" and rows[1]["responseBody"]["bytes"] == 6
    assert "temporary-secret" not in json.dumps(rows)
    assert "reset" in rows[-1]["note"]


@pytest.mark.parametrize("compressed", [False, True])
def test_websocket_upgrade_fragmented_messages_and_compression(compressed):
    rows = []
    observer = Observer(rows.append, "example.test", limit=64)
    observer.feed(True, b"GET /socket HTTP/1.1\r\nHost: example.test\r\nConnection: Upgrade\r\nUpgrade: websocket\r\n\r\n")
    extension = b"Sec-WebSocket-Extensions: permessage-deflate; client_no_context_takeover; server_max_window_bits=15\r\n" if compressed else b""
    observer.feed(False, b"HTTP/1.1 101 Switching Protocols\r\nConnection: Upgrade\r\nUpgrade: websocket\r\n" + extension + b"\r\n")
    payload = b"temporary message"
    if compressed:
        compressor = zlib.compressobj(wbits=-15)
        payload = (compressor.compress(payload) + compressor.flush(zlib.Z_SYNC_FLUSH))[:-4]
    wire = frame(payload[:4], final=False, packed=compressed) + frame(payload[4:], opcode=0)
    for byte in wire:
        observer.feed(True, bytes([byte]))
    observer.feed(False, frame(b"reply", client=False))
    observer.close()
    assert observer.error is None
    assert rows[0]["status"] == 101
    assert rows[1]["requestBody"]["text"] == "temporary message"
    assert rows[2]["responseBody"]["text"] == "reply"


def test_bad_frames_disable_only_observation_and_limit_decompression():
    rows = []
    observer = Observer(rows.append, "example.test", protocol="h2")
    observer.feed(True, b"invalid http2 preface bytes" * 2)
    assert observer.error and observer.disabled
    observer.feed(True, b"more bytes")
    websocket = WebSocket(rows.append, "ws://example.test", 16, compressed=True)
    compressor = zlib.compressobj(wbits=-15)
    payload = (compressor.compress(b"x" * 1000000) + compressor.flush(zlib.Z_SYNC_FLUSH))[:-4]
    # Build a valid extended-size frame around a small compressed bomb.
    mask = b"fake"
    wire = b"\xc1\xfe" + len(payload).to_bytes(2, "big") + mask + bytes(value ^ mask[i % 4] for i, value in enumerate(payload))
    with pytest.raises(ValueError, match="decompression"):
        websocket.feed(True, wire)


def test_fragmented_clienthello_without_consuming_and_alpn():
    context = ssl.create_default_context()
    context.set_alpn_protocols(["h2", "http/1.1"])
    outgoing = ssl.MemoryBIO()
    obj = context.wrap_bio(ssl.MemoryBIO(), outgoing, server_hostname="example.test")
    with pytest.raises(ssl.SSLWantReadError):
        obj.do_handshake()
    original = outgoing.read()
    payload = original[5:]
    split = 49
    wire = original[:3] + split.to_bytes(2, "big") + payload[:split] + original[:3] + (len(payload) - split).to_bytes(2, "big") + payload[split:]
    assert client_hello(wire) == ("example.test", ("h2", "http/1.1"))
    left, right = socket.socketpair()
    def writer():
        left.sendall(wire[:30])
        time.sleep(0.02)
        left.sendall(wire[30:])
    worker = threading.Thread(target=writer)
    worker.start()
    try:
        assert peek_hello(right) == ("example.test", ("h2", "http/1.1"))
        assert right.recv(len(wire)) == wire
    finally:
        left.close()
        right.close()
        worker.join()


@pytest.mark.parametrize("name", ["localhost", "127.0.0.1"])
def test_tls_http2_bridge_on_nonstandard_port_with_verified_upstream(tmp_path, name):
    origin_ca, proxy_ca = CA(tmp_path / "origin-ca"), CA(tmp_path / "proxy-ca")
    listener = socket.socket()
    listener.bind(("127.0.0.1", 0))
    listener.listen(1)
    failures = []
    request_encoder, response_encoder = Encoder(), Encoder()
    request = PREFACE + headers(request_encoder, 1, [(":method", "GET"), (":scheme", "https"), (":authority", "localhost"), (":path", "/h2")], True)
    def origin():
        try:
            raw, _ = listener.accept()
            with origin_ca.server_context(name, ("h2", "http/1.1")).wrap_socket(raw, server_side=True) as connection:
                assert connection.selected_alpn_protocol() == "h2"
                received = b""
                while len(received) < len(request):
                    received += connection.recv(65536)
                assert received == request
                connection.sendall(headers(response_encoder, 1, [(":status", "200")]) + data(1, b"h2 fixture", True))
        except Exception as exc:
            failures.append(exc)
        finally:
            listener.close()
    origin_thread = threading.Thread(target=origin)
    origin_thread.start()
    proxy = Proxy(proxy_ca, Log(str(tmp_path / "mitm.db")), (), all_domains=True, retain_bodies=True,
                  upstream_ctx=ssl.create_default_context(cadata=origin_ca.pem.decode()), timeout=3)
    left, right = socket.socketpair()
    proxy_thread = threading.Thread(target=proxy.handle, args=(right, "10.77.0.2", listener.getsockname()))
    proxy_thread.start()
    context = ssl.create_default_context(cadata=proxy_ca.pem.decode())
    context.set_alpn_protocols(["h2", "http/1.1"])
    # Python omits SNI for IP literals while still checking the IP SAN.
    with context.wrap_socket(left, server_hostname=name) as connection:
        assert connection.selected_alpn_protocol() == "h2"
        connection.sendall(request)
        response = b""
        while b"h2 fixture" not in response:
            response += connection.recv(65536)
    proxy_thread.join(5)
    origin_thread.join(5)
    assert not proxy_thread.is_alive() and not origin_thread.is_alive() and not failures
    with sqlite3.connect(tmp_path / "mitm.db") as db:
        detail = json.loads(db.execute("SELECT detail FROM mitm_http").fetchone()[0])
        flow = json.loads(db.execute("SELECT detail FROM mitm_flows").fetchone()[0])
    assert detail["responseBody"]["text"] == "h2 fixture"
    assert flow["alpn"] == "h2" and "decrypted" in flow["mode"]
    assert "--dport" not in rules("on", "10.77.0.0/24", 8443, None)[0]


def test_explicit_connect_accepts_http2_and_stores_stream_bodies(lab, certificates):
    encoder = Encoder()
    request = PREFACE + headers(encoder, 1, [(":method", "GET"), (":scheme", "https"), (":authority", "127.0.0.1"), (":path", "/explicit-h2")], True)
    with lab() as (_ui, proxy, _unused):
        listener = socket.socket()
        listener.bind(("127.0.0.1", 0))
        listener.listen(1)
        destination = listener.getsockname()
        errors = []
        def origin():
            try:
                raw, _ = listener.accept()
                with certificates[1].server_context("127.0.0.1", ("h2",)).wrap_socket(raw, server_side=True) as upstream:
                    assert upstream.selected_alpn_protocol() == "h2"
                    value = b""
                    while len(value) < len(request):
                        value += upstream.recv(65536)
                    assert value == request
                    upstream.sendall(headers(Encoder(), 1, [(":status", "200")]) + data(1, b"explicit h2 response", True))
            except Exception as exc:
                errors.append(exc)
            finally:
                listener.close()
        worker = threading.Thread(target=origin)
        worker.start()
        raw = socket.create_connection(proxy.server_address, timeout=3)
        raw.sendall(f"CONNECT {destination[0]}:{destination[1]} HTTP/1.1\r\nHost: {destination[0]}\r\n\r\n".encode())
        response = b""
        while not response.endswith(b"\r\n\r\n"):
            response += raw.recv(1)
        assert response.startswith(b"HTTP/1.1 200")
        context = ssl.create_default_context(cadata=certificates[0].pem.decode())
        context.set_alpn_protocols(["h2"])
        with context.wrap_socket(raw, server_hostname="127.0.0.1") as downstream:
            assert downstream.selected_alpn_protocol() == "h2"
            downstream.sendall(request)
            response = b""
            while b"explicit h2 response" not in response:
                response += downstream.recv(65536)
        worker.join(5)
        assert not errors and not worker.is_alive()
        assert captured(proxy)["responseBody"]["text"] == "explicit h2 response"


def test_explicit_websocket_upgrade_relays_frames_and_captures_messages(lab):
    with lab() as (_ui, proxy, _unused):
        listener = socket.socket()
        listener.bind(("127.0.0.1", 0))
        listener.listen(1)
        destination = listener.getsockname()
        def origin():
            connection, _ = listener.accept()
            with connection:
                connection.settimeout(3)
                request = b""
                while not request.endswith(b"\r\n\r\n"):
                    request += connection.recv(1)
                assert b"Upgrade: websocket" in request
                connection.sendall(b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n\r\n" + frame(b"from server", client=False))
                assert connection.recv(4096) == frame(b"from client")
            listener.close()
        worker = threading.Thread(target=origin)
        worker.start()
        with socket.create_connection(proxy.server_address, timeout=3) as browser:
            browser.sendall(f"GET http://{destination[0]}:{destination[1]}/socket HTTP/1.1\r\nHost: fixture\r\nConnection: Upgrade\r\nUpgrade: websocket\r\n\r\n".encode())
            response = b""
            while b"from server" not in response:
                response += browser.recv(4096)
            assert b"101 Switching Protocols" in response
            browser.sendall(frame(b"from client"))
        worker.join(5)
        assert not worker.is_alive()
        deadline = time.monotonic() + 3
        while len(proxy.captures.rows()) < 3 and time.monotonic() < deadline:
            time.sleep(0.01)
        messages = [proxy.captures.detail(row["id"]) for row in proxy.captures.rows()]
        assert any(row["responseBody"]["text"] == "from server" for row in messages)
        assert any(row["requestBody"]["text"] == "from client" for row in messages)


def test_server_first_raw_tcp_is_relayed_and_coverage_counts_are_honest(lab):
    with lab() as (ui, _proxy, _unused):
        listener = socket.socket()
        listener.bind(("127.0.0.1", 0))
        listener.listen(1)
        destination = listener.getsockname()
        ui.mitm_flows.path.parent.mkdir()
        proxy = Proxy(_proxy.ca, Log(str(ui.mitm_flows.path)), (), timeout=2)
        def origin():
            connection, _ = listener.accept()
            with connection:
                connection.sendall(b"SSH-2.0-temporary-fixture\r\n")
            listener.close()
        upstream = threading.Thread(target=origin)
        upstream.start()
        left, right = socket.socketpair()
        worker = threading.Thread(target=proxy.handle, args=(right, "10.77.0.2", destination))
        worker.start()
        with left:
            left.settimeout(3)
            assert left.recv(4096) == b"SSH-2.0-temporary-fixture\r\n"
        worker.join(5)
        upstream.join(5)
        assert not worker.is_alive()
        coverage = json.loads(web_request(ui, "/api/coverage")[2])
        assert coverage["counts"]["rawTcp"] == 1 and coverage["counts"]["tlsDecrypted"] == 0
        rows = json.loads(web_request(ui, "/api/flows")[2])["rows"]
        assert "requestBody" not in rows[0]
        detail = json.loads(web_request(ui, f"/api/flows/{rows[0]['id']}")[2])
        assert detail["downBytes"] > 0 and detail["responseBody"]["capturedBytes"] == 0
        assert "QUIC/HTTP3" in coverage["outsideDecryption"]


def test_failed_tls_is_counted_without_insecure_fallback(lab, monkeypatch):
    with lab() as (ui, explicit, _unused):
        ui.mitm_flows.path.parent.mkdir()
        proxy = Proxy(explicit.ca, Log(str(ui.mitm_flows.path)), (), all_domains=True)
        monkeypatch.setattr("vpn4hound.mitm.proxy.peek_hello", lambda *_args, **_kwargs: ("example.test", ("h2",)))
        def reject(*_args):
            raise ssl.SSLCertVerificationError("temporary invalid upstream certificate")
        monkeypatch.setattr(proxy, "_intercept", reject)
        monkeypatch.setattr(proxy, "_tunnel", lambda *_args: pytest.fail("insecure fallback attempted"))
        class Connection:
            def settimeout(self, _timeout):
                pass
            def close(self):
                pass
        proxy.handle(Connection(), "10.77.0.2", ("192.0.2.44", 8443))
        coverage = json.loads(web_request(ui, "/api/coverage")[2])
        assert coverage["counts"]["failed"] == 1 and coverage["counts"]["tlsDecrypted"] == 0
        detail = json.loads(web_request(ui, "/api/flows/1")[2])
        assert detail["error"] == "SSLCertVerificationError"
        assert "No insecure retry" in detail["note"]


@pytest.mark.parametrize("trusted_origin", [True, False])
@pytest.mark.parametrize("reload_settings", [False, True])
def test_explicit_proxy_over_same_server_mitm_keeps_origin_verification(lab, trusted_origin, reload_settings):
    # Model the host's explicit proxy crossing the same-PC CLI, then the
    # server's transparent MITM. Only temporary sockets/authorities are used.
    from test_web_service import proxy_request
    with lab(tls=True) as (ui, outer, origin):
        path = ui.mitm_flows.path
        path.parent.mkdir(exist_ok=True)
        bridge = Proxy(outer.ca, Log(str(path)), (), all_domains=True,
                       upstream_ctx=outer.upstream_ctx if trusted_origin else ssl.create_default_context())
        workers = []
        class ThroughTransparent:
            def connect(self, *_args):
                left, right = socket.socketpair()
                worker = threading.Thread(target=bridge.handle, args=(right, "temporary-proxy", origin.server_address), daemon=True)
                workers.append(worker)
                worker.start()
                return left
        outer.connector = ThroughTransparent()
        if reload_settings:
            ui.manager.mitm_settings({"all_domains": True})
        if trusted_origin:
            status, body = proxy_request(outer, origin, tls=True)
            assert status == 200 and body == b"hello from origin"
        else:
            with pytest.raises(OSError):
                proxy_request(outer, origin, tls=True)
        for worker in workers:
            worker.join(3)
            assert not worker.is_alive()


@pytest.mark.parametrize("failure", [TimeoutError(), ConnectionRefusedError(111, "temporary private error"), socket.gaierror(-2, "temporary private error")])
def test_upstream_connection_failures_are_distinct_from_ca_trust(lab, monkeypatch, failure):
    from vpn4hound.diagnostics import events
    with lab() as (ui, explicit, _unused):
        ui.mitm_flows.path.parent.mkdir()
        class Unreachable:
            def connect(self, *_args):
                raise failure
        proxy = Proxy(explicit.ca, Log(str(ui.mitm_flows.path)), (), connector=Unreachable())
        monkeypatch.setattr("vpn4hound.mitm.proxy.peek_hello", lambda *_args, **_kwargs: None)
        left, right = socket.socketpair()
        with left:
            proxy.handle(right, "10.77.0.2", ("192.0.2.44", 443))
        detail = ui.mitm_flows.read(1)
        assert detail["errorStage"] == "upstream_connect"
        assert "gateway/NAT" in detail["note"] and "CA trust" not in detail["note"]
        logged = events("mitm")["rows"][-1]
        assert logged["level"] == "WARNING" and logged["errorStage"] == "upstream_connect"
        assert "temporary private error" not in json.dumps(logged)


def test_relay_write_failure_is_recorded_instead_of_success(lab, monkeypatch):
    with lab() as (ui, explicit, _unused):
        ui.mitm_flows.path.parent.mkdir()
        up, origin = socket.socketpair()
        class Connected:
            def connect(self, *_args):
                return up
        proxy = Proxy(explicit.ca, Log(str(ui.mitm_flows.path)), (), connector=Connected(), timeout=0.1)
        monkeypatch.setattr("vpn4hound.mitm.proxy.peek_hello", lambda *_args, **_kwargs: None)
        def reset(*_args):
            raise ConnectionResetError(104, "temporary reset")
        monkeypatch.setattr(proxy, "_send_all", reset)
        left, right = socket.socketpair()
        with left, origin:
            left.sendall(b"temporary non-HTTP data")
            proxy.handle(right, "10.77.0.2", ("192.0.2.44", 9999))
        detail = ui.mitm_flows.read(1)
        assert detail["error"] == "ConnectionResetError" and detail["errorStage"] == "relay"
        assert detail["errorNumber"] == 104 and detail["upBytes"] > 0
        assert ui.mitm_flows.coverage()["counts"]["failed"] == 1


@pytest.mark.parametrize("legacy", [False, True])
def test_flow_lists_and_coverage_do_not_load_retained_bodies(tmp_path, monkeypatch, legacy):
    from vpn4hound.web import capture
    path = tmp_path / "compact.db"
    payload = {"text": "fixture-body-" * 12000, "bytes": 144000}
    row = {"time": time.time(), "mode": "TLS decrypted", "requestBody": payload, "responseBody": payload}
    if legacy:
        with sqlite3.connect(path) as db:
            db.execute("CREATE TABLE mitm_flows(id INTEGER PRIMARY KEY,ts REAL,detail TEXT)")
            db.execute("INSERT INTO mitm_flows VALUES(1,?,?)", (row["time"], json.dumps(row)))
    else:
        Log(str(path)).flow(row)
    reader = capture.MitmFlows(path)
    parse = json.loads
    with monkeypatch.context() as scoped:
        def only_metadata(raw):
            assert len(raw) < 2048, "Listing/coverage deserialized retained stream bodies"
            return parse(raw)
        scoped.setattr(capture.json, "loads", only_metadata)
        assert reader.read()["rows"][0]["mode"] == "TLS decrypted"
        assert reader.coverage()["counts"]["tlsDecrypted"] == 1
    assert reader.read(1)["requestBody"] == payload


def test_bounded_sqlite_details_preserve_old_http_metadata(tmp_path):
    from vpn4hound.mitm.observe import entry, finish
    from vpn4hound.web.capture import MitmRequests, MitmFlows
    path = tmp_path / "mitm.db"
    database = Log(str(path))
    for number in range(201):
        row = entry("GET", f"http://example.test/{number}", "HTTP plaintext", 4)
        row["responseBody"].feed(b"temporary payload")
        finish(row, lambda detail: database.record(detail, "10.77.0.2"))
        database.flow(row)
    with sqlite3.connect(path) as db:
        assert db.execute("SELECT COUNT(*) FROM mitm_http").fetchone()[0] == 201
        assert db.execute("SELECT COUNT(detail) FROM mitm_http").fetchone()[0] == 200
        assert db.execute("SELECT COUNT(*) FROM mitm_flows").fetchone()[0] == 200
    before = path.read_bytes()
    http, flows = MitmRequests(path), MitmFlows(path)
    assert http.read()["rows"][0]["url"] == "http://example.test/200"
    assert http.read(1)["responseBody"]["capturedBytes"] == 0
    assert http.read(201)["responseBody"]["capturedBytes"] == 4
    assert flows.read(1) is None
    assert flows.read(201)["responseBody"]["text"] == "temp"
    assert path.read_bytes() == before


def test_idle_relay_timeout_is_a_closed_connection_not_a_failure(lab, monkeypatch):
    with lab() as (ui, explicit, _unused):
        ui.mitm_flows.path.parent.mkdir()
        up, origin = socket.socketpair()
        class Connected:
            def connect(self, *_args):
                return up
        proxy = Proxy(explicit.ca, Log(str(ui.mitm_flows.path)), (), connector=Connected(), timeout=0.1)
        monkeypatch.setattr("vpn4hound.mitm.proxy.peek_hello", lambda *_args, **_kwargs: None)
        left, right = socket.socketpair()
        with left, origin:
            left.sendall(b"temporary non-HTTP data")
            proxy.handle(right, "10.77.0.2", ("192.0.2.44", 9999))  # nothing answers: the relay goes idle
        detail = ui.mitm_flows.read(1)
        assert "error" not in detail and detail["closeReason"] == "idle timeout" and detail["upBytes"] > 0
        coverage = ui.mitm_flows.coverage()
        assert coverage["counts"]["failed"] == 0 and coverage["closed"] == 1


def test_explicit_proxy_failure_records_stage_errno_and_resolvers_without_names(lab, monkeypatch):
    attempts, real = [], socket.getaddrinfo
    def failing(host, port, *args):
        if host != "secret.example":
            return real(host, port, *args)  # The test client itself still resolves the proxy address.
        attempts.append(host)
        raise socket.gaierror(-3, "private resolver message for secret.example")
    with lab(all_domains=False) as (ui, explicit, _origin):
        monkeypatch.setattr(socket, "getaddrinfo", failing)
        monkeypatch.setattr("vpn4hound.web.proxy.resolvers", lambda: ["192.0.2.1"])
        connection = http.client.HTTPConnection(*explicit.server_address, timeout=5)
        connection.set_tunnel("secret.example", 443)
        with pytest.raises(OSError, match="502"):  # The client now receives a real 502, not a silent close.
            connection.request("GET", "/")
        row = captured(explicit)
        assert row["status"] == 502 and row["errorStage"] == "dns" and row["errorNumber"] == -3 and len(attempts) == 2
        assert "192.0.2.1" in row["note"] and "private resolver message" not in json.dumps(row)


def test_connector_tries_every_resolved_address(monkeypatch):
    from vpn4hound.web.proxy import Connector
    tried = []
    monkeypatch.setattr(socket, "getaddrinfo", lambda *_a: [(2, 1, 6, "", ("203.0.113.1", 443)), (2, 1, 6, "", ("203.0.113.2", 443))])
    def create(address, timeout):
        tried.append(address)
        if address[0] == "203.0.113.1":
            raise TimeoutError()
        return "connected"
    monkeypatch.setattr(socket, "create_connection", create)
    assert Connector().connect("example.test", 443) == "connected" and [a[0] for a in tried] == ["203.0.113.1", "203.0.113.2"]
    monkeypatch.setattr(socket, "create_connection", lambda *_a, **_k: (_ for _ in ()).throw(ConnectionRefusedError(111, "x")))
    with pytest.raises(ConnectionRefusedError) as error:
        Connector().connect("example.test", 443)
    assert error.value.v4h_stage == "upstream_connect"


def test_passthrough_flows_record_relay_order_but_lists_stay_small(lab, monkeypatch):
    with lab() as (ui, explicit, _unused):
        ui.mitm_flows.path.parent.mkdir()
        up, origin = socket.socketpair()
        class Connected:
            def connect(self, *_args):
                return up
        proxy = Proxy(explicit.ca, Log(str(ui.mitm_flows.path)), (), connector=Connected(), timeout=0.3, retain_bodies=True)
        monkeypatch.setattr("vpn4hound.mitm.proxy.peek_hello", lambda *_args, **_kwargs: ("example.test", ()))
        left, right = socket.socketpair()
        def peers():
            left.sendall(b"hello!")
            origin.recv(100)
            time.sleep(0.05)
            origin.sendall(b"answer")
            left.recv(100)
            time.sleep(0.05)
            left.sendall(b"ok")
            origin.recv(100)
        worker = threading.Thread(target=peers)
        worker.start()
        proxy.handle(right, "10.77.0.2", ("192.0.2.44", 443))
        worker.join(3)
        left.close(), origin.close()
        assert ui.mitm_flows.read(1)["order"] == [[1, 6], [0, 6], [1, 2]] and ui.mitm_flows.read(1)["sni"] == "example.test"
        assert all("order" not in row for row in ui.mitm_flows.read()["rows"])


def test_never_decrypt_list_wins_over_all_domains_in_both_proxies(lab, certificates, monkeypatch):
    with lab(tls=True) as (ui, explicit, origin):
        # Explicit proxy: a bypassed name is tunnelled untouched, so the client validates the REAL origin certificate.
        explicit.bypass = {"127.0.0.1"}
        context = ssl.create_default_context(cadata=certificates[1].pem.decode())
        status, body = proxy_request(explicit, origin, tls=True, context=context)
        assert status == 200 and [row["mode"] for row in explicit.captures.rows()] == ["encrypted tunnel"]
        explicit.captures.clear()
        explicit.bypass = set()
        assert proxy_request(explicit, origin, tls=True)[0] == 200 and "decrypted" in captured(explicit)["mode"]  # decrypted once the name leaves the list
        # Transparent MITM: same rule on the SNI, recorded as passthrough with the name kept.
        ui.mitm_flows.path.parent.mkdir()
        up, far = socket.socketpair()
        class Connected:
            def connect(self, *_args):
                return up
        proxy = Proxy(explicit.ca, Log(str(ui.mitm_flows.path)), (), all_domains=True, bypass=("anthropic.com",), connector=Connected(), timeout=0.1)
        monkeypatch.setattr("vpn4hound.mitm.proxy.peek_hello", lambda *_a, **_k: ("api.anthropic.com", ()))
        left, right = socket.socketpair()
        with left, far:
            proxy.handle(right, "10.77.0.3", ("160.79.104.10", 443))
        detail = ui.mitm_flows.read(1)
        assert detail["mode"] == "TLS encrypted passthrough (never-decrypt list)" and detail["sni"] == "api.anthropic.com"

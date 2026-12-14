from contextlib import contextmanager
import gzip
import http.client
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
import socket
import sqlite3
import ssl
import threading
import time

import pytest
from cryptography import x509

from vpn4hound import cli, interactive
from vpn4hound.mitm.ca import CA
from vpn4hound.web.capture import Body, Captures, Packets
from vpn4hound.web.proxy import Connector, target
from vpn4hound.web.service import create_servers, loopback, socks_address


@pytest.fixture(scope="module")
def certificates(tmp_path_factory):
    root = tmp_path_factory.mktemp("web-test-ca")
    return CA(root / "inspector"), CA(root / "upstream")


class Origin(BaseHTTPRequestHandler):
    def log_message(self, *_args):
        pass

    def do_GET(self):
        payload = b"<script>window.fakeAttack=true</script>hello" if self.path == "/html" else b"hello from origin"
        if self.path == "/large":
            payload = b"x" * 80000
        compressed = self.path == "/gzip"
        if compressed:
            payload = gzip.compress(payload)
        self.send_response(200)
        self.send_header("Content-Type", "text/plain")
        self.send_header("Content-Length", str(len(payload)))
        self.send_header("Set-Cookie", "fake-test-cookie=hidden")
        if compressed:
            self.send_header("Content-Encoding", "gzip")
        self.end_headers()
        self.wfile.write(payload)

    def do_POST(self):
        body = b""
        if self.headers.get("Transfer-Encoding") == "chunked":
            while True:
                size = int(self.rfile.readline(), 16)
                if not size:
                    self.rfile.readline()
                    break
                body += self.rfile.read(size)
                self.rfile.read(2)
        else:
            body = self.rfile.read(int(self.headers.get("Content-Length", "0")))
        self.send_response(201)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)


@contextmanager
def serving(server):
    worker = threading.Thread(target=server.serve_forever, kwargs={"poll_interval": 0.02}, daemon=True)
    worker.start()
    try:
        yield server
    finally:
        server.shutdown()
        server.server_close()
        worker.join(timeout=3)


@pytest.fixture
def lab(tmp_path, monkeypatch, certificates):
    monkeypatch.setenv("VPN4HOUND_HOME", str(tmp_path))
    monkeypatch.setenv("VPN4HOUND_RUN", str(tmp_path / "run"))
    monkeypatch.setenv("VPN4HOUND_DATA", str(tmp_path / "data"))

    @contextmanager
    def start(*, tls=False, all_domains=True, trusted=True, packets=None):
        inspector_ca, origin_ca = certificates
        origin = ThreadingHTTPServer(("127.0.0.1", 0), Origin)
        if tls:
            origin.socket = origin_ca.server_context("127.0.0.1").wrap_socket(origin.socket, server_side=True)
        upstream = ssl.create_default_context(cadata=origin_ca.pem.decode()) if trusted else None
        inspector, proxy = create_servers(port=0, proxy_port=0, all_domains=all_domains,
                                          ca=inspector_ca, upstream_ctx=upstream, packets_db=packets or tmp_path / "missing.db")
        with serving(origin), serving(proxy), serving(inspector):
            yield inspector, proxy, origin
    return start


def proxy_request(proxy, origin, *, tls=False, path="/", method="GET", body=None, headers=None, context=None):
    if tls:
        context = context or ssl.create_default_context(cadata=proxy.ca.pem.decode())
        connection = http.client.HTTPSConnection(*proxy.server_address, context=context, timeout=3)
        connection.set_tunnel("127.0.0.1", origin.server_port)
        request_path = path
    else:
        connection = http.client.HTTPConnection(*proxy.server_address, timeout=3)
        request_path = f"http://127.0.0.1:{origin.server_port}{path}"
    try:
        connection.request(method, request_path, body=body, headers=headers or {})
        response = connection.getresponse()
        return response.status, response.read()
    finally:
        connection.close()


def captured(proxy):
    deadline = time.monotonic() + 3
    while time.monotonic() < deadline:
        rows = proxy.captures.rows()
        if rows:
            return proxy.captures.detail(rows[0]["id"])
        time.sleep(0.01)
    pytest.fail("no completed capture")


def web_request(server, path, *, method="GET", body=None, headers=None):
    connection = http.client.HTTPConnection(*server.server_address, timeout=5)
    try:
        auth = {"Authorization": f"Bearer {server.token}"} if hasattr(server, "token") else {}
        connection.request(method, path, body=body, headers={**auth, **(headers or {})})
        response = connection.getresponse()
        return response.status, dict(response.getheaders()), response.read()
    finally:
        connection.close()


def test_http_browsing_captures_plaintext_and_redacts_credentials(lab):
    with lab() as (_ui, proxy, origin):
        status, body = proxy_request(proxy, origin, method="POST", body=b"temporary request body",
                                     headers={"Authorization": "fake-test-token", "Cookie": "fake-test-cookie"})
        assert status == 201 and body == b"temporary request body"
        row = captured(proxy)
        assert row["mode"] == "HTTP plaintext"
        assert row["requestBody"]["text"] == row["responseBody"]["text"] == "temporary request body"
        headers = dict((name.lower(), value) for name, value in row["requestHeaders"])
        assert headers["authorization"] == headers["cookie"] == "<redacted>"
        assert "fake-test-token" not in json.dumps(row)


def test_https_browsing_decrypts_with_temporary_ca_and_validates_upstream(lab):
    with lab(tls=True) as (_ui, proxy, origin):
        status, body = proxy_request(proxy, origin, tls=True)
        assert status == 200 and body == b"hello from origin"
        row = captured(proxy)
        assert row["mode"] == "HTTPS decrypted"
        assert row["responseBody"]["text"] == "hello from origin"
        assert dict((k.lower(), v) for k, v in row["responseHeaders"])["set-cookie"] == "<redacted>"


def test_invalid_upstream_certificate_is_not_bypassed(lab):
    with lab(tls=True, trusted=False) as (_ui, proxy, origin):
        with pytest.raises(ssl.SSLError):
            proxy_request(proxy, origin, tls=True)
        row = captured(proxy)
        assert row["error"] == "SSLCertVerificationError"
        assert not row["responseBody"]["text"]


def test_unselected_https_domain_is_labelled_encrypted(lab, certificates):
    with lab(tls=True, all_domains=False) as (_ui, proxy, origin):
        context = ssl.create_default_context(cadata=certificates[1].pem.decode())
        status, body = proxy_request(proxy, origin, tls=True, context=context)
        assert status == 200 and body == b"hello from origin"
        row = captured(proxy)
        assert row["mode"] == "encrypted tunnel"
        assert row["responseBody"]["text"] == ""


def test_large_responses_are_forwarded_but_capture_is_bounded(lab):
    with lab() as (_ui, proxy, origin):
        assert len(proxy_request(proxy, origin, path="/large")[1]) == 80000
        preview = captured(proxy)["responseBody"]
        assert preview["bytes"] == 80000
        assert preview["capturedBytes"] == 65536 and preview["truncated"]


def test_chunked_upload_is_forwarded_and_captured(lab):
    with lab() as (_ui, proxy, origin):
        body = iter([b"first", b"second"])
        assert proxy_request(proxy, origin, method="POST", body=body)[1] == b"firstsecond"
        assert captured(proxy)["requestBody"]["text"] == "firstsecond"


def test_compressed_response_has_bounded_readable_preview(lab):
    with lab() as (_ui, proxy, origin):
        assert gzip.decompress(proxy_request(proxy, origin, path="/gzip")[1]) == b"hello from origin"
        preview = captured(proxy)["responseBody"]
        assert preview["decoded"] and preview["text"] == "hello from origin"


def test_decompression_does_not_expand_unbounded_data():
    body = Body(limit=128)
    body.feed(gzip.compress(b"x" * 1000000))
    preview = body.preview("gzip")
    assert not preview["decoded"]
    assert len(preview["text"]) < 512


def test_memory_retention_and_clear_keep_ids_unique():
    captures = Captures(limit=2)
    for number in range(3):
        captures.add({"url": f"http://example.com/{number}", "requestBody": {"text": "fake-body"}})
    assert [row["id"] for row in captures.rows()] == [3, 2]
    assert "requestBody" not in captures.rows()[0]
    assert captures.detail(1) is None
    captures.clear()
    assert captures.rows() == []
    assert captures.add({"url": "http://example.com/"}) == 4


def test_inspector_assets_security_and_public_ca(lab, certificates):
    with lab() as (ui, _proxy, _origin):
        for path in ("/", "/viewer/viewer.js", "/viewer/viewer.css"):
            status, headers, _body = web_request(ui, path)
            assert status == 200
            assert "script-src 'self'" in headers["Content-Security-Policy"]
            assert headers["X-Content-Type-Options"] == "nosniff"
        assert web_request(ui, "/../mitm/ca.key")[0] == 404
        assert web_request(ui, "/api/status", headers={"Host": "untrusted.example"})[0] == 403
        assert web_request(ui, "/api/status", headers={"Origin": "http://untrusted.example"})[0] == 403
        status, _headers, pem = web_request(ui, "/ca.pem")
        assert status == 200 and b"PRIVATE KEY" not in pem
        assert x509.load_pem_x509_certificate(pem).serial_number == certificates[0].cert.serial_number
        data = json.loads(web_request(ui, "/api/status")[2])
        assert data["transport"] == "host network (routing unverified)" and data["vpnVerified"] is False


def test_fetch_api_records_real_response_as_text_not_executable_html(lab):
    with lab() as (ui, proxy, origin):
        status, _headers, body = web_request(ui, "/api/fetch", method="POST",
                                            body=json.dumps({"url": f"http://127.0.0.1:{origin.server_port}/html"}),
                                            headers={"Content-Type": "application/json"})
        assert status == 200 and json.loads(body)["status"] == 200
        row = captured(proxy)
        assert "<script>" in row["responseBody"]["text"]
        assert web_request(ui, "/api/clear", method="POST", body="{}", headers={"Content-Type": "text/plain"})[0] == 415
        assert web_request(ui, "/api/clear", method="POST", body=json.dumps({"confirm": "clear"}), headers={"Content-Type": "application/json"})[0] == 200
        assert proxy.captures.rows() == []


def test_fetch_api_supports_https_via_own_proxy(lab):
    with lab(tls=True) as (ui, proxy, origin):
        status, _headers, body = web_request(ui, "/api/fetch", method="POST",
                                            body=json.dumps({"url": f"https://127.0.0.1:{origin.server_port}/"}),
                                            headers={"Content-Type": "application/json"})
        assert status == 200 and json.loads(body)["status"] == 200
        assert captured(proxy)["mode"] == "HTTPS decrypted"


def test_packet_history_is_read_only_and_retains_encryption_distinction(tmp_path, lab):
    database = tmp_path / "packets.db"
    with sqlite3.connect(database) as db:
        db.execute("CREATE TABLE packets (id INTEGER,created_at TEXT,src_ip TEXT,dst_ip TEXT,src_port INTEGER,dst_port INTEGER,proto TEXT,length INTEGER,summary TEXT,payload_text TEXT,payload_hex TEXT)")
        db.execute("INSERT INTO packets VALUES (1,'test','10.77.0.2','192.0.2.1',123,443,'tls',42,'Encrypted TLS','fake encrypted bytes','00 ab')")
    before = database.read_bytes()
    with lab(packets=database) as (ui, _proxy, _origin):
        assert json.loads(web_request(ui, "/api/packets")[2])["rows"][0]["proto"] == "tls"
        assert json.loads(web_request(ui, "/api/packets/1")[2])["payload_hex"] == "00 ab"
    assert database.read_bytes() == before
    assert not Packets(tmp_path / "missing").read()["available"]


@pytest.mark.parametrize("value", ["0.0.0.0", "192.168.1.50", "::1"])
def test_unauthenticated_service_rejects_non_ipv4_loopback(value):
    with pytest.raises(ValueError):
        loopback(value)


@pytest.mark.parametrize("url", ["file:///etc/passwd", "https://user:password@example.com", "http://[::1]/", "http://example.com:99999/"])
def test_invalid_proxy_urls_rejected(url):
    with pytest.raises(ValueError):
        target(url)


def test_socks_connector_uses_remote_dns_and_records_no_vpn_claim(monkeypatch):
    class FakeSocks:
        def __init__(self):
            self.incoming = bytearray(b"\x05\x00\x05\x00\x00\x01" + bytes(6))
            self.sent = []

        def sendall(self, data):
            self.sent.append(data)

        def recv(self, size):
            data = self.incoming[:size]
            del self.incoming[:size]
            return bytes(data)

        def close(self):
            pass

    fake = FakeSocks()
    calls = []
    monkeypatch.setattr(socket, "create_connection", lambda address, **_kwargs: calls.append(address) or fake)
    monkeypatch.setattr(socket, "getaddrinfo", lambda *_args: pytest.fail("SOCKS mode leaked destination DNS"))
    assert Connector(socks=("127.0.0.1", 49152)).connect("example.com", 443) is fake
    assert calls == [("127.0.0.1", 49152)]
    assert b"example.com" in fake.sent[1] and fake.sent[1][3] == 3
    assert socks_address("127.0.0.1:49152") == ("127.0.0.1", 49152)


def test_socks_failure_never_falls_back_to_direct_egress(monkeypatch):
    calls = []

    def offline(address, **_kwargs):
        calls.append(address)
        raise OSError("test proxy offline")

    monkeypatch.setattr(socket, "create_connection", offline)
    monkeypatch.setattr(socket, "getaddrinfo", lambda *_args: pytest.fail("attempted direct DNS after SOCKS failure"))
    with pytest.raises(OSError, match="offline"):
        Connector(socks=("127.0.0.1", 49152)).connect("example.com", 443)
    assert calls == [("127.0.0.1", 49152)]


def test_cli_web_dispatch_does_not_start_tunnels_or_system_services(monkeypatch):
    calls = []
    monkeypatch.setattr(cli.os, "geteuid", lambda: 0)
    monkeypatch.setattr("vpn4hound.web.service.run", lambda **kwargs: calls.append(kwargs))
    cli.main(["web", "--socks", "127.0.0.1:49152", "--all-domains", "--port", "8766"])
    assert calls == [{"host": "127.0.0.1", "port": 8766, "proxy_port": None, "socks": ("127.0.0.1", 49152), "all_domains": True, "packets_db": None}]


def test_interactive_web_requires_explicit_start(monkeypatch):
    answers = iter(["", "y", "n"])
    monkeypatch.setattr("builtins.input", lambda _prompt: next(answers))
    monkeypatch.setattr(interactive, "_perform", lambda *_args: pytest.fail("started without confirmation"))
    interactive._web()


def test_app_icon_is_public_but_the_panel_still_needs_the_token(lab):
    with lab() as (ui, _proxy, _origin):
        connection = http.client.HTTPConnection(*ui.server_address, timeout=5)
        try:
            connection.request("GET", "/icon.svg")
            response = connection.getresponse()
            body = response.read()
            assert response.status == 200 and response.getheader("Content-Type") == "image/svg+xml"
            assert body.startswith(b"<svg") and b"<script" not in body
            connection.request("GET", "/")
            response = connection.getresponse()
            response.read()
            assert response.status in (401, 403)
        finally:
            connection.close()
        status, _headers, page = web_request(ui, "/")
        assert status == 200 and b'href="/icon.svg"' in page


def test_upgraded_panel_keeps_the_token_and_browser_sessions(tmp_path, monkeypatch, certificates):
    monkeypatch.setenv("VPN4HOUND_HOME", str(tmp_path))
    monkeypatch.setenv("VPN4HOUND_RUN", str(tmp_path / "run"))
    monkeypatch.setenv("VPN4HOUND_DATA", str(tmp_path / "data"))
    now = time.time()
    handoff = {"token": "previous-token", "port": 0, "sessions": {"sid1": {"role": "admin", "created": now, "seen": now},
                                                                  "bad": {"role": "root"}}}
    inspector, proxy = create_servers(port=8765, proxy_port=0, ca=certificates[0], packets_db=tmp_path / "missing.db", handoff=handoff)
    with serving(proxy), serving(inspector):
        assert inspector.token == "previous-token" and inspector.server_port != 8765  # handoff port wins
        assert set(inspector.access.sessions) == {"sid1"}  # unknown roles are dropped
        connection = http.client.HTTPConnection(*inspector.server_address, timeout=5)  # cookie only, no bearer token
        try:
            connection.request("GET", "/api/manage/state", headers={"Cookie": f"vpn4hound_{inspector.server_port}=sid1"})
            response = connection.getresponse()
            response.read()
            assert response.status == 200
        finally:
            connection.close()

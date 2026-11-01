import socket
import ssl
import sqlite3
import threading

from vpn4hound.mitm.ca import CA
from vpn4hound.mitm.proxy import Log, Proxy, matches, quic_rules, record_limit, rules
from vpn4hound.mitm.sni import parse_sni


def clienthello(sni):
    """ClientHello real generado por ssl, capturado con un BIO en memoria."""
    ctx = ssl.create_default_context()
    inc, out = ssl.MemoryBIO(), ssl.MemoryBIO()
    o = ctx.wrap_bio(inc, out, server_hostname=sni)
    try:
        o.do_handshake()
    except ssl.SSLWantReadError:
        pass
    return out.read()


def test_sni_parse():
    assert parse_sni(clienthello("Example.COM")) == "example.com"
    assert parse_sni(b"GET / HTTP/1.1\r\n\r\n") is None
    assert parse_sni(clienthello("a.b.c")[:20]) is None  # truncado no revienta


def test_matches_and_rules():
    assert matches("a.example.com", {"example.com"}) and not matches("badexample.com", {"example.com"})
    assert rules("on", "10.77.0.0/24", 8443)[0][4:6] == ["PREROUTING", "-s"]


def test_ca_files_private(tmp_path):
    ca = CA(tmp_path / "ca")
    ca.server_context("localhost")
    assert (tmp_path / "ca" / "ca.key").stat().st_mode & 0o777 == 0o600
    assert (tmp_path / "ca" / "hosts").stat().st_mode & 0o777 == 0o700
    assert list((tmp_path / "ca" / "hosts").iterdir()) == []  # leaf keys are not left on disk


def test_intercept_end_to_end(tmp_path):
    up_ca = CA(tmp_path / "upstream")                    # "internet" falso
    srv_ctx = up_ca.server_context("localhost")
    lsock = socket.socket()
    lsock.bind(("127.0.0.1", 0))
    lsock.listen(1)

    def upstream():
        c, _ = lsock.accept()
        with srv_ctx.wrap_socket(c, server_side=True) as s:
            s.recv(4096)
            s.sendall(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nhi")
    threading.Thread(target=upstream, daemon=True).start()

    trust_up = ssl.create_default_context(cadata=up_ca.pem.decode())
    proxy = Proxy(CA(tmp_path / "mitm"), Log(str(tmp_path / "t.db")), {"localhost"}, upstream_ctx=trust_up, timeout=5)
    a, b = socket.socketpair()
    a.settimeout(15)
    port = lsock.getsockname()[1]
    t = threading.Thread(target=lambda: proxy._intercept(b, "10.77.0.2", ("127.0.0.1", port), "localhost"))
    t.start()
    cctx = ssl.create_default_context(cadata=proxy.ca.pem.decode())
    with cctx.wrap_socket(a, server_hostname="localhost") as c:
        c.sendall(b"GET /x?y=1 HTTP/1.1\r\nHost: localhost\r\nUser-Agent: t\r\n\r\n")
        assert c.recv(4096).endswith(b"hi")
    t.join(10)
    row = sqlite3.connect(tmp_path / "t.db").execute("SELECT host, method, path, status FROM mitm_http").fetchone()
    assert row == ("localhost", "GET", "/x?y=1", 200)


def test_all_domains_is_explicit_and_default_still_passes_through(tmp_path, monkeypatch):
    ca = CA(tmp_path / "ca")
    db = Log(str(tmp_path / "requests.db"))
    hello = clienthello("example.com")
    monkeypatch.setattr("vpn4hound.mitm.proxy.peek_hello", lambda *_args, **_kwargs: ("example.com", ()))
    calls = []

    class Connection:
        def settimeout(self, _timeout):
            pass

        def recv(self, *_args):
            return hello

        def close(self):
            pass

    for all_domains in (False, True):
        proxy = Proxy(ca, db, [], all_domains=all_domains)
        monkeypatch.setattr(proxy, "_intercept", lambda *_args: calls.append("decrypted"))
        monkeypatch.setattr(proxy, "_tunnel", lambda *_args: calls.append("encrypted"))
        proxy.handle(Connection(), "10.77.0.2", ("192.0.2.44", 443))
    assert calls == ["encrypted", "decrypted"]


def test_quic_rules_are_symmetric_scoped_to_the_peer_subnet_and_tagged():
    on, off = quic_rules("on", "10.77.0.0/24"), quic_rules("off", "10.77.0.0/24")
    assert [rule[:3] for rule in on] == [["iptables", "-I", "FORWARD"]] * 2
    assert [rule[1] for rule in off] == ["-D", "-D"] and [rule[:1] + rule[2:] for rule in on] == [rule[:1] + rule[2:] for rule in off]
    assert any(["udp", "--dport", "443"] == rule[7:10] or "443" in rule for rule in on) and any("853" in rule for rule in on)
    assert all("10.77.0.0/24" in rule and "vpn4hound-mitm" in rule and "REJECT" in rule for rule in on)


def test_log_retention_is_configurable_and_clamped(tmp_path):
    assert (record_limit(1), record_limit(10**6), record_limit("x"), record_limit(1200)) == (200, 5000, 200, 1200)
    log = Log(str(tmp_path / "mitm.db"), limit=250)
    for number in range(260):
        log.flow({"time": number, "mode": "TCP raw", "requestBody": {}, "responseBody": {}})
    with sqlite3.connect(tmp_path / "mitm.db") as db:
        assert db.execute("SELECT COUNT(*) FROM mitm_flows").fetchone()[0] == 250


def test_client_hello_fingerprint_reports_ja3_and_alpn_without_raising():
    from vpn4hound.inspect.tlsfp import client_hello_fingerprint
    context = ssl.create_default_context()
    context.set_alpn_protocols(["h2", "http/1.1"])
    incoming, outgoing = ssl.MemoryBIO(), ssl.MemoryBIO()
    connection = context.wrap_bio(incoming, outgoing, server_hostname="example.com")
    try:
        connection.do_handshake()
    except ssl.SSLWantReadError:
        pass
    hello = outgoing.read()
    found = client_hello_fingerprint(hello)
    assert len(found["tls_ja3"]) == 32 and found["tls_alpn"] == "h2,http/1.1"
    assert found == client_hello_fingerprint(hello)  # deterministic
    assert client_hello_fingerprint(hello[:30]) == {} and client_hello_fingerprint(b"GET / HTTP/1.1\r\n\r\n") == {}
    client_hello_fingerprint(hello[:60] + b"\xff" * 40)  # garbled input must never raise


def test_certificate_cache_and_disk_are_bounded(tmp_path, monkeypatch):
    from vpn4hound.mitm import ca as ca_module
    monkeypatch.setattr(ca_module, "MAX_CONTEXTS", 8)
    (tmp_path / "ca" / "hosts").mkdir(parents=True, mode=0o700)
    legacy = tmp_path / "ca" / "hosts" / "old.example.key"
    legacy.write_text("legacy private key")
    ca = CA(tmp_path / "ca")
    assert not legacy.exists()  # per-host files from earlier versions are never read back
    contexts = [ca.server_context(f"h{i}.example.com") for i in range(50)]
    assert len(ca._ctx) == 8 and list((tmp_path / "ca" / "hosts").iterdir()) == []
    assert ca.server_context("h49.example.com") is contexts[49]       # hot entry served from cache
    assert ca.server_context("h0.example.com") is not contexts[0]     # evicted: re-issued, still valid
    assert len(ca._ctx) == 8


def test_cached_certificate_is_reissued_after_ttl(tmp_path, monkeypatch):
    from vpn4hound.mitm import ca as ca_module
    ca = CA(tmp_path / "ca")
    first = ca.server_context("ttl.example.com")
    clock = ca_module.time.monotonic() + ca_module.CONTEXT_TTL + 1
    monkeypatch.setattr(ca_module.time, "monotonic", lambda: clock)
    assert ca.server_context("ttl.example.com") is not first


def test_mitm_database_stays_within_byte_quota(tmp_path):
    import sqlite3
    log = Log(str(tmp_path / "quota.db"), limit=200)
    log.quota = 400_000  # tiny quota so the test stays fast
    body = "x" * 20_000
    for i in range(120):
        log.add(client="10.77.0.2", host="old.example", method="GET", path=f"/{i}", req={}, status=200, resp={}, up=1, down=1)
        log.flow({"time": float(i), "url": f"tls://h{i}", "requestBody": body, "responseBody": body})
    with sqlite3.connect(log.path) as c:
        live = (c.execute("PRAGMA page_count").fetchone()[0] - c.execute("PRAGMA freelist_count").fetchone()[0]) * c.execute("PRAGMA page_size").fetchone()[0]
        newest = c.execute("SELECT MAX(id) FROM mitm_flows").fetchone()[0]
        kept = c.execute("SELECT COUNT(*) FROM mitm_flows").fetchone()[0]
        assert c.execute("PRAGMA integrity_check").fetchone()[0] == "ok"
    assert live <= log.quota and newest == 120 and 0 < kept < 120  # newest kept, oldest evicted
    assert (tmp_path / "quota.db").stat().st_size < 3 * log.quota  # freed pages are reused


def test_quota_setting_is_clamped():
    from vpn4hound.mitm.proxy import db_quota_mb
    assert (db_quota_mb(1), db_quota_mb(10**9), db_quota_mb("big"), db_quota_mb(2048)) == (16, 102400, 1024, 2048)

from datetime import datetime, timedelta, timezone
import json
import sqlite3

import pytest

from vpn4hound.web.capture import Packets
from test_web_service import lab, certificates, web_request


@pytest.fixture
def history(tmp_path):
    path = tmp_path / "history.db"
    base = datetime(2026, 10, 31, 10, 0, tzinfo=timezone.utc)
    with sqlite3.connect(path) as db:
        db.execute("CREATE TABLE packets (id INTEGER PRIMARY KEY,created_at TEXT,src_ip TEXT,dst_ip TEXT,src_port INTEGER,dst_port INTEGER,proto TEXT,length INTEGER,summary TEXT,payload_text TEXT,payload_hex TEXT,interface TEXT)")
        db.executemany("INSERT INTO packets VALUES (?,?,?,?,?,?,?,?,?,?,?,?)", [
            (i, (base + timedelta(seconds=i)).isoformat(), "10.77.0.2" if i % 2 else "198.51.100.2", "198.51.100.2" if i % 2 else "10.77.0.2",
             50000 if i % 2 else 443, 443 if i % 2 else 50000, "dns" if i % 3 == 0 else "tls", 60 + i,
             "historical-only" if i == 1 else "100%_literal" if i == 2 else "fixture.example", "", "", "vpn4m0")
            for i in range(1, 341)
        ])
    return Packets(path)


def test_history_search_is_not_limited_to_latest_200(history):
    assert history.read()["rows"][0]["id"] == 340
    assert all(row["id"] > 1 for row in history.read()["rows"])
    result = history.query({"q": "historical-only"})
    assert result["total"] == 1 and result["rows"][0]["id"] == 1
    assert "payload_text" not in result["rows"][0]
    assert history.read(1)["interface"] == "vpn4m0"


def test_host_and_free_text_combine_instead_of_discarding_host(history):
    before = history.path.read_bytes()
    assert history.query({"q": "historical-only", "host": "fixture.example"})["total"] == 0
    assert history.query({"q": "historical-only", "not_host": "fixture.example"})["total"] == 1
    assert history.query({"q": "historical-only", "host": "historical"})["total"] == 1
    assert history.query({"host": "' OR 1=1 --"})["total"] == 0
    with pytest.raises(ValueError):
        history.query({"host": "x" * 257})
    assert history.path.read_bytes() == before


def test_filters_combine_and_page_with_stable_order(history):
    result = history.query({"protocol": "tls", "src": "10.77.0.2", "port": "443", "min_bytes": "200", "max_bytes": "300", "page": "2", "limit": "7", "sort": "length", "order": "asc"})
    expected = [i for i in range(1, 341) if i % 3 and i % 2 and 200 <= 60 + i <= 300]
    assert result["total"] == len(expected)
    assert [row["id"] for row in result["rows"]] == expected[7:14]
    assert result["totalBytes"] == sum(60 + i for i in expected)
    assert history.query({"ip": "10.77.0.2"})["total"] == 340
    assert history.query({"dst": "10.77.0.2"})["total"] == 170


def test_time_range_normalizes_timezone_and_search_escapes_wildcards(history):
    result = history.query({"since": "2026-10-31T11:01:00+01:00", "until": "2026-10-31T10:02:00Z", "sort": "created_at", "order": "asc"})
    assert [row["id"] for row in result["rows"]] == list(range(60, 110))
    assert result["total"] == 61
    assert history.query({"q": "%_"})["total"] == 1
    assert history.query({"q": "' OR 1=1 --"})["total"] == 0


@pytest.mark.parametrize("query", [
    {"sort": "id;DROP TABLE packets"}, {"order": "desc;--"}, {"protocol": "tls') OR 1=1--"}, {"ip": "10.77.0"},
    {"port": "65536"}, {"page": "0"}, {"limit": "201"}, {"since": "yesterday"}, {"since": "2026-10-31T10:00:00"},
    {"since": "2026-11-01T00:00:00Z", "until": "2026-10-31T00:00:00Z"}, {"min_bytes": "100", "max_bytes": "90"},
    {"q": "x" * 257}, {"private_key": "temporary-fake-secret"},
])
def test_invalid_or_injected_filters_never_modify_the_database(history, query):
    before = history.path.read_bytes()
    with pytest.raises(ValueError):
        history.query(query)
    assert history.path.read_bytes() == before


def test_web_query_validation_nonce_and_local_bundle(lab, history):
    with lab(packets=history.path) as (ui, _proxy, _origin):
        result = json.loads(web_request(ui, "/api/packets?q=historical-only&limit=10")[2])
        assert result["total"] == 1 and result["rows"][0]["id"] == 1
        assert web_request(ui, "/api/packets?port=0")[0] == 400
        assert web_request(ui, "/api/packets?port=53&port=443")[0] == 400
        status, headers, body = web_request(ui, "/")
        nonce = body.split(b'name="csp-nonce" content="')[1].split(b'"')[0].decode()
        assert status == 200 and nonce != "__CSP_NONCE__" and "'nonce-" + nonce + "'" in headers["Content-Security-Policy"]
        assert "'unsafe-eval'" not in headers["Content-Security-Policy"]
        for path in ("/viewer/viewer.js", "/viewer/viewer.css"):
            assert web_request(ui, path)[0] == 200
        assert web_request(ui, "/viewer/../../mitm/ca.key")[0] == 404


def test_domain_names_and_tls_facts_are_searchable_and_readable(tmp_path):
    path = tmp_path / "named.db"
    with sqlite3.connect(path) as db:
        db.execute("CREATE TABLE packets (id INTEGER PRIMARY KEY,created_at TEXT,src_ip TEXT,dst_ip TEXT,src_port INTEGER,dst_port INTEGER,proto TEXT,length INTEGER,summary TEXT,payload_text TEXT,payload_hex TEXT,domain TEXT,domain_source TEXT,details_json TEXT)")
        db.execute("INSERT INTO packets VALUES (1,'2026-10-31T10:00:00+00:00','10.77.0.2','198.51.100.9',50000,443,'tls',90,'TCP 10.77.0.2:50000 -> 198.51.100.9:443','','','named.example','flow',?)",
                   (json.dumps({"tls_ja3": "a" * 32, "tls_alpn": "h2", "secret": "never exposed"}),))
    packets = Packets(path)
    found = packets.query({"q": "named.example"})
    assert found["total"] == 1 and found["rows"][0]["domain"] == "named.example"
    assert packets.query({"q": "TCP", "host": "named.example"})["total"] == 1
    assert packets.query({"q": "TCP", "not_host": "named.example"})["total"] == 0
    detail = packets.read(1)
    assert detail["tls_ja3"] == "a" * 32 and detail["tls_alpn"] == "h2" and "secret" not in json.dumps(detail) and "details_json" not in detail


def test_excluding_filters_keep_rows_with_missing_values(tmp_path):
    path = tmp_path / "exclude.db"
    with sqlite3.connect(path) as db:
        db.execute("CREATE TABLE packets (id INTEGER PRIMARY KEY,created_at TEXT,src_ip TEXT,dst_ip TEXT,src_port INTEGER,dst_port INTEGER,proto TEXT,length INTEGER,summary TEXT,payload_text TEXT,payload_hex TEXT)")
        db.executemany("INSERT INTO packets VALUES (?,?,?,?,?,?,?,?,?,?,?)", [
            (1, "2026-10-31T10:00:00+00:00", "10.77.0.2", "9.9.9.9", 5000, 53, "dns", 60, "DNS query tracker.example", "", ""),
            (2, "2026-10-31T10:00:01+00:00", "10.77.0.2", "198.51.100.1", 5001, 443, "tls", 90, "TLS ok", "", ""),
            (3, "2026-10-31T10:00:02+00:00", "10.77.0.2", "198.51.100.1", None, None, "icmp", 40, None, "", ""),
        ])
    packets = Packets(path)
    ids = lambda **filters: sorted(row["id"] for row in packets.query(filters)["rows"])
    assert ids(not_protocol="dns") == [2, 3] and ids(not_ip="9.9.9.9") == [2, 3] and ids(not_port="53") == [2, 3]
    assert ids(not_q="tracker") == [2, 3] and ids(not_protocol="dns,tls") == [3] and ids(q="ok", not_q="tracker") == [2]
    for bad in ({"not_ip": "nope"}, {"not_port": "0"}, {"not_protocol": "dns;drop"}, {"not_q": "a b c d e f g h i"}):
        with pytest.raises(ValueError):
            packets.query(bad)

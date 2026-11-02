import json
import socket
import struct
import threading

import pytest

from test_server_logic import setup
from test_web_service import lab, certificates, web_request  # noqa: F401  (fixtures)
from test_web_rbac import login
from vpn4hound import snapshots
from vpn4hound.tunnel import config, dns_service
from vpn4hound.tunnel.dns_service import DNSService, load_document, parse_query, answer_summary

JSON = {"Content-Type": "application/json"}


def query(name, qtype=1, ident=0x1234):
    return struct.pack("!6H", ident, 0x0100, 1, 0, 0, 0) + dns_service.encode_name(name) + struct.pack("!HH", qtype, 1)


def rcode(reply):
    return reply[3] & 0xF


class Upstream:
    """Loopback resolver: answers every A query with `address`, or stays silent."""

    def __init__(self, address="93.184.216.34", silent=False, ttl=120, cname=None):
        self.sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        self.sock.bind(("127.0.0.1", 0))
        self.sock.settimeout(0.2)
        self.address, self.silent, self.ttl, self.seen, self.done, self.cname = address, silent, ttl, 0, False, cname
        threading.Thread(target=self.run, daemon=True).start()

    @property
    def spec(self):
        return f"127.0.0.1:{self.sock.getsockname()[1]}"

    def run(self):
        while not self.done:
            try:
                data, addr = self.sock.recvfrom(4096)
            except (socket.timeout, OSError):
                continue
            self.seen += 1
            if self.silent:
                continue
            q = parse_query(data)
            if self.cname:
                target = dns_service.encode_name(self.cname)
                answer = b"\xc0\x0c" + struct.pack("!HHIH", 5, 1, self.ttl, len(target)) + target
            else:
                answer = b"\xc0\x0c" + struct.pack("!HHIH", 1, 1, self.ttl, 4) + socket.inet_aton(self.address)
            self.sock.sendto(struct.pack("!6H", q["id"], 0x8180, 1, 1, 0, 0) + q["question"] + answer, addr)

    def close(self):
        self.done = True
        self.sock.close()


@pytest.fixture
def upstreams():
    made = []
    yield lambda **kw: made.append(Upstream(**kw)) or made[-1]
    for item in made:
        item.close()


def service(doc):
    manager, options = load_document({"enabled": True, **doc})
    return DNSService(manager, options)


def test_private_zone_device_records_and_no_leak_upstream(upstreams):
    up = upstreams()
    dns = service({"upstreams": [up.spec], "records": [{"name": "nas.vpn4hound.internal", "type": "A", "value": "10.77.0.50"}]})
    dns.sync_peers([("phone", "10.77.0.2", "fd00:77::2")])
    reply = dns.handle(query("phone.vpn4hound.internal", 28), "10.77.0.3")
    assert rcode(reply) == 0 and reply[2] & 0x04 and socket.inet_pton(socket.AF_INET6, "fd00:77::2") in reply
    assert socket.inet_aton("10.77.0.50") in dns.handle(query("nas.vpn4hound.internal"), "10.77.0.2")
    assert rcode(dns.handle(query("ghost.vpn4hound.internal"), "10.77.0.2")) == 3
    assert up.seen == 0  # the private zone never reaches a public resolver
    dns.sync_peers([])
    dns.sync_peers([])  # idempotent removal
    assert rcode(dns.handle(query("phone.vpn4hound.internal", 28), "10.77.0.2")) == 3


def test_upstream_cache_failover_and_ttl(upstreams):
    dead, alive = upstreams(silent=True), upstreams(ttl=1)
    dns = service({"upstreams": [dead.spec, alive.spec], "timeout": 0.3})
    reply = dns.handle(query("example.com", ident=7), "10.77.0.2")
    assert rcode(reply) == 0 and reply[:2] == b"\x00\x07" and answer_summary(reply)[2] == ["93.184.216.34"]
    assert dns.metrics["failovers"] == 1 and dns.metrics["timeouts"] == 1
    assert dns.handle(query("example.com", ident=8), "10.77.0.2")[:2] == b"\x00\x08"
    assert dns.metrics["cacheHits"] == 1 and alive.seen == 1
    for entry in dns.cache:  # expire: TTL 1 s
        dns.cache[entry] = (0, dns.cache[entry][1])
    dns.handle(query("example.com"), "10.77.0.2")
    assert alive.seen == 2


def test_all_upstreams_down_is_servfail_not_a_hang(upstreams):
    dns = service({"upstreams": [upstreams(silent=True).spec], "timeout": 0.2})
    assert rcode(dns.handle(query("example.com"), "10.77.0.2")) == 2 and dns.metrics["servfail"] == 1


def test_split_rules_deny_device_scope_and_rebinding(upstreams):
    corp, public, rebind = upstreams(address="93.184.216.77"), upstreams(), upstreams(address="192.168.1.1")
    dns = service({"upstreams": [public.spec], "rules": [
        {"suffix": "corp.example", "action": "upstream", "upstream": corp.spec, "priority": 50},
        {"suffix": "ads.example", "action": "deny", "device": "phone", "priority": 100},
        {"suffix": "evil.example", "action": "upstream", "upstream": rebind.spec}]})
    dns.sync_peers([("phone", "10.77.0.2", None), ("laptop", "10.77.0.3", None)])
    assert answer_summary(dns.handle(query("git.corp.example"), "10.77.0.3"))[2] == ["93.184.216.77"] and public.seen == 0
    assert rcode(dns.handle(query("x.ads.example"), "10.77.0.2")) == 3
    assert rcode(dns.handle(query("x.ads.example"), "10.77.0.3")) == 0  # the rule is scoped to phone
    assert rcode(dns.handle(query("a.evil.example"), "10.77.0.2")) == 5 and dns.metrics["rebindingBlocked"] == 1


def test_upstream_cname_into_private_zone_and_mapped_addresses_are_refused(upstreams):
    dns = service({"upstreams": [upstreams(cname="phone.vpn4hound.internal").spec]})
    assert rcode(dns.handle(query("lure.example"), "10.77.0.2")) == 5
    assert dns_service._private("::ffff:10.0.0.1")


def test_malformed_queries_never_crash():
    dns = service({})
    assert dns.handle(b"\x00", "10.77.0.2") is None
    assert rcode(dns.handle(b"\x00\x01" + b"\x81\x80" + bytes(8), "10.77.0.2")) == 1
    looped = struct.pack("!6H", 1, 0, 1, 0, 0, 0) + b"\xc0\x0c" + b"\x00\x01\x00\x01"
    assert rcode(dns.handle(looped, "10.77.0.2")) == 1


@pytest.mark.parametrize("doc", [{"upstreams": ["not-an-ip"]}, {"timeout": 9}, {"records": [{"name": "m.x", "type": "MX", "value": "mail"}]},
                                 {"rules": [{"suffix": "x", "action": "explode"}]}, {"surprise": 1}])
def test_invalid_documents_are_rejected(doc):
    with pytest.raises(ValueError):
        load_document(doc)


def test_server_registers_peers_and_reports_status(tmp_path, monkeypatch):
    started = []
    monkeypatch.setattr(DNSService, "start", lambda self, addresses: started.extend(addresses))
    srv, *_ = setup(tmp_path, monkeypatch)
    (config.home() / "dns.json").write_text(json.dumps({"enabled": True}))
    srv.load_dns()
    assert started == [srv.server_ip]
    assert srv.status()["dns"]["enabled"] and srv.status()["dns"]["records"] == 1
    reply = srv.dns.handle(query("phone.vpn4hound.internal"), "10.77.0.2")
    assert rcode(reply) == 0
    (config.home() / "dns.json").write_text("{ broken")
    srv.load_dns()
    assert srv.dns is not None and srv.status()["dns"]["error"]


def test_panel_validates_saves_and_snapshots_dns(lab):
    with lab() as (ui, _proxy, _origin):
        config.init_server()
        post = lambda doc: web_request(ui, "/api/manage/dns", method="POST", body=json.dumps({"document": doc}), headers=JSON)[0]
        assert post({"timeout": 99}) == 400 and not (config.home() / "dns.json").exists()
        assert post({"enabled": True, "upstreams": ["9.9.9.9"]}) == 200
        assert json.loads(web_request(ui, "/api/manage/dns")[2])["document"]["upstreams"] == ["9.9.9.9"]
        assert post({"enabled": False}) == 200
        assert any("dns.json" in m["files"] for m in snapshots.list_snapshots())
        assert login(ui, "analyst")("/api/manage/dns", "POST", {"document": {}}) == 403

import pytest

from vpn4hound.tunnel.dns import DNSManager, Record, Rule


def test_private_records_have_precedence_and_ttl_expiry():
    now = [100.0]
    dns = DNSManager(clock=lambda: now[0])
    dns.upsert(Record.build("api.vpn4hound.internal", "A", "10.77.0.2", 5, priority=10, now=now[0]))
    assert dns.resolve("api.vpn4hound.internal", now=now[0])[0].value == "10.77.0.2"
    now[0] += 6
    assert dns.resolve("api.vpn4hound.internal", now=now[0]) == ()


def test_negative_cache_and_split_rules():
    dns = DNSManager(max_cache=2)
    dns.set_rules([Rule.build("blocked.example", "deny", priority=100), Rule.build("example", "upstream", priority=10)])
    assert dns.resolve("blocked.example", upstream=lambda *_: (("A", "1.2.3.4", 60),)) == ()
    assert dns.resolve("www.example", upstream=lambda *_: (("A", "1.2.3.4", 60),))[0].source == "upstream"
    assert dns.status()["denied"] == 1 and dns.status()["upstream"] == 1


def test_device_registration_and_unregister_is_idempotent():
    dns = DNSManager()
    assert len(dns.register_device("phone", ["10.77.0.2", "2001:db8::2"])) == 2
    assert dns.resolve("phone.vpn4hound.internal", "AAAA")[0].value == "2001:db8::2"
    assert dns.unregister_device("phone") == 2
    assert dns.unregister_device("phone") == 0


@pytest.mark.parametrize("args", [
    ("bad", "A", "not-an-ip", 60), ("x", "A", "10.0.0.1", 0), ("x", "TXT", "value", 86401),
])
def test_records_are_strictly_validated(args):
    with pytest.raises(ValueError):
        Record.build(*args)

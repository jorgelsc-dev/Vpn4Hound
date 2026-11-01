"""In-memory DNS policy and private-zone manager for the VPN server.

This module is intentionally independent from socket I/O. The gateway can
use it from a native DNS adapter without putting a resolver or database query
on the packet-forwarding path.
"""
from __future__ import annotations

from collections import OrderedDict
from dataclasses import dataclass
import ipaddress
import time


RECORD_TYPES = frozenset({"A", "AAAA", "CNAME", "PTR", "TXT", "MX", "SRV"})
SOURCES = frozenset({"manual", "device", "upstream", "cache"})
RULE_ACTIONS = frozenset({"allow", "deny", "local", "upstream", "no_cache"})
MAX_TTL = 86400


def normalize_name(value: str) -> str:
    if not isinstance(value, str) or not value.strip():
        raise ValueError("DNS name is required")
    value = value.strip().rstrip(".").lower()
    try:
        value = value.encode("idna").decode("ascii")
    except UnicodeError:
        raise ValueError("invalid DNS name") from None
    if len(value) > 253 or any(not label or len(label) > 63 for label in value.split(".")):
        raise ValueError("invalid DNS name")
    return value


def _ttl(value) -> int:
    if type(value) is not int or not 1 <= value <= MAX_TTL:
        raise ValueError(f"TTL must be between 1 and {MAX_TTL} seconds")
    return value


def _value(record_type: str, value: str) -> str:
    text = str(value).strip()
    if record_type in {"A", "AAAA"}:
        parsed = ipaddress.ip_address(text)
        if (record_type == "A" and parsed.version != 4) or (record_type == "AAAA" and parsed.version != 6):
            raise ValueError(f"{record_type} requires an IPv{4 if record_type == 'A' else 6} address")
        return str(parsed)
    if record_type in {"CNAME", "PTR"}:
        return normalize_name(text)
    if record_type not in RECORD_TYPES or not text or len(text) > 1024:
        raise ValueError("invalid DNS record value")
    return text


@dataclass(frozen=True)
class Record:
    name: str
    record_type: str
    value: str
    ttl: int
    source: str = "manual"
    scope: str = "private"
    device: str | None = None
    priority: int = 100
    created_at: float = 0.0
    expires_at: float = 0.0
    hits: int = 0
    errors: int = 0

    @classmethod
    def build(cls, name, record_type, value, ttl, *, source="manual", scope="private", device=None, priority=100, now=None):
        record_type = str(record_type).upper()
        if record_type not in RECORD_TYPES or source not in SOURCES:
            raise ValueError("unsupported record type or source")
        if type(priority) is not int or not 0 <= priority <= 1_000_000:
            raise ValueError("priority must be between 0 and 1000000")
        now = time.time() if now is None else now
        ttl = _ttl(ttl)
        return cls(normalize_name(name), record_type, _value(record_type, value), ttl, source, str(scope),
                   str(device) if device is not None else None, priority, now, now + ttl)


@dataclass(frozen=True)
class Rule:
    suffix: str
    action: str
    priority: int = 100
    device: str | None = None
    upstream: str | None = None
    ttl: int | None = None

    @classmethod
    def build(cls, suffix, action, *, priority=100, device=None, upstream=None, ttl=None):
        if action not in RULE_ACTIONS:
            raise ValueError("unsupported DNS rule action")
        if type(priority) is not int or not 0 <= priority <= 1_000_000:
            raise ValueError("priority must be between 0 and 1000000")
        if ttl is not None:
            ttl = _ttl(ttl)
        return cls(normalize_name(suffix), action, priority, device, str(upstream) if upstream else None, ttl)


class DNSManager:
    def __init__(self, suffix="vpn4hound.internal", *, max_cache=4096, clock=None):
        self.suffix = normalize_name(suffix)
        if type(max_cache) is not int or not 1 <= max_cache <= 1_000_000:
            raise ValueError("max_cache must be between 1 and 1000000")
        self.max_cache = max_cache
        self.clock = clock or time.time
        self.records: dict[tuple[str, str, str | None], Record] = {}
        self.rules: list[Rule] = []
        self.upstreams: list[str] = []
        self.cache: OrderedDict[tuple[str, str, str | None], tuple[float, tuple[Record, ...]]] = OrderedDict()
        self.metrics = {"queries": 0, "answers": 0, "nxdomain": 0, "cache_hits": 0, "cache_misses": 0,
                        "upstream": 0, "denied": 0, "errors": 0}

    def set_upstreams(self, values):
        if not isinstance(values, (list, tuple)) or any(not isinstance(item, str) or not item.strip() for item in values):
            raise ValueError("upstreams must be a list of addresses")
        self.upstreams = list(dict.fromkeys(str(item).strip() for item in values))

    def set_rules(self, rules):
        if not isinstance(rules, (list, tuple)):
            raise ValueError("rules must be a list")
        self.rules = sorted(list(rules), key=lambda rule: (-rule.priority, -len(rule.suffix), rule.suffix))
        self.cache.clear()

    def upsert(self, record: Record):
        if not isinstance(record, Record):
            raise ValueError("record must be a Record")
        key = (record.name, record.record_type, record.device)
        self.records[key] = record
        self._invalidate(record.name)
        return record

    def remove(self, name, record_type=None, device=None) -> int:
        name = normalize_name(name)
        keys = [key for key in self.records if key[0] == name and (record_type is None or key[1] == str(record_type).upper())
                and (device is None or key[2] == device)]
        for key in keys:
            self.records.pop(key, None)
        self._invalidate(name)
        return len(keys)

    def register_device(self, device, addresses, *, ttl=60, now=None):
        device = normalize_name(device)
        created = []
        for address in addresses:
            parsed = ipaddress.ip_address(address)
            record_type = "A" if parsed.version == 4 else "AAAA"
            created.append(self.upsert(Record.build(f"{device}.{self.suffix}", record_type, str(parsed), ttl,
                                                     source="device", device=device, now=now)))
        return created

    def unregister_device(self, device):
        device = str(device)
        keys = [key for key, value in self.records.items() if value.device == device and value.source == "device"]
        for key in keys:
            self.records.pop(key, None)
        self.cache = OrderedDict((key, value) for key, value in self.cache.items() if key[2] != device)
        return len(keys)

    def resolve(self, name, record_type="A", *, device=None, upstream=None, now=None):
        now = self.clock() if now is None else now
        name, record_type = normalize_name(name), str(record_type).upper()
        if record_type not in RECORD_TYPES:
            raise ValueError("unsupported record type")
        self.metrics["queries"] += 1
        key = (name, record_type, device)
        cached = self.cache.get(key)
        if cached and cached[0] > now:
            self.cache.move_to_end(key)
            self.metrics["cache_hits"] += 1
            self.metrics["answers"] += bool(cached[1])
            self.metrics["nxdomain"] += not bool(cached[1])
            return cached[1]
        if cached:
            self.cache.pop(key, None)
        self.metrics["cache_misses"] += 1
        rule = self._rule(name, device)
        if rule and rule.action == "deny":
            self.metrics["denied"] += 1
            self._cache(key, (), now + (rule.ttl or 30), now)
            return ()
        local = self._local(name, record_type, device, now)
        if local and (not rule or rule.action in {"allow", "local"}):
            self.metrics["answers"] += 1
            return self._cache(key, tuple(local), now + min(r.ttl for r in local), now)
        if rule and rule.action == "local":
            self.metrics["nxdomain"] += 1
            return self._cache(key, (), now + (rule.ttl or 30), now)
        resolver = upstream
        if resolver is None and self.upstreams:
            resolver = lambda _name, _type, _device: ()
        if resolver is not None and not (rule and rule.action == "no_cache"):
            try:
                answers = tuple(resolver(name, record_type, device) or ())
                records = tuple(Record.build(name, item[0], item[1], min(_ttl(item[2]), rule.ttl) if rule and rule.ttl else item[2],
                                              source="upstream", device=device, now=now) for item in answers)
                self.metrics["upstream"] += 1
                self.metrics["answers"] += bool(records)
                self.metrics["nxdomain"] += not bool(records)
                if rule and rule.action == "no_cache":
                    return records
                return self._cache(key, records, now + (min(r.ttl for r in records) if records else 30), now)
            except (TypeError, ValueError, IndexError):
                self.metrics["errors"] += 1
        self.metrics["nxdomain"] += 1
        return self._cache(key, (), now + 30, now)

    def _rule(self, name, device):
        return next((rule for rule in self.rules if (device is None or rule.device in (None, device))
                      and (name == rule.suffix or name.endswith("." + rule.suffix))), None)

    def _local(self, name, record_type, device, now):
        values = []
        for record in self.records.values():
            if record.name != name or record.record_type != record_type:
                continue
            if record.device is not None and device not in (None, record.device):
                continue
            if record.expires_at and record.expires_at <= now:
                continue
            values.append(record)
        return sorted(values, key=lambda record: (-record.priority, record.source, record.value))

    def _cache(self, key, records, expires_at, now):
        self.cache[key] = (expires_at, tuple(records))
        self.cache.move_to_end(key)
        while len(self.cache) > self.max_cache:
            self.cache.popitem(last=False)
        return tuple(records)

    def _invalidate(self, name):
        for key in list(self.cache):
            if key[0] == name or key[0].endswith("." + name):
                self.cache.pop(key, None)

    def status(self):
        return {**self.metrics, "records": len(self.records), "cached": len(self.cache), "suffix": self.suffix,
                "upstreams": list(self.upstreams), "rules": len(self.rules)}

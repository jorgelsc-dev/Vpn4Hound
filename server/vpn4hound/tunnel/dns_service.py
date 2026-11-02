"""DNS listener for the server namespace: private zone from DNSManager, split upstreams with failover.

It runs in its own threads; the packet-forwarding loop never waits on a lookup. Only counters are kept:
query names, client addresses and answers are never logged.
"""
from __future__ import annotations

from collections import OrderedDict
from concurrent.futures import ThreadPoolExecutor
import ipaddress
import json
import secrets
import socket
import struct
import threading
import time

from .dns import DNSManager, Record, Rule, normalize_name

TYPES = {"A": 1, "CNAME": 5, "PTR": 12, "MX": 15, "TXT": 16, "AAAA": 28, "SRV": 33}
NAMES = {code: name for name, code in TYPES.items()}
NOERROR, FORMERR, SERVFAIL, NXDOMAIN, NOTIMP, REFUSED = 0, 1, 2, 3, 4, 5
NEGATIVE_TTL, MAX_CACHE_TTL = 30, 3600
DEFAULT_UPSTREAMS = ["1.1.1.1", "9.9.9.9"]


def load_document(document: dict) -> tuple[DNSManager, dict]:
    """Validate dns.json fully (raises ValueError) before anything is activated."""
    if not isinstance(document, dict) or document.keys() - {"enabled", "suffix", "upstreams", "timeout", "block_rebinding", "records", "rules"}:
        raise ValueError("dns.json accepts enabled, suffix, upstreams, timeout, block_rebinding, records and rules.")
    manager = DNSManager(document.get("suffix", "vpn4hound.internal"))
    upstreams = document.get("upstreams", DEFAULT_UPSTREAMS)
    manager.set_upstreams(upstreams)
    for item in manager.upstreams:
        parse_upstream(item)
    timeout = document.get("timeout", 2)
    if not isinstance(timeout, (int, float)) or not 0.2 <= timeout <= 5:
        raise ValueError("timeout must be between 0.2 and 5 seconds.")
    for item in document.get("records", []):
        if not isinstance(item, dict) or item.keys() - {"name", "type", "value", "ttl", "priority"}:
            raise ValueError("records accept name, type, value, ttl and priority.")
        record = Record.build(item.get("name"), item.get("type", "A"), item.get("value"), item.get("ttl", 300), priority=item.get("priority", 100))
        encode_rdata(record)  # unencodable MX/SRV/TXT values are rejected here, not at query time
        manager.upsert(record)
    rules = []
    for item in document.get("rules", []):
        if not isinstance(item, dict) or item.keys() - {"suffix", "action", "priority", "device", "upstream", "ttl"}:
            raise ValueError("rules accept suffix, action, priority, device, upstream and ttl.")
        if item.get("upstream"):
            parse_upstream(item["upstream"])
        rules.append(Rule.build(item.get("suffix"), item.get("action"), priority=item.get("priority", 100),
                                device=item.get("device"), upstream=item.get("upstream"), ttl=item.get("ttl")))
    manager.set_rules(rules)
    return manager, {"enabled": document.get("enabled", False) is True, "timeout": float(timeout),
                     "block_rebinding": document.get("block_rebinding", True) is not False}


def parse_upstream(value: str) -> tuple[str, int]:
    text = str(value).strip()
    if text.startswith("["):
        host, _, port = text[1:].partition("]")
        port = port.lstrip(":") or "53"
    elif text.count(":") == 1:
        host, port = text.split(":")
    else:
        host, port = text, "53"
    if not port.isdigit() or not 1 <= int(port) <= 65535:
        raise ValueError(f"Invalid DNS upstream port: {value}")
    return str(ipaddress.ip_address(host)), int(port)


def encode_name(name: str) -> bytes:
    name = normalize_name(name)
    return b"".join(bytes([len(label)]) + label.encode() for label in name.split(".")) + b"\x00"


def _read_name(data: bytes, offset: int) -> tuple[str, int]:
    """Returns (name, offset after the name); follows compression pointers with a loop bound."""
    labels, end, jumps = [], None, 0
    while True:
        if offset >= len(data):
            raise ValueError("Truncated DNS name.")
        length = data[offset]
        if length & 0xC0 == 0xC0:
            if offset + 1 >= len(data) or jumps > 16:
                raise ValueError("Invalid DNS compression.")
            end = offset + 2 if end is None else end
            offset, jumps = ((length & 0x3F) << 8) | data[offset + 1], jumps + 1
            continue
        if length & 0xC0:
            raise ValueError("Invalid DNS label.")
        offset += 1
        if length == 0:
            return ".".join(labels), offset if end is None else end
        labels.append(data[offset:offset + length].decode("ascii", "replace"))
        offset += length


def parse_query(data: bytes) -> dict:
    if len(data) < 12:
        raise ValueError("Short DNS message.")
    ident, flags, qd, an, ns, _ar = struct.unpack_from("!6H", data)
    if flags & 0x8000 or qd != 1 or an or ns:
        raise ValueError("Not a single-question DNS query.")
    name, offset = _read_name(data, 12)
    if offset + 4 > len(data):
        raise ValueError("Truncated DNS question.")
    qtype, qclass = struct.unpack_from("!HH", data, offset)
    return {"id": ident, "flags": flags, "opcode": (flags >> 11) & 0xF, "name": name.lower(), "qtype": qtype,
            "qclass": qclass, "question": data[12:offset + 4]}


def encode_rdata(record: Record) -> bytes:
    kind, value = record.record_type, record.value
    if kind == "A":
        return socket.inet_pton(socket.AF_INET, value)
    if kind == "AAAA":
        return socket.inet_pton(socket.AF_INET6, value)
    if kind in ("CNAME", "PTR"):
        return encode_name(value)
    if kind == "TXT":
        raw = value.encode()
        return b"".join(bytes([len(raw[i:i + 255])]) + raw[i:i + 255] for i in range(0, len(raw), 255))
    parts = value.split()
    if kind == "MX" and len(parts) == 2 and parts[0].isdigit() and int(parts[0]) < 65536:
        return struct.pack("!H", int(parts[0])) + encode_name(parts[1])
    if kind == "SRV" and len(parts) == 4 and all(p.isdigit() and int(p) < 65536 for p in parts[:3]):
        return struct.pack("!HHH", *map(int, parts[:3])) + encode_name(parts[3])
    raise ValueError(f"{kind} value must be " + ("'preference host'" if kind == "MX" else "'priority weight port target'"))


def response(query: dict, rcode: int, records=(), authoritative=False) -> bytes:
    flags = 0x8000 | (query["opcode"] << 11) | (query["flags"] & 0x0100) | 0x0080 | (0x0400 if authoritative else 0) | rcode
    answers = b"".join(b"\xc0\x0c" + struct.pack("!HHIH", TYPES[r.record_type], 1, r.ttl, len(rdata)) + rdata
                       for r in records for rdata in (encode_rdata(r),))
    return struct.pack("!6H", query["id"], flags, 1, len(records), 0, 0) + query["question"] + answers


def answer_summary(data: bytes) -> tuple[int, int, list[str], list[str]]:
    """(rcode, min answer TTL, A/AAAA addresses, CNAME/DNAME targets) of an upstream reply, for caching and rebinding checks."""
    _ident, flags, qd, an, _ns, _ar = struct.unpack_from("!6H", data)
    offset = 12
    for _ in range(qd):
        offset = _read_name(data, offset)[1] + 4
    ttl, addresses, targets = MAX_CACHE_TTL, [], []
    for _ in range(an):
        offset = _read_name(data, offset)[1]
        rtype, _rclass, rttl, length = struct.unpack_from("!HHIH", data, offset)
        offset += 10
        if offset + length > len(data):
            raise ValueError("Truncated DNS answer.")
        ttl = min(ttl, rttl)
        if (rtype, length) in ((1, 4), (28, 16)):
            addresses.append(str(ipaddress.ip_address(data[offset:offset + length])))
        elif rtype in (5, 39):
            targets.append(_read_name(data, offset)[0].lower().rstrip("."))
        offset += length
    return flags & 0xF, (ttl if an else NEGATIVE_TTL), addresses, targets


def _private(address: str) -> bool:
    parsed = ipaddress.ip_address(address)
    parsed = getattr(parsed, "ipv4_mapped", None) or parsed
    return parsed.is_private or parsed.is_loopback or parsed.is_link_local or parsed.is_unspecified


class DNSService:
    """Answers peers on the server's virtual address(es), port 53."""

    def __init__(self, manager: DNSManager, options: dict, *, workers=8, max_cache=4096):
        self.manager, self.options = manager, options
        self.devices: dict[str, str] = {}
        self.cache: OrderedDict[tuple, tuple[float, bytes]] = OrderedDict()
        self.max_cache = max_cache
        self.lock = threading.Lock()
        self.pool = ThreadPoolExecutor(workers, thread_name_prefix="vpn4hound-dns")
        self.socks: list[socket.socket] = []
        self.stopped = False
        self.metrics = {"queries": 0, "local": 0, "cacheHits": 0, "upstream": 0, "nxdomain": 0, "servfail": 0,
                        "refused": 0, "timeouts": 0, "failovers": 0, "rebindingBlocked": 0, "formerr": 0, "latencyMsTotal": 0.0}
        self.upstream_state = {item: {"ok": 0, "failed": 0} for item in manager.upstreams}

    def replace(self, manager: DNSManager, options: dict) -> None:
        """Atomic swap after a validated dns.json change; registered devices carry over."""
        with self.lock:
            for name, ips in self._registered().items():
                manager.register_device(name, ips)
            self.manager, self.options, self.cache = manager, options, OrderedDict()
            self.upstream_state = {item: self.upstream_state.get(item, {"ok": 0, "failed": 0}) for item in manager.upstreams}

    def _registered(self) -> dict[str, list[str]]:
        found: dict[str, list[str]] = {}
        for record in self.manager.records.values():
            if record.source == "device" and record.device:
                found.setdefault(record.device, []).append(record.value)
        return found

    def sync_peers(self, peers) -> None:
        """Idempotent: peers is [(name, ip, ip6|None)]. Removed peers lose their records."""
        wanted = {name: [ip] + ([ip6] if ip6 else []) for name, ip, ip6 in peers}
        with self.lock:
            current = self._registered()
            for name in current.keys() - wanted.keys():
                self.manager.unregister_device(name)
            for name, ips in wanted.items():
                if sorted(current.get(name, [])) != sorted(ips):
                    self.manager.unregister_device(name)
                    self.manager.register_device(name, ips, ttl=60)
            self.devices = {ip: name for name, ips in wanted.items() for ip in ips}

    def start(self, addresses) -> None:
        for address in addresses:
            family = socket.AF_INET6 if ":" in address else socket.AF_INET
            sock = socket.socket(family, socket.SOCK_DGRAM)
            sock.bind((address, 53))
            sock.settimeout(1.0)
            self.socks.append(sock)
            threading.Thread(target=self._serve, args=(sock,), name="vpn4hound-dns-listener", daemon=True).start()

    def close(self) -> None:
        self.stopped = True
        for sock in self.socks:
            sock.close()
        self.pool.shutdown(wait=False, cancel_futures=True)

    def _serve(self, sock) -> None:
        while not self.stopped:
            try:
                data, addr = sock.recvfrom(4096)
            except socket.timeout:
                continue
            except OSError:
                return
            self.pool.submit(self._answer, sock, data, addr)

    def _answer(self, sock, data, addr) -> None:
        reply = self.handle(data, addr[0])
        if reply:
            try:
                sock.sendto(reply, addr)
            except OSError:
                pass

    def handle(self, data: bytes, client: str) -> bytes | None:
        started = time.monotonic()
        try:
            query = parse_query(data)
        except (ValueError, struct.error):
            self.metrics["formerr"] += 1
            return None if len(data) < 12 else data[:2] + struct.pack("!H", 0x8000 | FORMERR) + b"\x00" * 8
        self.metrics["queries"] += 1
        try:
            return self._resolve(query, data, self.devices.get(client))
        finally:
            self.metrics["latencyMsTotal"] += (time.monotonic() - started) * 1000

    def _resolve(self, query, raw, device) -> bytes:
        if query["opcode"] != 0 or query["qclass"] != 1:
            return self._rcode(query, NOTIMP)
        try:
            name = normalize_name(query["name"])
        except ValueError:
            return self._rcode(query, FORMERR)
        manager, kind = self.manager, NAMES.get(query["qtype"])
        rule = manager._rule(name, device)
        if rule and rule.action == "deny":
            manager.metrics["denied"] += 1
            return self._rcode(query, NXDOMAIN, authoritative=True)
        private = name == manager.suffix or name.endswith("." + manager.suffix)
        if kind:
            local = manager._local(name, kind, device, time.time())
            if local:
                self.metrics["local"] += 1
                return response(query, NOERROR, local, authoritative=True)
        if private or (rule and rule.action == "local"):
            # The private zone never leaks to public resolvers: no record means NXDOMAIN here.
            return self._rcode(query, NXDOMAIN, authoritative=True)
        return self._forward(query, raw, rule, name)

    def _rcode(self, query, rcode, authoritative=False) -> bytes:
        key = {NXDOMAIN: "nxdomain", SERVFAIL: "servfail", REFUSED: "refused", FORMERR: "formerr"}.get(rcode)
        if key:
            self.metrics[key] += 1
        return response(query, rcode, authoritative=authoritative)

    def _forward(self, query, raw, rule, name) -> bytes:
        cacheable = not (rule and rule.action == "no_cache")
        key = (name, query["qtype"], rule.upstream if rule else None)
        now = time.monotonic()
        with self.lock:
            hit = self.cache.get(key)
            if hit and hit[0] > now and cacheable:
                self.cache.move_to_end(key)
                self.metrics["cacheHits"] += 1
                # shortcut: cached TTLs are not decremented (life is capped at the answer TTL), so a client may hold a record up to 2x TTL.
                return struct.pack("!H", query["id"]) + hit[1][2:]
            if hit:
                self.cache.pop(key, None)
            upstreams = [rule.upstream] if rule and rule.upstream else list(self.manager.upstreams)
        for index, upstream in enumerate(upstreams):
            reply = self._ask(upstream, raw, query)
            if reply is None:
                if index + 1 < len(upstreams):
                    self.metrics["failovers"] += 1
                continue
            try:
                rcode, ttl, addresses, targets = answer_summary(reply)
            except (ValueError, struct.error):
                continue
            suffix = self.manager.suffix
            if any(t == suffix or t.endswith("." + suffix) for t in targets) or (
                    self.options.get("block_rebinding", True) and any(_private(a) for a in addresses)):
                # An upstream may never point clients into the private zone or at private addresses.
                self.metrics["rebindingBlocked"] += 1
                return self._rcode(query, REFUSED)
            self.metrics["upstream"] += 1
            if rcode == NXDOMAIN:
                self.metrics["nxdomain"] += 1
            if cacheable and rcode in (NOERROR, NXDOMAIN) and not reply[2] & 0x02:  # never cache truncated replies
                with self.lock:
                    self.cache[key] = (time.monotonic() + min(max(ttl, 1), MAX_CACHE_TTL if rcode == NOERROR else NEGATIVE_TTL), reply)
                    while len(self.cache) > self.max_cache:
                        self.cache.popitem(last=False)
            return reply
        return self._rcode(query, SERVFAIL)

    def _ask(self, upstream: str, raw: bytes, query: dict) -> bytes | None:
        host, port = parse_upstream(upstream)
        ident = secrets.randbits(16)  # fresh id + random source port per lookup, answer must echo the question
        family = socket.AF_INET6 if ":" in host else socket.AF_INET
        state = self.upstream_state.setdefault(upstream, {"ok": 0, "failed": 0})
        try:
            with socket.socket(family, socket.SOCK_DGRAM) as sock:
                sock.settimeout(self.options.get("timeout", 2))
                sock.connect((host, port))
                sock.send(struct.pack("!H", ident) + raw[2:])
                deadline = time.monotonic() + self.options.get("timeout", 2)
                while time.monotonic() < deadline:
                    reply = sock.recv(65535)
                    if len(reply) >= 12 and struct.unpack_from("!H", reply)[0] == ident and reply[2] & 0x80 \
                            and reply[12:12 + len(query["question"])].lower() == query["question"].lower():
                        state["ok"] += 1
                        return struct.pack("!H", query["id"]) + reply[2:]
        except socket.timeout:
            self.metrics["timeouts"] += 1
        except OSError:
            pass
        state["failed"] += 1
        return None

    def status(self) -> dict:
        queries = self.metrics["queries"] or 1
        return {**{k: v for k, v in self.metrics.items() if k != "latencyMsTotal"},
                "latencyMsAvg": round(self.metrics["latencyMsTotal"] / queries, 2), "cached": len(self.cache),
                "records": len(self.manager.records), "suffix": self.manager.suffix, "upstreams": self.upstream_state,
                "rules": len(self.manager.rules), "denied": self.manager.metrics["denied"]}


def read_document(path) -> dict:
    return json.loads(path.read_text()) if path.is_file() and not path.is_symlink() else {}

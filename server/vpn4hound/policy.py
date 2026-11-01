"""Declarative per-device security policy evaluated in the VPN server's data path (peer -> network).

policy.json in the configuration home:
  {"default": "allow"|"drop", "groups": {"kids": ["phone"]},
   "rules": [{"id": "no-smb", "priority": 100, "action": "drop", "peers": ["@kids", "laptop"],
              "dst": ["10.0.0.0/8"], "proto": ["tcp", "udp", "icmp"], "ports": [[445, 445]],
              "state": "active"|"disabled"|"deleted", "terminate": false, "reason": "...", "author": "..."}]}

Compiled outside the hot path and swapped atomically; an invalid file never replaces the active policy. Highest
priority wins, ties break by rule id (deterministic). A field the packet does not provide (e.g. ports of a
fragment) counts as a match for drop rules and as a non-match for allow rules, so malformed packets cannot slip
past a block. New rules apply to new flows; flows already allowed keep flowing unless the dropping rule sets
"terminate". Deleted rules stay as tombstones (state "deleted") so their history and counters remain explainable.
No host firewall, iptables or SQL is involved; decisions are pure in-memory lookups.
"""
import collections
import hashlib
import ipaddress
import json
import re

from .tunnel.packet import parse_packet

ACTIONS, PROTOS, STATES = ("allow", "drop"), {"tcp": 6, "udp": 17, "icmp": 1, "icmpv6": 58}, ("active", "disabled", "deleted")
_ID = re.compile(r"[a-zA-Z0-9_.-]{1,64}\Z")
MAX_RULES, FLOW_TABLE = 1000, 65536


class Rule:
    __slots__ = ("id", "priority", "action", "peers", "dst", "proto", "ports", "terminate")


def _list(raw, key, limit=256):
    value = raw.get(key)
    if value is None:
        return None  # field not constrained
    if not isinstance(value, list) or not value or len(value) > limit:
        raise ValueError(f"{key} must be a non-empty list (max {limit}).")
    return value


def compile_policy(document: dict) -> "Policy":
    """Syntactic and semantic validation; raises ValueError naming the offending rule."""
    if not isinstance(document, dict) or document.keys() - {"default", "groups", "rules"}:
        raise ValueError("Policy accepts only default, groups and rules.")
    default = document.get("default", "allow")
    if default not in ACTIONS:
        raise ValueError("default must be allow or drop.")
    groups = document.get("groups", {})
    if not isinstance(groups, dict) or any(not _ID.fullmatch(str(k)) or not isinstance(v, list) or not all(isinstance(p, str) for p in v) for k, v in groups.items()):
        raise ValueError("groups maps a name to a list of peer names.")
    raw_rules = document.get("rules", [])
    if not isinstance(raw_rules, list) or len(raw_rules) > MAX_RULES:
        raise ValueError(f"rules must be a list of at most {MAX_RULES}.")
    seen, rules, tombstones = set(), [], []
    for raw in raw_rules:
        name = raw.get("id") if isinstance(raw, dict) else None
        try:
            if not isinstance(name, str) or not _ID.fullmatch(name) or name in seen:
                raise ValueError("id must be unique, 1-64 of [a-zA-Z0-9_.-]")
            seen.add(name)
            if raw.keys() - {"id", "priority", "action", "peers", "dst", "proto", "ports", "state", "terminate", "reason", "author"}:
                raise ValueError("unknown field")
            if raw.get("state", "active") not in STATES:
                raise ValueError("state must be active, disabled or deleted")
            if raw.get("state", "active") == "deleted":
                tombstones.append(name)
                continue
            rule = Rule()
            rule.id, rule.priority, rule.action = name, raw.get("priority", 0), raw.get("action")
            if type(rule.priority) is not int or not -10**6 <= rule.priority <= 10**6 or rule.action not in ACTIONS:
                raise ValueError("priority must be an integer and action allow or drop")
            peers = _list(raw, "peers")
            if peers is not None:
                expanded = set()
                for item in peers:
                    if not isinstance(item, str):
                        raise ValueError("peers are names or @group")
                    if item.startswith("@"):
                        if item[1:] not in groups:
                            raise ValueError(f"unknown group {item}")
                        expanded |= set(groups[item[1:]])
                    else:
                        expanded.add(item)
                peers = frozenset(expanded)
            dst = _list(raw, "dst")
            rule.dst = None if dst is None else tuple(ipaddress.ip_network(d) for d in dst)
            proto = _list(raw, "proto")
            if proto is not None and any(p not in PROTOS for p in proto):
                raise ValueError("proto must be tcp, udp, icmp or icmpv6")
            rule.proto = None if proto is None else frozenset(PROTOS[p] for p in proto)
            ports = _list(raw, "ports")
            if ports is not None and not all(isinstance(r, list) and len(r) == 2 and all(type(x) is int and 0 <= x <= 65535 for x in r) and r[0] <= r[1] for r in ports):
                raise ValueError("ports are [low, high] pairs within 0-65535")
            rule.ports = None if ports is None else tuple(tuple(r) for r in ports)
            rule.terminate = raw.get("terminate", False)
            if type(rule.terminate) is not bool:
                raise ValueError("terminate must be a boolean")
            rule.peers = peers
            if raw.get("state", "active") == "active":
                rules.append(rule)
        except (ValueError, TypeError, AttributeError) as exc:
            raise ValueError(f"Rule {name!r}: {exc}") from None
    rules.sort(key=lambda r: (-r.priority, r.id))
    version = hashlib.sha256(json.dumps(document, sort_keys=True).encode()).hexdigest()[:12]
    return Policy(version, default, tuple(rules), tuple(tombstones))


def _fields(packet: bytes):
    """(proto, dst address, dst port | None). Port is None for non-first fragments, short or other packets."""
    info = parse_packet(packet)
    if info is None:
        raise ValueError("malformed IP packet")
    proto, dst = info.protocol, info.dst
    port = None
    header = info.transport_offset
    if proto in (6, 17) and header is not None and len(packet) >= header + 4:
        port = int.from_bytes(packet[header + 2:header + 4], "big")
    src_port = int.from_bytes(packet[header:header + 2], "big") if port is not None else None
    return proto, dst, port, src_port


class Policy:
    def __init__(self, version, default, rules, tombstones=()):
        self.version, self.default, self.rules, self.tombstones = version, default, rules, tombstones
        self.counters = collections.Counter()

    def _match(self, rule, peer, proto, dst, port) -> bool:
        if rule.peers is not None and peer not in rule.peers:
            return False
        if rule.proto is not None and proto not in rule.proto:
            return False
        if rule.dst is not None and not any(dst in net for net in rule.dst):
            return False
        if rule.ports is not None:
            if port is None:
                return rule.action == "drop"  # unknown field: fail closed
            if not any(lo <= port <= hi for lo, hi in rule.ports):
                return False
        return True

    def evaluate(self, peer: str, proto: int, dst, port):
        """(action, rule id or "default", terminate)."""
        for rule in self.rules:
            if self._match(rule, peer, proto, dst, port):
                return rule.action, rule.id, rule.terminate
        return self.default, "default", False


class Enforcer:
    """Server-side holder: atomic policy swap plus an LRU of flows allowed earlier (existing flows survive)."""

    def __init__(self, policy: Policy | None = None):
        self.policy = policy or Policy("none", "allow", ())
        self.flows = collections.OrderedDict()
        self.error = None

    def swap(self, policy: Policy) -> None:
        self.policy, self.error = policy, None  # single reference assignment: the hot path sees old or new, never a mix

    def decide(self, peer: str, packet: bytes) -> tuple[bool, str]:
        policy = self.policy
        try:
            proto, dst, port, src_port = _fields(packet)
        except (IndexError, ValueError):
            policy.counters["malformed"] += 1
            return policy.default == "allow" and not any(r.action == "drop" for r in policy.rules), "malformed"
        action, rule_id, terminate = policy.evaluate(peer, proto, dst, port)
        flow = (peer, proto, dst, port, src_port)
        if action == "drop" and flow in self.flows and not terminate:
            self.flows.move_to_end(flow)
            policy.counters["existing-flow"] += 1
            return True, "existing-flow"
        policy.counters[rule_id] += 1
        if action == "allow":
            self.flows[flow] = True
            self.flows.move_to_end(flow)
            if len(self.flows) > FLOW_TABLE:
                self.flows.popitem(last=False)
            return True, rule_id
        self.flows.pop(flow, None)
        return False, rule_id

    def status(self) -> dict:
        return {"version": self.policy.version, "default": self.policy.default, "rules": len(self.policy.rules),
                "tombstones": len(self.policy.tombstones), "decisions": dict(self.policy.counters), "error": self.error}


def simulate(document: dict, rows, peer_by_ip: dict) -> dict:
    """Impact preview over historical packet rows (dicts with src_ip, dst_ip, dst_port, proto); read-only."""
    policy = compile_policy(document)
    impact = collections.Counter()
    for row in rows:
        peer = peer_by_ip.get(row.get("src_ip"))
        if peer is None:
            continue
        proto = PROTOS.get(str(row.get("proto", "")).lower())
        if proto is None:
            continue
        try:
            dst = ipaddress.ip_address(row.get("dst_ip"))
        except ValueError:
            continue
        port = row.get("dst_port") if proto in (6, 17) else None
        action, rule_id, _ = policy.evaluate(peer, proto, dst, port if type(port) is int else None)
        impact[f"{action}:{rule_id}"] += 1
    return {"version": policy.version, "impact": dict(impact), "evaluated": sum(impact.values())}

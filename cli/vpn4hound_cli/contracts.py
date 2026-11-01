"""Small, versioned control-plane envelopes shared with the VPN server.

The packet data plane stays binary and fast.  Control messages are bounded JSON
envelopes carried inside the authenticated session, so they can be deduplicated
and evolved without changing packet framing for old peers.
"""
from collections import OrderedDict
import json
import time
import uuid

SCHEMA = 1
MAX_ENVELOPE = 4096
CLOCK_SKEW = 120
TYPES = frozenset({
    "ClientHello", "ServerHello", "DeviceAuth", "SessionOpen", "FlowStats",
    "FlowClose", "PolicyVersion", "PolicyDecision", "Health", "Alert",
    "Ack", "Error",
})


class ContractError(ValueError):
    pass


def encode(kind: str, body: dict, seq: int, message_id: str | None = None,
           now: int | None = None) -> bytes:
    if kind not in TYPES:
        raise ContractError("unsupported control type")
    if not isinstance(body, dict) or type(seq) is not int or seq < 0:
        raise ContractError("invalid control envelope")
    envelope = {"schema": SCHEMA, "type": kind, "id": message_id or uuid.uuid4().hex,
                "seq": seq, "ts": int(time.time()) if now is None else int(now), "body": body}
    try:
        raw = json.dumps(envelope, ensure_ascii=False, separators=(",", ":"), sort_keys=True).encode()
    except (TypeError, ValueError) as exc:
        raise ContractError("control body is not JSON serializable") from exc
    if len(raw) > MAX_ENVELOPE:
        raise ContractError("control envelope is too large")
    return raw


def decode(raw: bytes, now: int | None = None) -> dict:
    if not isinstance(raw, bytes) or len(raw) > MAX_ENVELOPE:
        raise ContractError("control envelope is too large")
    try:
        value = json.loads(raw)
    except (UnicodeError, ValueError) as exc:
        raise ContractError("invalid control JSON") from exc
    if not isinstance(value, dict) or set(value) != {"schema", "type", "id", "seq", "ts", "body"}:
        raise ContractError("invalid control envelope fields")
    if value["schema"] != SCHEMA or value["type"] not in TYPES:
        raise ContractError("unsupported control envelope")
    if not isinstance(value["id"], str) or not 1 <= len(value["id"]) <= 64:
        raise ContractError("invalid control message id")
    if type(value["seq"]) is not int or value["seq"] < 0:
        raise ContractError("invalid control sequence")
    if type(value["ts"]) is not int:
        raise ContractError("invalid control timestamp")
    clock = int(time.time()) if now is None else int(now)
    if abs(clock - value["ts"]) > CLOCK_SKEW:
        raise ContractError("control timestamp outside tolerance")
    if not isinstance(value["body"], dict):
        raise ContractError("invalid control body")
    return value


class Inbox:
    """Bounded duplicate and stale-sequence filter for one control direction."""

    def __init__(self, max_ids: int = 256):
        self.max_ids = max_ids
        self.ids = OrderedDict()
        self.last_seq = -1

    def accept(self, envelope: dict) -> bool:
        message_id, seq = envelope["id"], envelope["seq"]
        if message_id in self.ids or seq <= self.last_seq:
            return False
        self.ids[message_id] = None
        self.ids.move_to_end(message_id)
        while len(self.ids) > self.max_ids:
            self.ids.popitem(last=False)
        self.last_seq = seq
        return True


class Pending:
    """Small bounded table for request IDs that have an expiry deadline."""

    def __init__(self, max_items: int = 64):
        self.max_items = max_items
        self.items = OrderedDict()

    def add(self, message_id: str, deadline: float) -> None:
        self.items[message_id] = float(deadline)
        self.items.move_to_end(message_id)
        while len(self.items) > self.max_items:
            self.items.popitem(last=False)

    def resolve(self, message_id: str) -> bool:
        return self.items.pop(message_id, None) is not None

    def expire(self, now: float | None = None) -> list[str]:
        now = time.monotonic() if now is None else now
        expired = [key for key, deadline in self.items.items() if deadline <= now]
        for key in expired:
            self.items.pop(key, None)
        return expired


def negotiate(local_versions, remote_versions, local_caps=(), remote_caps=()):
    """Return the highest common protocol version and capability intersection."""
    versions = sorted(set(local_versions) & set(remote_versions), reverse=True)
    if not versions:
        raise ContractError("no compatible control protocol")
    return versions[0], sorted(set(local_caps) & set(remote_caps))

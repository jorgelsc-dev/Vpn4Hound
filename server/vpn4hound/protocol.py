"""Versioned control-plane contracts shared by VPN client and server.

The existing encrypted transport remains responsible for authentication and
confidentiality. This module only defines bounded, self-describing messages
that can be carried inside an authenticated session.
"""
from __future__ import annotations

from collections import OrderedDict
from dataclasses import dataclass
from enum import Enum
import json
import re
import struct


SCHEMA_VERSION = 1
MAX_FRAME_BYTES = 16 * 1024 * 1024
MAX_ID_LENGTH = 128
MESSAGE_TYPES = frozenset({
    "ClientHello", "DeviceAuth", "SessionOpen", "FlowOpen", "FlowMetadataDelta", "PacketFrame",
    "FlowStats", "FlowClose", "PolicyVersion", "PolicyDecision", "Health", "Alert", "Ack", "Error",
})
_ID = re.compile(r"[A-Za-z0-9._:-]{1,128}\Z")


class SessionState(str, Enum):
    DISCONNECTED = "DISCONNECTED"
    AUTHENTICATING = "AUTHENTICATING"
    CONNECTED = "CONNECTED"
    DEGRADED = "DEGRADED"
    RECONNECTING = "RECONNECTING"
    STOPPED = "STOPPED"


class FlowState(str, Enum):
    NEW = "NEW"
    IDENTIFIED = "IDENTIFIED"
    POLICY_PENDING = "POLICY_PENDING"
    CONNECTING = "CONNECTING"
    ACTIVE = "ACTIVE"
    CLOSING = "CLOSING"
    CLOSED = "CLOSED"
    BLOCKED = "BLOCKED"
    ERROR = "ERROR"


_SESSION_TRANSITIONS = {
    SessionState.DISCONNECTED: {SessionState.AUTHENTICATING, SessionState.STOPPED},
    SessionState.AUTHENTICATING: {SessionState.CONNECTED, SessionState.DISCONNECTED, SessionState.STOPPED},
    SessionState.CONNECTED: {SessionState.DEGRADED, SessionState.RECONNECTING, SessionState.STOPPED},
    SessionState.DEGRADED: {SessionState.CONNECTED, SessionState.RECONNECTING, SessionState.STOPPED},
    SessionState.RECONNECTING: {SessionState.AUTHENTICATING, SessionState.DISCONNECTED, SessionState.STOPPED},
    SessionState.STOPPED: set(),
}
_FLOW_TRANSITIONS = {
    FlowState.NEW: {FlowState.IDENTIFIED, FlowState.POLICY_PENDING, FlowState.BLOCKED, FlowState.ERROR},
    FlowState.IDENTIFIED: {FlowState.POLICY_PENDING, FlowState.CONNECTING, FlowState.BLOCKED, FlowState.ERROR},
    FlowState.POLICY_PENDING: {FlowState.CONNECTING, FlowState.ACTIVE, FlowState.BLOCKED, FlowState.ERROR},
    FlowState.CONNECTING: {FlowState.ACTIVE, FlowState.CLOSING, FlowState.BLOCKED, FlowState.ERROR},
    FlowState.ACTIVE: {FlowState.CLOSING, FlowState.ERROR},
    FlowState.CLOSING: {FlowState.CLOSED, FlowState.ERROR},
    FlowState.CLOSED: set(),
    FlowState.BLOCKED: set(),
    FlowState.ERROR: set(),
}


def _id(value, field: str) -> str:
    if not isinstance(value, str) or len(value) > MAX_ID_LENGTH or not _ID.fullmatch(value):
        raise ValueError(f"{field} must be a bounded identifier")
    return value


@dataclass(frozen=True)
class Envelope:
    type: str
    device_id: str
    session_id: str
    message_id: str
    sequence: int
    timestamp: int
    flags: int = 0
    flow_id: str | None = None
    payload: dict | list | str | int | float | bool | None = None
    schema_version: int = SCHEMA_VERSION

    def validate(self) -> "Envelope":
        if self.schema_version != SCHEMA_VERSION:
            raise ValueError(f"unsupported schema_version: {self.schema_version}")
        if self.type not in MESSAGE_TYPES:
            raise ValueError("unknown message type")
        _id(self.device_id, "device_id")
        _id(self.session_id, "session_id")
        _id(self.message_id, "message_id")
        if self.flow_id is not None:
            _id(self.flow_id, "flow_id")
        if type(self.sequence) is not int or not 0 <= self.sequence < 2**63:
            raise ValueError("sequence must be an unsigned bounded integer")
        if type(self.timestamp) is not int or not 0 < self.timestamp < 2**63:
            raise ValueError("timestamp must be UTC epoch nanoseconds")
        if type(self.flags) is not int or not 0 <= self.flags < 2**32:
            raise ValueError("flags must be an unsigned 32-bit integer")
        encoded = json.dumps(self.payload, ensure_ascii=False, separators=(",", ":"), allow_nan=False).encode()
        if len(encoded) > MAX_FRAME_BYTES:
            raise ValueError("payload exceeds frame budget")
        return self

    def as_dict(self) -> dict:
        self.validate()
        return {"schema_version": self.schema_version, "type": self.type, "device_id": self.device_id,
                "session_id": self.session_id, "flow_id": self.flow_id, "message_id": self.message_id,
                "sequence": self.sequence, "timestamp": self.timestamp, "flags": self.flags,
                "payload": self.payload}

    def encode(self) -> bytes:
        body = json.dumps(self.as_dict(), ensure_ascii=False, separators=(",", ":"), allow_nan=False).encode()
        if len(body) > MAX_FRAME_BYTES:
            raise ValueError("frame exceeds maximum size")
        return struct.pack(">I", len(body)) + body

    @classmethod
    def from_dict(cls, raw: dict) -> "Envelope":
        if not isinstance(raw, dict) or raw.keys() - {"schema_version", "type", "device_id", "session_id", "flow_id", "message_id", "sequence", "timestamp", "flags", "payload"}:
            raise ValueError("message has unknown fields")
        return cls(**{key: raw.get(key) for key in ("type", "device_id", "session_id", "message_id", "sequence", "timestamp", "flags", "flow_id", "payload", "schema_version")}).validate()


def decode_frame(frame: bytes) -> Envelope:
    if not isinstance(frame, (bytes, bytearray)) or len(frame) < 4:
        raise ValueError("truncated frame header")
    length = struct.unpack(">I", frame[:4])[0]
    if length > MAX_FRAME_BYTES or len(frame) != length + 4:
        raise ValueError("invalid frame length")
    try:
        raw = json.loads(bytes(frame[4:]).decode("utf-8"))
    except (UnicodeDecodeError, json.JSONDecodeError) as exc:
        raise ValueError("invalid JSON frame") from exc
    return Envelope.from_dict(raw)


class Deduplicator:
    """Bounded message-ID cache for idempotent control messages."""

    def __init__(self, capacity: int = 4096):
        if type(capacity) is not int or not 1 <= capacity <= 1_000_000:
            raise ValueError("capacity must be between 1 and 1000000")
        self.capacity = capacity
        self._seen: OrderedDict[tuple[str, str, str], None] = OrderedDict()

    def first(self, message: Envelope) -> bool:
        message.validate()
        key = (message.device_id, message.session_id, message.message_id)
        if key in self._seen:
            self._seen.move_to_end(key)
            return False
        self._seen[key] = None
        if len(self._seen) > self.capacity:
            self._seen.popitem(last=False)
        return True


def transition(state: SessionState | FlowState | str, target: SessionState | FlowState | str):
    """Validate a state transition; repeating the same state is idempotent."""
    current = state if isinstance(state, (SessionState, FlowState)) else None
    if current is None:
        try:
            current = SessionState(state)
        except ValueError:
            current = FlowState(state)
    target_enum = type(current)(target)
    table = _SESSION_TRANSITIONS if isinstance(current, SessionState) else _FLOW_TRANSITIONS
    if target_enum != current and target_enum not in table[current]:
        raise ValueError(f"invalid {type(current).__name__} transition: {current} -> {target_enum}")
    return target_enum


__all__ = ["Envelope", "SessionState", "FlowState", "Deduplicator", "decode_frame", "transition",
           "MAX_FRAME_BYTES", "MESSAGE_TYPES", "SCHEMA_VERSION"]

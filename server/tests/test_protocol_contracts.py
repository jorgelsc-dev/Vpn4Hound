import time

import pytest

from vpn4hound.protocol import Deduplicator, Envelope, FlowState, SessionState, decode_frame, transition


def message(**overrides):
    values = {"type": "Health", "device_id": "device-1", "session_id": "session-1", "message_id": "m-1",
              "sequence": 1, "timestamp": time.time_ns(), "payload": {"ok": True}}
    values.update(overrides)
    return Envelope(**values)


def test_round_trip_has_versioned_bounded_frame():
    original = message(flow_id="flow-1", flags=2)
    decoded = decode_frame(original.encode())
    assert decoded == original and decoded.schema_version == 1


@pytest.mark.parametrize("bad", [
    {"type": "Unknown"}, {"sequence": -1}, {"timestamp": 0}, {"device_id": "bad space"},
])
def test_invalid_envelopes_are_rejected(bad):
    with pytest.raises(ValueError):
        message(**bad).encode()


def test_frame_length_and_unknown_fields_are_rejected():
    encoded = message().encode()
    with pytest.raises(ValueError):
        decode_frame(encoded + b"x")
    with pytest.raises(ValueError):
        Envelope.from_dict({**message().as_dict(), "unexpected": True})


def test_control_message_ids_are_idempotent_and_bounded():
    dedupe = Deduplicator(capacity=1)
    first = message()
    assert dedupe.first(first) and not dedupe.first(first)
    assert dedupe.first(message(message_id="m-2"))
    assert dedupe.first(first)  # oldest entry was evicted


def test_session_and_flow_state_transitions_are_explicit():
    assert transition(SessionState.DISCONNECTED, SessionState.AUTHENTICATING) == SessionState.AUTHENTICATING
    assert transition(SessionState.AUTHENTICATING, SessionState.AUTHENTICATING) == SessionState.AUTHENTICATING
    assert transition(FlowState.NEW, FlowState.POLICY_PENDING) == FlowState.POLICY_PENDING
    with pytest.raises(ValueError):
        transition(SessionState.DISCONNECTED, SessionState.CONNECTED)
    with pytest.raises(ValueError):
        transition(FlowState.CLOSED, FlowState.ACTIVE)

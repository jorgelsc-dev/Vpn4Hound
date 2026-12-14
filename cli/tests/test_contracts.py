import pytest

from vpn4hound_cli import contracts, crypto


def test_envelope_is_bounded_versioned_and_deduplicated():
    raw = contracts.encode("Health", {"status": "connected"}, 0, message_id="m1", now=100)
    value = contracts.decode(raw, now=100)
    inbox = contracts.Inbox()
    assert value["schema"] == 1 and inbox.accept(value) and not inbox.accept(value)


def test_envelope_rejects_stale_clock_unknown_type_and_large_body():
    with pytest.raises(contracts.ContractError, match="timestamp"):
        contracts.decode(contracts.encode("Ack", {}, 0, now=100), now=221)
    with pytest.raises(contracts.ContractError, match="unsupported"):
        contracts.encode("Unknown", {}, 0)
    with pytest.raises(contracts.ContractError, match="too large"):
        contracts.encode("Alert", {"data": "x" * 5000}, 0)


def test_control_frame_uses_the_same_authenticated_session_and_type():
    server_private, server_public = crypto.generate_keypair()
    client_private, client_public = crypto.generate_keypair()
    initiator = crypto.Initiator(crypto.unb64(client_private), crypto.unb64(server_public))
    reply, server, *_ = crypto.respond(crypto.unb64(server_private), initiator.create(),
                                       {crypto.unb64(client_public): 0})
    client = initiator.consume(reply)
    payload = contracts.encode("Health", {"ok": True}, 0)
    kind, decoded = server.decrypt_frame(client.encrypt(payload, crypto.MSG_CTRL))
    assert kind == crypto.MSG_CTRL and contracts.decode(decoded)["body"] == {"ok": True}

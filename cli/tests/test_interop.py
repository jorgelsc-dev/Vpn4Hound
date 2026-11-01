"""Optional cross-repository protocol check; neither package depends on the other."""
import importlib.util
from pathlib import Path

import pytest

from vpn4hound_cli import crypto


def test_wire_interoperability_with_sibling_server():
    source = Path(__file__).resolve().parents[2] / "Vpn4houndServer/vpn4hound/tunnel/crypto.py"
    if not source.is_file():
        pytest.skip("Sibling server is optional for standalone client tests")
    spec = importlib.util.spec_from_file_location("server_wire_reference", source)
    server = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(server)
    server_private, server_public = server.generate_keypair()
    private, public = crypto.generate_keypair()
    initiator = crypto.Initiator(crypto.unb64(private), crypto.unb64(server_public))
    reply, server_session, *_ = server.respond(server.unb64(server_private), initiator.create(), {server.unb64(public): 0})
    client_session = initiator.consume(reply)
    assert server_session.decrypt(client_session.encrypt(b"client to server")) == b"client to server"
    assert client_session.decrypt(server_session.encrypt(b"server to client")) == b"server to client"

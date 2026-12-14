"""Acceptance guarantees that need no privileges (#18). See docs/acceptance.md for the full matrix."""
import ast
import os
from pathlib import Path

from vpn4hound_cli import client, crypto

PACKAGE = Path(__file__).resolve().parents[1] / "vpn4hound_cli"


def connected_peer():
    server_private, server_public = crypto.generate_keypair()
    private, public = crypto.generate_keypair()
    sent = []

    class Socket:
        def send(self, message):
            sent.append(message)

    peer = client.Client({"private_key": private, "server_public_key": server_public}, 123, Socket())
    peer.start_handshake()
    reply, session, *_ = crypto.respond(crypto.unb64(server_private), sent[-1], {crypto.unb64(public): 0})
    peer.on_udp(reply)
    return peer, session


def test_malformed_and_replayed_datagrams_are_dropped_without_crashing(monkeypatch):
    peer, server = connected_peer()
    written = []
    monkeypatch.setattr(client.os, "write", lambda _fd, packet: written.append(packet))
    good = server.encrypt(b"\x45" + bytes(27))
    garbage = [b"", b"\x00", b"\xff" * 64, bytes([crypto.MSG_DATA]), bytes([crypto.MSG_DATA]) + os.urandom(40),
               good[:-1], good[:5] + b"\x00" * 8 + good[13:], bytes([crypto.MSG_RESP]) + os.urandom(91)]
    for datagram in garbage:
        peer.on_udp(datagram)
    peer.on_udp(good)
    peer.on_udp(good)  # replay
    assert written == [b"\x45" + bytes(27)] and peer.state == "connected"
    assert peer.metrics["drop_decrypt"] >= 4 and peer.metrics["rx_packets"] == 1


def _calls(tree):
    for node in ast.walk(tree):
        if isinstance(node, ast.Call):
            name = node.func.attr if isinstance(node.func, ast.Attribute) else getattr(node.func, "id", "")
            yield name, node


def test_no_shell_firewall_or_permanent_dns_changes_in_the_code():
    for path in PACKAGE.glob("*.py"):
        source = path.read_text()
        assert not any(word in source for word in ("iptables", "nft ", "os.system", "shell=True", "Popen")), path.name
        for name, node in _calls(ast.parse(source)):
            if name == "open" and node.args and isinstance(node.args[0], ast.Constant):
                assert "resolv.conf" not in str(node.args[0].value) or path.name == "browser_client.py", path.name
            if name == "run" and path.name == "updates.py":  # package management only, never network config
                command = node.args[0]
                assert isinstance(command, ast.List) and isinstance(command.elts[0], ast.Constant) \
                    and command.elts[0].value in ("dpkg-deb", "apt-get"), f"updates.py:{node.lineno}"
            elif name == "run" and path.name != "tun.py":
                raise AssertionError(f"subprocess in {path.name}")
            if name == "sh":  # tun.sh is reserved for resolvectl (systemd-resolved is D-Bus only)
                assert isinstance(node.args[0], ast.Constant) and node.args[0].value == "resolvectl", f"{path.name}:{node.lineno}"


def test_resolv_conf_is_only_read():
    source = (PACKAGE / "browser_client.py").read_text()
    assert 'Path("/etc/resolv.conf").read_text()' in source
    assert "write_text" not in source and "resolv.conf\", \"w" not in source

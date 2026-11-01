"""Bounded, non-blocking telemetry (#16)."""
import json
import logging
import threading
import time

from vpn4hound_cli import client, crypto, telemetry


def test_stalled_consumer_never_blocks_and_drops_are_counted():
    gate = threading.Event()
    events = telemetry.Telemetry(write=lambda _line: gate.wait(), maxsize=16)
    started = time.perf_counter()
    for index in range(5000):
        events.emit("HEALTH", {"n": index})
    assert time.perf_counter() - started < 0.5
    assert events.queue.qsize() <= 16 and events.dropped["HEALTH"] >= 5000 - 17
    gate.set()
    events.close()


def test_events_are_versioned_redacted_and_flushed_in_order():
    lines = []
    events = telemetry.Telemetry(write=lines.append)
    events.emit("STATE", {"status": "connected", "private_key": "AAAA", "nested": {"Authorization": "x", "ok": 1}}, critical=True)
    events.emit("HEALTH", {"metrics": {"tx_bytes": 5}, "cmdline": "python -m x --token y"})
    events.close()
    assert [line.split(" ", 1)[0] for line in lines] == ["VPN4HOUND_CLIENT_STATE", "VPN4HOUND_CLIENT_HEALTH"]
    state, health = (json.loads(line.split(" ", 1)[1]) for line in lines)
    assert state == {"schema": telemetry.SCHEMA, "status": "connected", "private_key": "[redacted]", "nested": {"Authorization": "[redacted]", "ok": 1}}
    assert health["cmdline"] == "[redacted]" and health["metrics"] == {"tx_bytes": 5}
    assert "AAAA" not in "".join(lines) and "--token" not in "".join(lines)


def test_broken_consumer_is_counted_not_raised():
    def broken(_line):
        raise BrokenPipeError

    events = telemetry.Telemetry(write=broken)
    events.emit("HEALTH", {})
    events.close()
    assert events.dropped["write_error"] == 1


def test_forwarding_continues_with_a_dead_telemetry_consumer():
    server_private, server_public = crypto.generate_keypair()
    private, public = crypto.generate_keypair()
    sent = []

    class Socket:
        def send(self, message):
            sent.append(message)

    events = telemetry.Telemetry(write=lambda _line: threading.Event().wait(), maxsize=4)
    peer = client.Client({"private_key": private, "server_public_key": server_public}, 123, Socket(),
                         lambda status, details: events.emit("STATE", {"status": status, **details}, critical=True),
                         lambda health: events.emit("HEALTH", health))
    peer.start_handshake()
    reply = crypto.respond(crypto.unb64(server_private), sent[-1], {crypto.unb64(public): 0})[0]
    peer.on_udp(reply)
    started = time.perf_counter()
    for _ in range(2000):
        peer.on_tun(bytes(1200))
        peer.on_health(peer.health())
    assert peer.metrics["tx_packets"] == 2000 and peer.metrics["tx_bytes"] == 2400000
    assert time.perf_counter() - started < 5 and events.dropped["HEALTH"] > 0


def test_logging_goes_through_a_bounded_queue(monkeypatch):
    root = logging.getLogger()
    saved = root.handlers[:], root.level
    try:
        listener = telemetry.install_logging(logging.INFO, maxsize=2)
        listener.stop()  # nothing drains now: the queue fills
        before = telemetry.dropped_logs()
        for _ in range(10):
            logging.getLogger("vpn4hound.test").info("event")
        assert telemetry.dropped_logs() - before == 8
    finally:
        root.handlers[:], level = saved
        root.setLevel(level)

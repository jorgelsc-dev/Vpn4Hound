"""Session state machine, backoff, health and crash repair (#15). Simulated clock; no network."""
import errno
import json
import os

import pytest

from vpn4hound_cli import client, crypto


class Clock:
    def __init__(self):
        self.now = 1000.0

    def __call__(self):
        return self.now


class Socket:
    def __init__(self):
        self.sent, self.error = [], None

    def send(self, message):
        if self.error:
            raise self.error
        self.sent.append(message)


@pytest.fixture
def peer(monkeypatch):
    server_private, server_public = crypto.generate_keypair()
    private, public = crypto.generate_keypair()
    clock, states, health = Clock(), [], []
    monkeypatch.setattr(client.time, "monotonic", clock)
    monkeypatch.setattr(client.random, "uniform", lambda *_args: 1.0)  # jitter off for exact schedules
    sock = Socket()
    instance = client.Client({"private_key": private, "server_public_key": server_public}, 123, sock,
                             lambda status, details: states.append((status, details)), health.append)
    instance.server = (crypto.unb64(server_private), {crypto.unb64(public): 0})
    instance.clock, instance.states, instance.health_log, instance.fake = clock, states, health, sock
    return instance


def answer(peer, message=None):
    return crypto.respond(peer.server[0], message or peer.fake.sent[-1], peer.server[1])[0]


def run_for(peer, seconds):
    for _ in range(int(seconds * 10)):
        peer.clock.now += 0.1
        peer.tick()


def test_backoff_is_1_2_4_8_16_then_degraded_and_capped(peer):
    peer._set("authenticating")
    times = []
    for _ in range(600):  # 60 s without any server
        before = len(peer.fake.sent)
        peer.tick()
        if len(peer.fake.sent) > before:
            times.append(round(peer.clock.now - 1000.0, 1))
        peer.clock.now += 0.1
    assert [round(b - a) for a, b in zip(times, times[1:])][:6] == [1, 2, 4, 8, 16, 16]
    statuses = [status for status, _ in peer.states]
    assert statuses == ["authenticating", "degraded"]  # no storm: one event, not one per attempt
    assert peer.states[-1][1]["attempt"] == 6 and "5 attempts" in peer.states[-1][1]["reason"]


def test_connect_resets_backoff_and_rekey_is_silent(peer):
    peer.tick()
    peer.on_udp(answer(peer))
    assert [status for status, _ in peer.states] == ["connected"] and peer.attempt == 0
    peer.last_rx = peer.clock.now + client.REKEY  # keep the session alive across the rekey
    peer.clock.now += client.REKEY + 0.1
    peer.tick()
    peer.on_udp(answer(peer))
    assert [status for status, _ in peer.states] == ["connected"]  # idempotent: rekey emits nothing


def test_late_response_from_an_older_attempt_is_ignored(peer):
    peer.tick()
    stale = peer.fake.sent[-1]
    run_for(peer, 1.1)  # second attempt replaces the pending handshake
    assert len(peer.fake.sent) == 2
    peer.on_udp(answer(peer, stale))
    assert peer.session is None and peer.states == []
    peer.on_udp(answer(peer))
    assert peer.session is not None


def test_link_loss_reconnects_without_releasing_routes(peer):
    peer.tick()
    peer.on_udp(answer(peer))
    peer.clock.now += client.DEAD + 1
    peer.tick()
    status, details = peer.states[-1]
    assert status == "reconnecting" and details["nextRetry"] == 0 and "no data" in details["reason"]
    assert peer.attempt == 1  # first retry goes out immediately
    peer.on_udp(answer(peer))
    assert peer.states[-1][0] == "connected"


def test_network_down_during_handshake_does_not_crash(peer):
    peer.fake.error = OSError(errno.ENETUNREACH, "Network is unreachable")
    peer._set("authenticating")
    run_for(peer, 4)
    assert peer.attempt == 3 and peer.reason == "Network is unreachable"
    peer.fake.error = None
    run_for(peer, 4.1)
    peer.on_udp(answer(peer))
    assert peer.state == "connected" and peer.reason == ""


def test_health_every_5_seconds_without_secrets(peer):
    run_for(peer, 15)
    assert len(peer.health_log) == 3
    report = peer.health_log[-1]
    assert report.keys() == {"status", "attempt", "reason", "nextRetry", "lastRxAge", "sinceHandshake", "metrics"}
    assert report["metrics"]["handshakes"] == 4  # t=0,1,3,7 s and report["metrics"]["tx_packets"] == 0
    assert "private" not in json.dumps(report).lower()


def test_loop_reports_stopped(peer, monkeypatch):
    class Selector:
        def register(self, *_args):
            pass

        def select(self, _timeout):
            return []

    monkeypatch.setattr(client.selectors, "DefaultSelector", Selector)
    calls = iter([False, True])
    peer.loop(lambda: next(calls))
    assert [status for status, _ in peer.states] == ["authenticating", "stopped"]


@pytest.fixture
def journal(tmp_path, monkeypatch):
    path = tmp_path / "run" / "undo.json"
    monkeypatch.setattr(client, "JOURNAL", path)
    calls = []
    monkeypatch.setattr(client.tun, "sh", lambda *args, **_kwargs: calls.append(args) or "")
    return path, calls


def test_orphans_of_a_dead_run_are_removed_and_foreign_commands_ignored(journal, monkeypatch):
    path, calls = journal
    path.parent.mkdir()
    undo = [{"kind": "rule", "family": 6, "priority": 1},
            {"kind": "route", "table": 51820, "dev": "vpn4h1"},
            {"kind": "dns", "iface": "vpn4h1"},
            ["rm", "-rf", "/"], {"kind": "route", "table": 254, "dev": "eth0"},
            {"kind": "rule", "family": 4, "priority": 32766, "table": 254}, {"kind": "dns", "iface": "x", "extra": 1}]
    removed = []
    monkeypatch.setattr(client.netlink, "apply", lambda spec, add: removed.append((add, spec)))
    path.write_text(json.dumps({"pid": 2 ** 22 + 7, "undo": undo}))
    client._repair_orphans()
    assert removed == [(False, undo[1]), (False, undo[0])]
    assert calls == [("resolvectl", "revert", "vpn4h1")]
    assert not path.exists()


def test_live_instance_blocks_start(journal):
    path, calls = journal
    path.parent.mkdir()
    path.write_text(json.dumps({"pid": os.getpid(), "undo": []}))
    with pytest.MonkeyPatch.context() as patch:
        patch.setattr(client, "Path", lambda value: type(path)(path.parent / "cmdline") if "proc" in str(value) else type(path)(value))
        (path.parent / "cmdline").write_bytes(b"python\0-m\0vpn4hound_cli.cli\0")
        with pytest.raises(ValueError, match="active"):
            client._repair_orphans()
    assert calls == [] and path.exists()


def test_corrupt_journal_is_reported_not_replayed(journal):
    path, calls = journal
    path.parent.mkdir()
    path.write_text("{not json")
    with pytest.raises(ValueError, match="Unreadable cleanup journal"):
        client._repair_orphans()
    assert calls == []


def test_journal_is_private_and_lists_the_pending_inverse(journal):
    path, _calls = journal
    client._journal([["ip", "-4", "rule", "del", "pref", "2", "iif", "lo", "lookup", "51820"]])
    assert path.stat().st_mode & 0o777 == 0o600 and path.parent.stat().st_mode & 0o777 == 0o700
    assert json.loads(path.read_text())["pid"] == os.getpid()

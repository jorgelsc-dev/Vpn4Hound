"""Gateway degradation: saturation and hostile input are counted, never crash, never bypass policy."""
import json
import os
import subprocess
import sys
from pathlib import Path

from test_server_logic import setup, ip_packet
from vpn4hound.tunnel import config

ROOT = Path(__file__).resolve().parents[1]


def send(srv, cli, cli_sock, pkt):
    cli.on_tun(pkt)
    srv.on_udp(cli_sock.out[-1][0], ("1.2.3.4", 5555))


def test_full_tun_queue_drops_are_counted_and_forwarding_resumes(tmp_path, monkeypatch):
    srv, cli, _s, cli_sock, r = setup(tmp_path, monkeypatch)
    os.set_blocking(srv.tun_fd, False)
    sent = 0
    while not srv.traffic["tunWriteDropped"]:
        send(srv, cli, cli_sock, ip_packet("10.77.0.2", "8.8.8.8", b"x" * 1000))
        sent += 1
        assert sent < 10000
    os.set_blocking(r, False)
    while True:
        try:
            os.read(r, 65536)
        except BlockingIOError:
            break
    before = srv.peers[next(iter(srv.peers))].rx
    send(srv, cli, cli_sock, ip_packet("10.77.0.2", "8.8.8.8"))
    assert srv.peers[next(iter(srv.peers))].rx > before and srv.status()["traffic"]["tunWriteDropped"] >= 1


def test_saturated_mirror_never_blocks_the_tunnel(tmp_path, monkeypatch):
    srv, cli, _s, cli_sock, r = setup(tmp_path, monkeypatch)
    mirror_r, mirror_w = os.pipe()
    os.set_blocking(mirror_w, False)
    srv.mirror_fd = mirror_w
    for _ in range(200):
        send(srv, cli, cli_sock, ip_packet("10.77.0.2", "8.8.8.8", b"y" * 1400))
        os.read(r, 65536)  # the TUN keeps draining: only the mirror is saturated
    assert srv.traffic["mirrorDropped"] > 0 and srv.traffic["mirrorWritten"] > 0
    assert srv.peers[next(iter(srv.peers))].rx == 200 * (20 + 1400)
    os.close(mirror_r)
    os.close(mirror_w)


def test_replayed_truncated_and_bitflipped_frames_are_rejected(tmp_path, monkeypatch):
    srv, cli, _s, cli_sock, r = setup(tmp_path, monkeypatch)
    cli.on_tun(ip_packet("10.77.0.2", "8.8.8.8"))
    frame = cli_sock.out[-1][0]
    srv.on_udp(frame, ("1.2.3.4", 5555))
    assert os.read(r, 100)
    srv.on_udp(frame, ("1.2.3.4", 5555))  # replay
    srv.on_udp(frame[:-3], ("1.2.3.4", 5555))  # truncated
    srv.on_udp(frame[:-1] + bytes([frame[-1] ^ 1]), ("1.2.3.4", 5555))  # tampered tag
    srv.on_udp(frame[:3], ("1.2.3.4", 5555))  # shorter than a header
    assert srv.traffic["decryptRejected"] == 3
    os.set_blocking(r, False)
    try:
        assert os.read(r, 100) == b""
    except BlockingIOError:
        pass


def test_revoked_credential_cannot_handshake_again(tmp_path, monkeypatch):
    srv, cli, srv_sock, cli_sock, _r = setup(tmp_path, monkeypatch)
    cfg = config.load()
    cfg["peers"][0]["revoked"] = True
    srv.reload_peers(cfg)
    cli.start_handshake()
    replies = len(srv_sock.out)
    srv.on_udp(cli_sock.out[-1][0], ("1.2.3.4", 5555))
    assert len(srv_sock.out) == replies and srv.traffic["handshakesRejected"] >= 1


def test_policy_drop_holds_under_load_and_is_accounted(tmp_path, monkeypatch):
    srv, cli, _s, cli_sock, r = setup(tmp_path, monkeypatch)
    (config.home() / "policy.json").write_text(json.dumps({"rules": [{"id": "block", "action": "drop", "peers": ["phone"], "dst": ["8.8.8.0/24"]}]}))
    srv.load_policy()
    for _ in range(500):
        send(srv, cli, cli_sock, ip_packet("10.77.0.2", "8.8.8.8"))
    os.set_blocking(r, False)
    try:
        assert os.read(r, 100) == b""
    except BlockingIOError:
        pass
    assert srv.traffic["policyDropped"] == 500


def test_benchmark_reports_percentiles_and_no_drops_on_an_unsaturated_path():
    result = subprocess.run([sys.executable, str(ROOT / "scripts" / "bench_gateway.py"), "--packets", "300"],
                            capture_output=True, text=True, timeout=60, env={**os.environ})
    assert result.returncode == 0, result.stderr
    report = json.loads(result.stdout)
    assert report["forwarded"] == 300 and not any(report["drops"].values())
    assert 0 < report["latencyUs"]["p50"] <= report["latencyUs"]["p95"] <= report["latencyUs"]["p99"]

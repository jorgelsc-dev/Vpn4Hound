"""Opt-in integration tests: real TUN, ip rules/routes, crypto handshake and SOCKS listener.

Run with scripts/run_integration.sh. The client runs as a subprocess against a minimal
in-test server, inside an ephemeral user+network namespace, so the host's routes, DNS and
services are never touched. `resolvectl` is replaced by a logging stub on purpose: its D-Bus
call would escape the namespace and reach the host's systemd-resolved.
"""
import errno
import json
import os
import selectors
import signal
import socket
import struct
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

import pytest

from vpn4hound_cli import crypto, netlink, tun

ROOT = Path(__file__).resolve().parents[1]


def _isolated():
    # Refuse to run against the real host: need a non-initial user namespace and a netns holding only lo.
    initial = Path("/proc/self/uid_map").read_text().split() == ["0", "0", "4294967295"]
    return os.geteuid() == 0 and not initial and [name for _, name in socket.if_nameindex()] == ["lo"]


pytestmark = pytest.mark.skipif(
    os.environ.get("VPN4HOUND_INTEGRATION") != "1" or not _isolated(),
    reason="opt-in: run scripts/run_integration.sh (needs a fresh user+network namespace)",
)

# Short DEAD/KEEPALIVE so link-loss tests take seconds instead of minutes.
WRAPPER = """
import os, sys
from pathlib import Path
from vpn4hound_cli import client, cli
client.DEAD = float(sys.argv.pop(1))
client.JOURNAL = Path(os.environ["VPN4HOUND_TEST_JOURNAL"])  # /run here would be the host's
cli.main(sys.argv[1:])
"""


class Server:
    """Real handshake and crypto. Echoes UDP with swapped endpoints, or bridges to a TUN."""

    def __init__(self, client_public, tun_fd=None):
        self.private, self.public = crypto.generate_keypair()
        self.peers = {crypto.unb64(client_public): 0}
        self.tun_fd, self.session, self.addr = tun_fd, None, None
        self.muted, self.stopped = threading.Event(), threading.Event()
        self.sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        self.sock.bind(("127.0.0.1", 0))
        self.sock.setblocking(False)
        self.port = self.sock.getsockname()[1]
        self.thread = threading.Thread(target=self.run, daemon=True)
        self.thread.start()

    def run(self):
        selector = selectors.DefaultSelector()
        selector.register(self.sock, selectors.EVENT_READ, "udp")
        if self.tun_fd is not None:
            selector.register(self.tun_fd, selectors.EVENT_READ, "tun")
        last = time.monotonic()
        while not self.stopped.is_set():
            for key, _ in selector.select(0.2):
                try:
                    if key.data == "udp":
                        self.on_udp(*self.sock.recvfrom(65535))
                    else:
                        self.send(os.read(self.tun_fd, 65535))
                except (BlockingIOError, crypto.HandshakeError):
                    pass
            if time.monotonic() - last >= 1:
                self.send(b"")  # keepalive, as a real server does
                last = time.monotonic()

    def on_udp(self, data, addr):
        if self.muted.is_set() or not data:
            return
        if data[0] == crypto.MSG_INIT:
            reply, session, peer, timestamp = crypto.respond(crypto.unb64(self.private), data, self.peers)
            self.peers[peer], self.session, self.addr = timestamp, session, addr
            self.sock.sendto(reply, addr)
        elif data[0] == crypto.MSG_DATA and self.session:
            packet = self.session.decrypt(data)
            if packet and self.tun_fd is not None:
                os.write(self.tun_fd, packet)
            elif packet and packet[9] == 17:
                ihl = (packet[0] & 15) * 4  # swapping addresses and ports keeps IP and UDP checksums valid
                self.send(packet[:12] + packet[16:20] + packet[12:16] + packet[20:ihl]
                          + packet[ihl + 2:ihl + 4] + packet[ihl:ihl + 2] + packet[ihl + 4:])

    def send(self, plaintext):
        if self.session and not self.muted.is_set():
            self.sock.sendto(self.session.encrypt(plaintext), self.addr)

    def close(self):
        self.stopped.set()
        self.thread.join(2)
        self.sock.close()


class Run:
    def __init__(self, args, env, stdin):
        self.states = []
        self.stderr_file = tempfile.TemporaryFile()
        self.proc = subprocess.Popen([sys.executable, "-c", WRAPPER, *args], cwd=ROOT, env=env, text=True,
                                     stdin=subprocess.PIPE if stdin else subprocess.DEVNULL,
                                     stdout=subprocess.PIPE, stderr=self.stderr_file)
        threading.Thread(target=self.read, daemon=True).start()

    def read(self):
        for line in self.proc.stdout:
            if line.startswith("VPN4HOUND_CLIENT_STATE "):
                self.states.append(json.loads(line.split(" ", 1)[1]))

    def stderr(self):
        self.stderr_file.seek(0)
        return self.stderr_file.read().decode(errors="replace")

    def wait(self, status, count=1, timeout=20):
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            found = [state for state in self.states if state["status"] == status]
            if len(found) >= count:
                return found[-1]
            time.sleep(0.1)
        raise AssertionError(f"no {status!r} x{count}; states={self.states}; stderr={self.stderr()}")

    def stop(self):
        if self.proc.stdin:
            self.proc.stdin.close()
        else:
            self.proc.send_signal(signal.SIGTERM)
        return self.proc.wait(15)


class Lab:
    def __init__(self, directory):
        self.directory, self.runs, self.closers = directory, [], []
        self.private, self.public = crypto.generate_keypair()
        self.stub_log = directory / "resolvectl.log"
        stub = directory / "bin" / "resolvectl"
        stub.parent.mkdir()
        stub.write_text(f'#!/bin/sh\necho "$@" >> {self.stub_log}\n')
        stub.chmod(0o755)
        # PATH holds only the resolvectl stub: the client must not need iproute2 or any other tool.
        self.env = {**os.environ, "PATH": str(stub.parent), "PYTHONPATH": str(ROOT)}
        self.env.pop("SUDO_UID", None)
        self.journal = directory / "run" / "undo.json"
        self.env["VPN4HOUND_TEST_JOURNAL"] = str(self.journal)

    def serve(self, tun_fd=None):
        self.server = Server(self.public, tun_fd)
        self.closers.append(self.server.close)
        return self.server

    def run(self, *flags, dead=180, **profile):
        value = {"server": f"127.0.0.1:{self.server.port}", "server_public_key": self.server.public,
                 "private_key": self.private, "address": "10.77.0.2/24", "mtu": 1380, "iface": "vpn4h1", **profile}
        path = self.directory / "peer.json"
        path.write_text(json.dumps(value))
        path.chmod(0o600)
        run = Run([str(dead), str(path), *flags], self.env, stdin="--socks" in flags)
        self.runs.append(run)
        return run

    def close(self):
        for run in self.runs:
            if run.proc.poll() is None:
                try:
                    run.stop()  # graceful, so every test also checks that cleanup left nothing behind
                except subprocess.TimeoutExpired:
                    run.proc.kill()
                    run.proc.wait()
        for closer in reversed(self.closers):
            closer()


@pytest.fixture
def lab(tmp_path):
    tun.sh("ip", "link", "set", "lo", "up")
    lab = Lab(tmp_path)
    yield lab
    lab.close()
    assert "51820" not in rules() and "prohibit" not in rules()


def rules():
    return tun.sh("ip", "-4", "rule", "show") + tun.sh("ip", "-6", "rule", "show")


def udp_echo(payload=b"ping"):
    with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as sock:
        sock.settimeout(3)
        sock.connect(("198.51.100.7", 7))  # not local: must travel through the tunnel
        sock.send(payload)
        return sock.recv(65535)


def ipv6_errno():
    with socket.socket(socket.AF_INET6, socket.SOCK_DGRAM) as sock:
        try:
            sock.connect(("2001:db8::1", 53))
        except OSError as exc:
            return exc.errno
    return 0


def test_full_tunnel_handshake_traffic_and_cleanup(lab):
    lab.serve()
    run = lab.run()
    run.wait("connected")
    active = rules()
    assert "iif lo lookup 51820" in active and "iif lo prohibit" in active
    assert "default dev vpn4h1" in tun.sh("ip", "-4", "route", "show", "table", "51820")
    assert udp_echo() == b"ping"
    assert udp_echo(bytes(1380 - 28)) == bytes(1380 - 28)  # a full-MTU packet crosses the tunnel
    assert ipv6_errno() == errno.EACCES  # blocked by our prohibit rule, not merely unrouted
    assert "dns vpn4h1 1.1.1.1 9.9.9.9" in lab.stub_log.read_text()
    assert run.stop() == 0
    assert ipv6_errno() == errno.ENETUNREACH  # rule gone: back to the namespace's own (empty) IPv6 routing
    assert "51820" not in rules() and "prohibit" not in rules()
    assert "vpn4h1" not in tun.sh("ip", "-br", "link", "show")
    assert "revert vpn4h1" in lab.stub_log.read_text()


def test_link_loss_keeps_routes_and_reconnects(lab):
    server = lab.serve()
    run = lab.run(dead=3)
    run.wait("connected")
    server.muted.set()
    run.wait("reconnecting", timeout=10)
    assert "iif lo lookup 51820" in rules()  # no fallback to the plain Internet while down
    server.muted.clear()
    run.wait("connected", count=2, timeout=20)
    assert udp_echo() == b"ping"


def test_sigkill_leftovers_are_repaired_on_next_start(lab):
    lab.serve()
    first = lab.run()
    first.wait("connected")
    first.proc.kill()  # no cleanup can run
    first.proc.wait(10)
    assert "iif lo lookup 51820" in rules() and lab.journal.exists()
    second = lab.run()
    second.wait("connected")
    assert "Removed routing left by a previous run" in second.stderr()
    assert rules().count("lookup 51820") == 1 and udp_echo() == b"ping"
    assert second.stop() == 0 and not lab.journal.exists()


def test_existing_interface_is_left_untouched(lab):
    lab.serve()
    tun.sh("ip", "link", "add", "vpn4h1", "type", "dummy")
    try:
        tun.sh("ip", "addr", "add", "10.99.0.1/24", "dev", "vpn4h1")
        run = lab.run()
        assert run.proc.wait(15) == 1 and "already exists" in run.stderr()
        assert "10.99.0.1/24" in tun.sh("ip", "-br", "addr", "show", "vpn4h1")
        assert "51820" not in rules() and "prohibit" not in rules()
    finally:
        tun.sh("ip", "link", "del", "vpn4h1", check=False)


def test_netlink_adapter_matches_iproute2(lab):
    tun.sh("ip", "link", "add", "nl0", "type", "dummy")
    try:
        netlink.add_address("nl0", "10.88.0.2/24")
        netlink.set_link("nl0", mtu=1400)
        assert "10.88.0.2/24" in tun.sh("ip", "-br", "addr", "show", "nl0") and "mtu 1400" in tun.sh("ip", "link", "show", "nl0")
        changes = [{"kind": "rule", "family": 6, "priority": 1}, {"kind": "route", "table": 51820, "dev": "nl0"},
                   {"kind": "rule", "family": 4, "priority": 1, "dst": "192.0.2.44/32", "table": 254},
                   {"kind": "rule", "family": 4, "priority": 2, "table": 51820}]
        for change in changes:
            netlink.apply(change, True)
        assert "1:\tfrom all to 192.0.2.44 iif lo lookup main" in rules()
        assert "2:\tfrom all iif lo lookup 51820" in rules() and "1:\tfrom all iif lo prohibit" in rules()
        assert tun.sh("ip", "route", "show", "table", "51820").strip() == "default dev nl0 scope link"
        assert {1, 2} <= {rule["priority"] for rule in netlink.rules(4)} and netlink.routes(51820) == 1
        with pytest.raises(FileExistsError):
            netlink.apply(changes[0], True)  # never replaces an existing entry
        for change in reversed(changes):
            netlink.apply(change, False)
        assert netlink.routes(51820) == 0 and not tun.sh("ip", "route", "show", "table", "51820").strip()
    finally:
        tun.sh("ip", "link", "del", "nl0", check=False)


def serve_local_services(lab):
    """TCP echo and a DNS answering every name with 10.77.0.1, both on the server side of the tunnel."""
    tcp = socket.socket()
    tcp.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    tcp.bind(("10.77.0.1", 8080))
    tcp.listen(8)
    dns = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    dns.bind(("10.77.0.1", 53))
    lab.closers += [tcp.close, dns.close]

    def echo(conn):
        with conn:
            while data := conn.recv(4096):
                conn.sendall(data)

    def accept():
        while True:
            try:
                threading.Thread(target=echo, args=(tcp.accept()[0],), daemon=True).start()
            except OSError:
                return

    def answer():
        while True:
            try:
                query, addr = dns.recvfrom(512)
            except OSError:
                return
            question = query[12:]
            dns.sendto(query[:2] + b"\x81\x80\x00\x01\x00\x01\x00\x00\x00\x00" + question
                       + b"\xc0\x0c\x00\x01\x00\x01\x00\x00\x00\x3c\x00\x04" + socket.inet_aton("10.77.0.1"), addr)

    threading.Thread(target=accept, daemon=True).start()
    threading.Thread(target=answer, daemon=True).start()


def socks_connect(port, host, target_port):
    sock = socket.create_connection(("127.0.0.1", port), timeout=10)
    sock.sendall(b"\x05\x01\x00")
    assert sock.recv(2) == b"\x05\x00"
    name = host.encode()
    sock.sendall(b"\x05\x01\x00\x03" + bytes([len(name)]) + name + struct.pack("!H", target_port))
    return sock, sock.recv(10)[1]


def test_socks_remote_dns_limit_link_loss_and_parent_exit(lab):
    server_tun = tun.open_tun("srv0", "10.77.0.1/24", 1380)
    lab.closers.append(lambda: os.close(server_tun))
    server = lab.serve(server_tun)
    serve_local_services(lab)
    run = lab.run("--socks", dead=3, dns=["10.77.0.1"])
    port = run.wait("connected")["proxyPort"]

    sock, status = socks_connect(port, "echo.test", 8080)  # name resolved by the server-side DNS
    with sock:
        assert status == 0
        sock.sendall(b"hello")
        assert sock.recv(5) == b"hello"

    idle = [socket.create_connection(("127.0.0.1", port)) for _ in range(64)]
    time.sleep(0.5)
    with socket.create_connection(("127.0.0.1", port), timeout=5) as extra:
        assert extra.recv(1) == b""  # 65th concurrent connection is dropped
    for connection in idle:
        connection.close()

    server.muted.set()
    run.wait("reconnecting", timeout=10)
    sock, status = socks_connect(port, "echo.test", 8080)
    sock.close()
    assert status != 0  # no SOCKS service while the VPN is down
    server.muted.clear()
    run.wait("connected", count=2, timeout=20)
    deadline = time.monotonic() + 10
    while True:  # idle slots from the limit test free up as their handshake read fails
        sock, status = socks_connect(port, "echo.test", 8080)
        sock.close()
        if status == 0 or time.monotonic() > deadline:
            break
        time.sleep(0.5)
    assert status == 0
    assert run.stop() == 0  # closing the lifetime pipe stops the client

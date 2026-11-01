"""Standalone full-tunnel VPN client; wire protocol compatible with the server."""
import errno
import logging
import json
import os
import select
import selectors
import shutil
import signal
import socket
import time

from . import crypto, tun

log = logging.getLogger("vpn4hound.client")
REKEY, KEEPALIVE, DEAD = 120, 25, 180
PROBE_TIMEOUT = 3
IP_MTU = 14  # linux/in.h; python's socket module does not export it


class Client:
    def __init__(self, cfg: dict, tun_fd: int, sock, on_state=None):
        self.tun_fd, self.sock = tun_fd, sock
        self.init = crypto.Initiator(crypto.unb64(cfg["private_key"]), crypto.unb64(cfg["server_public_key"]))
        self.session = self.pending = None
        self.last_rx = self.last_tx = self.last_hs = 0.0
        self.last_mtu_warning = float("-inf")
        self.on_state = on_state or (lambda _status: None)

    def start_handshake(self) -> None:
        self.pending = crypto.Initiator(self.init.priv, self.init.server_pub)
        self.sock.send(self.pending.create())
        self.last_hs = time.monotonic()

    def on_udp(self, data: bytes) -> None:
        if not data:
            return
        if data[0] == crypto.MSG_RESP and self.pending:
            try:
                self.session, self.pending = self.pending.consume(data), None
                self.last_rx = time.monotonic()
                log.info("VPN connected")
                self.on_state("connected")
            except crypto.HandshakeError as exc:
                log.debug("handshake rejected: %s", exc)
        elif data[0] == crypto.MSG_DATA and self.session:
            try:
                pkt = self.session.decrypt(data)
            except crypto.HandshakeError:
                return
            self.last_rx = time.monotonic()
            if pkt:
                try:
                    os.write(self.tun_fd, pkt)
                except BlockingIOError:
                    pass

    def on_tun(self, pkt: bytes) -> None:
        if self.session:
            try:
                self.sock.send(self.session.encrypt(pkt))
            except OSError as exc:
                if exc.errno != errno.EMSGSIZE:
                    raise
                self._warn_too_big(len(pkt))
                return
            self.last_tx = time.monotonic()

    def _warn_too_big(self, size: int) -> None:
        if time.monotonic() - self.last_mtu_warning < 60:  # one packet per segment would flood the log
            return
        self.last_mtu_warning = time.monotonic()
        try:
            hint = f" (the path to the server allows a tunnel MTU of about {self.sock.getsockopt(socket.IPPROTO_IP, IP_MTU) - crypto.DATA_OVERHEAD})"
        except OSError:
            hint = ""
        log.warning('Dropped a %d-byte packet: it does not fit the network path to the server%s. Lower "mtu" in the peer profile.', size, hint)

    def tick(self) -> None:
        now = time.monotonic()
        if self.session and now - self.last_rx > DEAD:
            self.session = None
            self.on_state("reconnecting")
        if self.session and now - self.last_tx > KEEPALIVE:
            self.sock.send(self.session.encrypt(b""))
            self.last_tx = now
        retry = 5 if not self.session else REKEY
        if now - self.last_hs > retry or (self.session and now - self.last_rx > DEAD):
            self.start_handshake()

    def loop(self, stop) -> None:
        sel = selectors.DefaultSelector()
        sel.register(self.sock, selectors.EVENT_READ, "udp")
        sel.register(self.tun_fd, selectors.EVENT_READ, "tun")
        self.start_handshake()
        while not stop():
            for key, _ in sel.select(1.0):
                for _ in range(64):
                    try:
                        if key.data == "udp":
                            self.on_udp(self.sock.recv(65535))
                        else:
                            self.on_tun(os.read(self.tun_fd, 65535))
                    except (BlockingIOError, ConnectionRefusedError):
                        break
                    except Exception:
                        log.exception("packet processing failed")
            self.tick()


def _answers(sock, cfg, timeout) -> bool:
    """Probe handshake: True only if this endpoint replies validly within `timeout`."""
    probe = crypto.Initiator(crypto.unb64(cfg["private_key"]), crypto.unb64(cfg["server_public_key"]))
    deadline = time.monotonic() + timeout
    try:
        sock.send(probe.create())
        while (left := deadline - time.monotonic()) > 0:
            if select.select([sock], [], [], left)[0]:
                try:
                    probe.consume(sock.recv(65535))
                    return True
                except crypto.HandshakeError:
                    pass  # stray datagram; keep waiting
    except OSError:  # e.g. ICMP port unreachable: this address is down
        pass
    return False


def open_transport(cfg: dict):
    """Connected non-blocking UDP socket and IPv4 of the first usable endpoint address.

    Unique A records are tried in DNS order. With several, each must answer a probe handshake so a dead
    record is skipped; if none answers, the first routable one is used and the normal retry loop applies.
    """
    host, port = cfg["server"].rsplit(":", 1)
    addresses = list(dict.fromkeys(info[4][0] for info in socket.getaddrinfo(host, int(port), socket.AF_INET, socket.SOCK_DGRAM)))
    fallback, errors = None, []
    for ip in addresses:
        sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        try:
            sock.connect((ip, int(port)))
        except OSError as exc:
            sock.close()
            errors.append(f"{ip}: {exc.strerror or exc}")
            continue
        if len(addresses) == 1 or _answers(sock, cfg, PROBE_TIMEOUT):
            if fallback:
                fallback[0].close()
            sock.setblocking(False)
            return sock, ip
        if fallback:
            sock.close()
        else:
            fallback = sock, ip
    if not fallback:
        raise OSError(f"Cannot reach any IPv4 address of {host}: " + "; ".join(errors))
    fallback[0].setblocking(False)
    return fallback


def _configure_dns(cfg: dict, undo: list) -> None:
    # Never rewrite resolv.conf. resolved's per-link settings disappear
    # when this temporary TUN closes, with an explicit revert on exit.
    if not shutil.which("resolvectl"):
        log.warning("DNS uses your current resolver through the tunnel. If it is LAN-only, configure a reachable DNS server in your resolver.")
        return
    try:
        tun.sh("resolvectl", "status")  # installed is not running: probe that resolved answers
    except RuntimeError as exc:
        log.warning("systemd-resolved is not available (%s). DNS uses your current resolver through the tunnel; configure a reachable DNS server there.", exc)
        return
    dns = cfg.get("dns") or ["1.1.1.1", "9.9.9.9"]
    if isinstance(dns, str):
        dns = [dns]
    undo.append(["resolvectl", "revert", cfg["iface"]])  # queued first so a partial setup is always reverted
    try:
        tun.sh("resolvectl", "dns", cfg["iface"], *dns)
        tun.sh("resolvectl", "domain", cfg["iface"], "~.")
        tun.sh("resolvectl", "default-route", cfg["iface"], "yes")
    except RuntimeError as exc:
        raise RuntimeError(f"DNS configuration through systemd-resolved failed (the tunnel itself was not at fault): {exc}") from exc


def connect(cfg: dict) -> None:
    if os.geteuid() != 0:
        raise PermissionError("VPN requires root for TUN and temporary routes.")
    # Reserve only unused routing resources. Priority 0 keeps local sockets
    # reachable; our rules precede connected LAN routes and other defaults.
    for family in ("-4", "-6"):
        rules = json.loads(tun.sh("ip", "-j", family, "rule", "show"))
        if any(0 < rule.get("priority", 32766) <= 2 for rule in rules):
            raise ValueError("Routing priorities 1–2 are already in use. Disconnect the other policy VPN first.")
        if family == "-4" and any(str(rule.get("table")) == "51820" for rule in rules):
            raise ValueError("Routing table 51820 is already in use.")
    if json.loads(tun.sh("ip", "-j", "-4", "route", "show", "table", "51820", check=False) or "[]"):
        raise ValueError("Routing table 51820 is already in use.")
    sock, server_ip = open_transport(cfg)
    undo, tun_fd = [], None
    try:
        tun_fd = tun.open_tun(cfg["iface"], cfg["address"], cfg["mtu"])
        # iif lo selects locally generated packets, including normal outbound
        # sockets. Forwarded packets keep main routing: a same-host server's
        # private gateway must reach the WAN without re-entering this TUN.
        # Policy rules also cover LAN routes; IPv6 must not leak to a /64.
        commands = [
            ["ip", "-6", "rule", "add", "pref", "1", "iif", "lo", "prohibit"],
            ["ip", "-4", "route", "add", "table", "51820", "default", "dev", cfg["iface"]],
            ["ip", "-4", "rule", "add", "pref", "1", "iif", "lo", "to", f"{server_ip}/32", "lookup", "main"],
            ["ip", "-4", "rule", "add", "pref", "2", "iif", "lo", "lookup", "51820"],
        ]
        for args in commands:
            tun.sh(*args)
            undo.append(["del" if arg == "add" else arg for arg in args])
        _configure_dns(cfg, undo)
        done = []
        for s in (signal.SIGINT, signal.SIGTERM):
            signal.signal(s, lambda *_: done.append(1))
        def report_state(status):
            print("VPN4HOUND_CLIENT_STATE " + json.dumps({"status": status, "fullTunnel": True}), flush=True)

        Client(cfg, tun_fd, sock, on_state=report_state).loop(lambda: bool(done))
    finally:
        for cmd in reversed(undo):
            tun.sh(*cmd, check=False)
        if tun_fd is not None:
            os.close(tun_fd)
        sock.close()

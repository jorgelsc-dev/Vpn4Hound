"""Standalone full-tunnel VPN client; wire protocol compatible with the server."""
import errno
import logging
import json
import os
from pathlib import Path
import queue
import random
import select
import selectors
import shutil
import signal
import socket
import time

from . import attribution, contracts, crypto, netlink, platforms, telemetry, tun

log = logging.getLogger("vpn4hound.client")
REKEY, KEEPALIVE, DEAD = 120, 25, 180
BACKOFF = (1, 2, 4, 8, 16)  # seconds between handshake attempts while there is no session
HEALTH = 5
PROBE_TIMEOUT = 3
IP_MTU = 14  # linux/in.h; python's socket module does not export it
JOURNAL = Path("/run/vpn4hound-cli/undo.json")


class Client:
    """Session state machine: authenticating -> connected -> reconnecting -> degraded -> stopped.

    Rekeys happen while connected and never change the state. Routes stay in place in every state,
    so traffic is never released to the plain Internet while the tunnel is down.
    """

    def __init__(self, cfg: dict, tun_fd: int, sock, on_state=None, on_health=None):
        self.tun_fd, self.sock = tun_fd, sock
        self.cfg = cfg
        self.init = crypto.Initiator(crypto.unb64(cfg["private_key"]), crypto.unb64(cfg["server_public_key"]))
        self.session = self.pending = None
        self.protocol = int(cfg.get("_protocol", 2))
        self.control_seq = 0
        self.control_deadline = None
        self.control_inbox = contracts.Inbox()
        self.attribution_results = queue.Queue(256)
        self.attributor = attribution.Worker(self._record_attribution)
        self.reported_flows = set()
        self.last_rx = self.last_tx = self.last_hs = self.next_hs = self.last_health = 0.0
        self.last_mtu_warning = float("-inf")
        self.hs_too_big_warned = False
        self.state, self.reason, self.attempt = "disconnected", "", 0
        # Plain integer counters: the only telemetry work done per packet.
        self.metrics = dict.fromkeys(("handshakes", "rekeys", "reconnects", "tx_packets", "tx_bytes", "rx_packets", "rx_bytes",
                                      "drop_tun_full", "drop_too_big", "drop_decrypt", "drop_control", "control_fallbacks", "send_errors"), 0)
        self.on_state = on_state or (lambda _status, _details: None)
        self.on_health = on_health or (lambda _health: None)

    def details(self) -> dict:
        retry = None if self.session else round(max(0.0, self.next_hs - time.monotonic()), 1)
        return {"attempt": self.attempt, "reason": self.reason, "nextRetry": retry}

    def _record_attribution(self, metadata: dict) -> None:
        try:
            self.attribution_results.put_nowait(metadata)
        except queue.Full:
            self.metrics["drop_attribution"] = self.metrics.get("drop_attribution", 0) + 1

    def _set(self, state: str, reason: str = "") -> None:
        if (state, reason) != (self.state, self.reason):  # idempotent: repeated events emit nothing
            self.state, self.reason = state, reason
            self.on_state(state, self.details())

    def start_handshake(self) -> None:
        now = time.monotonic()
        self.pending = crypto.Initiator(self.init.priv, self.init.server_pub)  # a newer attempt voids older responses
        self.last_hs = now
        self.metrics["rekeys" if self.session else "handshakes"] += 1
        if self.session:
            self.next_hs = now + REKEY
        else:
            self.attempt += 1
            delay = BACKOFF[min(self.attempt, len(BACKOFF)) - 1]
            self.next_hs = now + delay * random.uniform(0.9, 1.1)
            if self.attempt > len(BACKOFF):
                self._set("degraded", f"no handshake response after {len(BACKOFF)} attempts; retrying every {BACKOFF[-1]} s")
        try:
            self.sock.send(self.pending.create())
        except OSError as exc:  # network gone (Wi-Fi change, suspend): count it and keep the routes
            log.debug("handshake send failed: %s", exc)
            if exc.errno == errno.EMSGSIZE and not self.hs_too_big_warned:
                self.hs_too_big_warned = True
                log.warning("The %d-byte post-quantum handshake does not fit the network path to the server "
                            "(it needs a path MTU of at least %d bytes over IPv4, %d over IPv6).",
                            crypto.INIT_LEN, crypto.INIT_LEN + 28, crypto.INIT_LEN + 48)
            if not self.session and self.state != "degraded":
                self._set(self.state, exc.strerror or str(exc))

    def _send_control(self, kind: str, body: dict) -> None:
        if self.protocol < 2 or not self.session:
            return
        payload = contracts.encode(kind, body, self.control_seq)
        self.control_seq += 1
        self.sock.send(self.session.encrypt(payload, crypto.MSG_CTRL))

    def _client_hello(self) -> None:
        try:
            self._send_control("ClientHello", {
                "device_id": self.cfg.get("device_id", crypto.device_id(self.cfg["private_key"])),
                "credential_version": self.cfg.get("credential_version", 1),
                "versions": [1, 2],
                "capabilities": ["control.v1", "health"],
            })
            self.control_deadline = time.monotonic() + 5
        except OSError as exc:
            log.debug("control hello send failed: %s", exc)
            self.control_deadline = time.monotonic() + 5

    def _on_control(self, payload: bytes) -> None:
        try:
            envelope = contracts.decode(payload)
            if not self.control_inbox.accept(envelope):
                self.metrics["drop_control"] += 1
                return
        except contracts.ContractError:
            self.metrics["drop_control"] += 1
            return
        if envelope["type"] == "ServerHello":
            version = envelope["body"].get("version")
            if type(version) is int and version == 2:
                self.protocol = 2
                self.control_deadline = None

    def _drain_attribution(self) -> None:
        if self.protocol < 2 or not self.session:
            return
        for _ in range(16):
            try:
                metadata = self.attribution_results.get_nowait()
            except queue.Empty:
                return
            flow_id = metadata["flow_id"]
            if flow_id in self.reported_flows:
                continue
            if len(self.reported_flows) >= 4096:
                self.reported_flows.pop()
            self.reported_flows.add(flow_id)
            try:
                self._send_control("FlowStats", metadata)
            except OSError:
                return

    def on_udp(self, data: bytes) -> None:
        if not data:
            return
        if data[0] == crypto.MSG_RESP and self.pending:
            try:
                self.session, self.pending = self.pending.consume(data), None
            except crypto.HandshakeError as exc:
                log.debug("handshake rejected: %s", exc)
                return
            self.last_rx = time.monotonic()
            self.next_hs = self.last_rx + REKEY
            self.control_seq = 0
            self.control_inbox = contracts.Inbox()
            self.control_deadline = None
            if self.state != "connected":
                log.info("VPN connected")
            self.attempt = 0
            self._set("connected")
            self._client_hello()
        elif data[0] == crypto.MSG_CTRL and self.session:
            try:
                kind, payload = self.session.decrypt_frame(data)
                if kind != crypto.MSG_CTRL:
                    raise crypto.HandshakeError("se esperaba un frame de control")
                self._on_control(payload)
            except (crypto.HandshakeError, ValueError):
                self.metrics["drop_control"] += 1
        elif data[0] == crypto.MSG_DATA and self.session:
            try:
                pkt = self.session.decrypt(data)
            except crypto.HandshakeError:
                self.metrics["drop_decrypt"] += 1
                return
            self.last_rx = time.monotonic()
            if pkt:
                try:
                    os.write(self.tun_fd, pkt)
                    self.metrics["rx_packets"] += 1
                    self.metrics["rx_bytes"] += len(pkt)
                except BlockingIOError:
                    self.metrics["drop_tun_full"] += 1

    def on_tun(self, pkt: bytes) -> None:
        if self.session:
            try:
                self.sock.send(self.session.encrypt(pkt))
            except OSError as exc:
                if exc.errno != errno.EMSGSIZE:
                    self.metrics["send_errors"] += 1
                    raise
                self.metrics["drop_too_big"] += 1
                self._warn_too_big(len(pkt))
                return
            self.attributor.submit(pkt)
            self.metrics["tx_packets"] += 1
            self.metrics["tx_bytes"] += len(pkt)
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

    def health(self) -> dict:
        now = time.monotonic()
        return {"status": self.state, **self.details(),
                "lastRxAge": round(now - self.last_rx, 1) if self.last_rx else None,
                "sinceHandshake": round(now - self.last_hs, 1) if self.last_hs else None, "metrics": dict(self.metrics)}

    def tick(self) -> None:
        now = time.monotonic()
        if self.session and now - self.last_rx > DEAD:
            self.session, self.attempt, self.next_hs = None, 0, now
            self.metrics["reconnects"] += 1
            self._set("reconnecting", f"no data from the server for {DEAD} s")
        if self.session and now - self.last_tx > KEEPALIVE:
            try:
                self.sock.send(self.session.encrypt(b""))
            except OSError:
                pass  # link loss is detected by DEAD
            self.last_tx = now
        if self.control_deadline and now >= self.control_deadline:
            self.protocol = 1
            self.control_deadline = None
            self.metrics["control_fallbacks"] += 1
        self._drain_attribution()
        if now >= self.next_hs:
            self.start_handshake()
        if now - self.last_health >= HEALTH:
            self.last_health = now
            self.on_health(self.health())

    def loop(self, stop) -> None:
        sel = selectors.DefaultSelector()
        sel.register(self.sock, selectors.EVENT_READ, "udp")
        sel.register(self.tun_fd, selectors.EVENT_READ, "tun")
        self._set("authenticating")
        try:
            while not stop():
                self.tick()
                for key, _ in sel.select(0.5):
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
        finally:
            self.attributor.close()
            self._set("stopped")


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
    """Connected non-blocking UDP socket and address of the first usable endpoint.

    Unique A records are tried in DNS order. With several, each must answer a probe handshake so a dead
    record is skipped; if none answers, the first routable one is used and the normal retry loop applies.
    """
    host, port = cfg["server"].rsplit(":", 1)
    if host.startswith("[") and host.endswith("]"):
        host = host[1:-1]
    addresses = []
    for info in socket.getaddrinfo(host, int(port), socket.AF_UNSPEC, socket.SOCK_DGRAM):
        family = info[0] or socket.AF_INET
        endpoint = info[4]
        key = (family, endpoint)
        if key not in addresses:
            addresses.append(key)
    fallback, errors = None, []
    for family, endpoint in addresses:
        ip = endpoint[0]
        sock = socket.socket(family, socket.SOCK_DGRAM)
        try:
            sock.connect(endpoint)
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
        raise OSError(f"Cannot reach any address of {host}: " + "; ".join(errors))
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
    undo.append({"kind": "dns", "iface": cfg["iface"]})  # queued first so a partial setup is always reverted
    try:
        tun.sh("resolvectl", "dns", cfg["iface"], *dns)
        tun.sh("resolvectl", "domain", cfg["iface"], "~.")
        tun.sh("resolvectl", "default-route", cfg["iface"], "yes")
    except RuntimeError as exc:
        raise RuntimeError(f"DNS configuration through systemd-resolved failed (the tunnel itself was not at fault): {exc}") from exc


def _is_undo(spec) -> bool:
    """Only changes of the shapes this client makes may be replayed as root from the journal."""
    if not isinstance(spec, dict):
        return False
    if spec.get("kind") == "dns":
        return spec.keys() == {"kind", "iface"} and isinstance(spec["iface"], str)
    if spec.get("kind") == "route":
        return (spec.keys() <= {"kind", "family", "table", "dev"} and spec["table"] == 51820
                and spec.get("family", 4) in (4, 6) and isinstance(spec["dev"], str))
    return (spec.get("kind") == "rule" and spec.keys() <= {"kind", "family", "priority", "table", "dst"}
            and spec.get("family") in (4, 6) and spec.get("priority") in (1, 2) and spec.get("table") in (None, netlink.MAIN, 51820))


def _undo(spec) -> None:
    """Best-effort removal: the resource may already be gone (closed TUN, earlier cleanup)."""
    try:
        if spec["kind"] == "dns":
            tun.sh("resolvectl", "revert", spec["iface"], check=False)
        else:
            netlink.apply(spec, False)
    except OSError as exc:
        log.debug("cleanup of %s skipped: %s", spec, exc)


def _journal(undo: list) -> None:
    JOURNAL.parent.mkdir(mode=0o700, parents=True, exist_ok=True)
    temporary = JOURNAL.with_suffix(".tmp")
    descriptor = os.open(temporary, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
    with os.fdopen(descriptor, "w") as stream:
        json.dump({"pid": os.getpid(), "undo": undo}, stream)
    os.replace(temporary, JOURNAL)


def _repair_orphans() -> None:
    """Undo routing left by a run that died without cleanup (SIGKILL, crash, power loss)."""
    try:
        data = json.loads(JOURNAL.read_text())
        pid, undo = int(data["pid"]), list(data["undo"])
    except FileNotFoundError:
        return
    except (OSError, ValueError, TypeError, KeyError):
        raise ValueError(f"Unreadable cleanup journal {JOURNAL}; inspect it, then remove it.") from None
    try:
        alive = b"vpn4hound_cli" in Path(f"/proc/{pid}/cmdline").read_bytes()  # guards against PID reuse
    except OSError:
        alive = False
    if alive:
        raise ValueError(f"Another Vpn4HoundCli instance (pid {pid}) is active. Disconnect it first.")
    for spec in reversed(undo):
        if _is_undo(spec):
            _undo(spec)
    JOURNAL.unlink(missing_ok=True)
    log.warning("Removed routing left by a previous run that did not exit cleanly.")


def _network_changes(cfg: dict, server_ip: str, transport_family: int) -> list[dict]:
    """Return the fail-closed policy-routing changes for this peer profile."""
    transport_prefix = 128 if transport_family == 6 else 32
    transport_exception = {"kind": "rule", "family": transport_family, "priority": 1,
                           "dst": f"{server_ip}/{transport_prefix}", "table": netlink.MAIN}
    ipv4_route = {"kind": "route", "table": 51820, "dev": cfg["iface"]}
    ipv4_policy = {"kind": "rule", "family": 4, "priority": 2, "table": 51820}
    if not cfg.get("address6"):
        # An IPv4-only profile must reject, rather than leak, host IPv6 traffic.
        return [{"kind": "rule", "family": 6, "priority": 1}, ipv4_route,
                transport_exception, ipv4_policy]
    # Each family needs its own policy rule. The IPv4 route alone does not
    # affect locally generated IPv4 traffic without ipv4_policy.
    return [{**ipv4_route, "family": 4}, transport_exception,
            {"kind": "route", "family": 6, "table": 51820, "dev": cfg["iface"]},
            ipv4_policy, {"kind": "rule", "family": 6, "priority": 2, "table": 51820}]


def connect(cfg: dict) -> None:
    platforms.require("full_tunnel")
    crypto.require_pq()
    if os.geteuid() != 0:
        raise PermissionError("VPN requires root for TUN and temporary routes.")
    _repair_orphans()
    # Reserve only unused routing resources. Priority 0 keeps local sockets
    # reachable; our rules precede connected LAN routes and other defaults.
    for family in (4, 6):
        rules = netlink.rules(family)
        if any(0 < rule["priority"] <= 2 for rule in rules):
            raise ValueError("Routing priorities 1–2 are already in use. Disconnect the other policy VPN first.")
        if family == 4 and any(rule["table"] == 51820 for rule in rules):
            raise ValueError("Routing table 51820 is already in use.")
    if netlink.routes(51820) or cfg.get("address6") and netlink.routes(51820, 6):
        raise ValueError("Routing table 51820 is already in use.")
    sock, server_ip = open_transport(cfg)
    undo, tun_fd = [], None
    try:
        _journal(undo)  # fail before any change if crash recovery would be impossible
        tun_fd = tun.open_tun(cfg["iface"], cfg["address"], cfg["mtu"], cfg.get("address6"))
        # iif lo selects locally generated packets, including normal outbound
        # sockets. Forwarded packets keep main routing: a same-host server's
        # private gateway must reach the WAN without re-entering this TUN.
        # Policy rules also cover LAN routes; IPv6 must not leak to a /64.
        transport_family = 6 if getattr(sock, "family", socket.AF_INET) == socket.AF_INET6 else 4
        changes = _network_changes(cfg, server_ip, transport_family)
        for change in changes:
            _journal(undo + [change])  # before the change: a crash in between only replays a harmless removal
            netlink.apply(change, True)
            undo.append(change)
        _configure_dns(cfg, undo)
        _journal(undo)
        done = []
        for s in (signal.SIGINT, signal.SIGTERM):
            signal.signal(s, lambda *_: done.append(1))
        events = telemetry.Telemetry()

        def report_health(health):
            events.emit("HEALTH", {**health, "telemetryDropped": dict(events.dropped), "logsDropped": telemetry.dropped_logs()})

        try:
            Client(cfg, tun_fd, sock, on_state=lambda status, details: events.emit("STATE", {"status": status, "fullTunnel": True, **details}, critical=True),
                   on_health=report_health).loop(lambda: bool(done))
        finally:
            events.close()
    finally:
        for spec in reversed(undo):
            _undo(spec)
        JOURNAL.unlink(missing_ok=True)
        if tun_fd is not None:
            os.close(tun_fd)
        sock.close()

"""Servidor VPN: UDP <-> TUN, un solo hilo con selectors. Espeja el tráfico en claro a un TAP para inspección."""
import collections
import ipaddress
import json
import logging
import os
import selectors
import signal
import socket
import struct
import sys
import threading
import time

from . import config, contracts, crypto, dns_service, tun
from .network import ServerNetwork, namespace as enter_namespace
from .packet import parse_packet
from ..diagnostics import emit
from .. import evidence, policy
from ..paths import packet_db

log = logging.getLogger("vpn4hound.server")
ONLINE_SECS = 180
IP_PKTINFO = getattr(socket, "IP_PKTINFO", 8)  # Linux in_pktinfo, including Python 3.12
IPV6_RECVPKTINFO = getattr(socket, "IPV6_RECVPKTINFO", 49)
IPV6_PKTINFO = getattr(socket, "IPV6_PKTINFO", 50)


def run_dir() -> str:
    return os.environ.get("VPN4HOUND_RUN", "/run/vpn4hound")


def private_run_dir() -> str:
    """Traversable but not listable (the operator reaches capture.sock/token inside); every file keeps its own private mode."""
    d = run_dir()
    os.makedirs(d, mode=0o711, exist_ok=True)
    os.chmod(d, 0o711)  # also tightens a 0755 directory created by an older version
    return d


def ipv4_addrs(pkt: bytes):
    """Compatibility helper for callers that only understand IPv4."""
    info = parse_packet(pkt)
    if not info or info.family != 4:
        return None
    return info.src.packed, info.dst.packed


class Peer:
    def __init__(self, name: str, pub: bytes, ip: str, metadata=None):
        metadata = metadata or {}
        self.name, self.pub, self.ip = name, pub, ip
        self.ip_raw = ipaddress.ip_address(ip).packed
        self.ip6 = metadata.get("ip6")
        self.ip6_raw = ipaddress.ip_address(self.ip6).packed if self.ip6 else None
        self.session = self.prev = None
        self.endpoint = None
        self.transport_route = None
        self.last_ts = 0
        self.last_handshake = 0.0
        self.rx = self.tx = 0
        self.protocol = 1
        self.control_seq = 0
        self.control_inbox = contracts.Inbox()
        self.flow_stats = collections.OrderedDict()
        self.policy_decision = None
        self.device_id = metadata.get("device_id") or crypto.device_id_from_public(crypto.b64(pub))
        self.credential_version = metadata.get("credential_version", 1)
        self.issued_at = metadata.get("issued_at", 0)
        self.expires_at = metadata.get("expires_at", 0)
        self.revoked = metadata.get("revoked", False)
        self.revocation_reason = metadata.get("revocation_reason", "")
        self.previous_public_keys = tuple(metadata.get("previous_public_keys", ()))
        self.previous_expires_at = metadata.get("previous_expires_at", 0)
        self.sessions = collections.OrderedDict()


class Server:
    def __init__(self, cfg: dict, tun_fd: int, sock, mirror_fd: int | None = None):
        self.priv = crypto.unb64(cfg["private_key"])
        self.server_ip = cfg["server_ip"]
        self.public_key = cfg["public_key"]
        self.network_namespace = cfg.get("_network_namespace")
        self.network_info = cfg.get("_network_info", {})
        self.started = time.time()
        self.loopback_index = socket.if_nametoindex("lo")
        self.tun_fd, self.sock, self.mirror_fd = tun_fd, sock, mirror_fd
        self.hwm = self._load_hwm()
        self.init_buckets, self.known_ips = collections.OrderedDict(), set()
        self.peers = {}
        for p in cfg["peers"]:
            pub = crypto.unb64(p["public_key"])
            self.peers[pub] = Peer(p["name"], pub, p["ip"], p)
            self.peers[pub].last_ts = self.hwm.get(p["public_key"], 0)
        self.auth_peers = dict(self.peers)
        self._rebuild_auth_peers(cfg)
        self.by_ip = {raw: p for p in self.peers.values() for raw in (p.ip_raw, p.ip6_raw) if raw}
        self.by_idx = {}
        self.traffic = dict.fromkeys(("udpReceived", "handshakesAccepted", "handshakesRejected", "unknownSession", "decryptRejected",
                                      "invalidIpv4", "invalidIpv6", "spoofRejected", "tunWriteDropped", "tunReceived", "unroutableTun", "mirrorWritten", "mirrorDropped",
                                      "dnsQueries", "dnsReplies", "tcpSyn", "tcpSynAck", "icmpErrors", "policyDropped",
                                      "handshakesClassicRefused"), 0)
        self.classic_warned = float("-inf")
        self.capture = None
        self.evidence = evidence.Recorder()
        self.policy, self.policy_mtime = policy.Enforcer(), None
        self.load_policy()
        self.server_ip6 = cfg.get("server_ip6")
        self.dns, self.dns_mtime, self.dns_error = None, None, ""
        self.load_dns()

    def reload_peers(self, cfg):
        if cfg["public_key"] != self.public_key or cfg["server_ip"] != self.server_ip:
            raise ValueError("La identidad del servidor cambió: se requiere reiniciar para aplicarla")
        updated = {}
        for entry in cfg["peers"]:
            key = crypto.unb64(entry["public_key"])
            existing = self.peers.get(key)
            if existing is None:
                existing = next((candidate for candidate in self.peers.values()
                                 if candidate.name == entry["name"] and candidate.ip == entry["ip"]
                                 and crypto.b64(candidate.pub) in entry.get("previous_public_keys", [])), None)
            if existing and existing.ip == entry["ip"]:
                existing.name = entry["name"]
                existing.pub = key
                existing.ip6 = entry.get("ip6")
                existing.ip6_raw = ipaddress.ip_address(existing.ip6).packed if existing.ip6 else None
                existing.device_id = entry.get("device_id") or crypto.device_id_from_public(crypto.b64(key))
                existing.credential_version = entry.get("credential_version", 1)
                existing.issued_at = entry.get("issued_at", 0)
                existing.expires_at = entry.get("expires_at", 0)
                existing.revoked = entry.get("revoked", False)
                existing.revocation_reason = entry.get("revocation_reason", "")
                existing.previous_public_keys = tuple(entry.get("previous_public_keys", ()))
                existing.previous_expires_at = entry.get("previous_expires_at", 0)
                updated[key] = existing
            else:
                updated[key] = Peer(entry["name"], key, entry["ip"], entry)
                updated[key].last_ts = self.hwm.get(entry["public_key"], 0)
        self.peers = updated
        self._rebuild_auth_peers(cfg)
        self.by_ip = {raw: peer for peer in updated.values() for raw in (peer.ip_raw, peer.ip6_raw) if raw}
        self.by_idx = {idx: (peer, session) for idx, (peer, session) in self.by_idx.items()
                       if updated.get(peer.pub) is peer}
        self._refresh_known()
        self._sync_dns()

    def _sync_dns(self) -> None:
        if self.dns is not None:
            self.dns.sync_peers([(p.name, p.ip, p.ip6) for p in self.peers.values() if not p.revoked])

    def load_dns(self) -> None:
        """dns.json: validated off the data path; an invalid file keeps the active resolver."""
        path = config.home() / "dns.json"
        try:
            mtime = path.stat().st_mtime_ns if path.is_file() and not path.is_symlink() else None
        except OSError:
            mtime = None
        if mtime == self.dns_mtime:
            return
        self.dns_mtime = mtime
        try:
            manager, options = dns_service.load_document(dns_service.read_document(path))
            if not options["enabled"]:
                if self.dns is not None:
                    self.dns.close()
                    self.dns = None
                    emit("vpn", "dns.stopped")
            elif self.dns is None:
                service = dns_service.DNSService(manager, options)
                addresses = [self.server_ip] + ([self.server_ip6] if self.server_ip6 else [])
                if self.network_namespace:
                    with enter_namespace(self.network_namespace):  # sockets keep the namespace they were created in
                        service.start(addresses)
                else:
                    service.start(addresses)
                self.dns = service
                emit("vpn", "dns.started")
            else:
                self.dns.replace(manager, options)
                emit("vpn", "dns.reloaded")
            self.dns_error = ""
            self._sync_dns()
        except (OSError, ValueError) as exc:
            self.dns_error = str(exc)[:200]
            emit("vpn", "dns.rejected", "ERROR", errorType=type(exc).__name__)
            log.error("dns.json rejected, previous resolver stays active: %s", exc)

    def _rebuild_auth_peers(self, cfg):
        now = int(time.time())
        auth = {}
        for entry in cfg["peers"]:
            current = crypto.unb64(entry["public_key"])
            peer = self.peers.get(current)
            if peer is None or peer.revoked:
                continue
            auth[current] = peer
            if entry.get("previous_expires_at", 0) > now:
                for encoded in entry.get("previous_public_keys", ()):
                    try:
                        auth[crypto.unb64(encoded)] = peer
                    except (ValueError, TypeError):
                        continue
        self.auth_peers = auth

    # --- UDP -> servidor
    def on_udp(self, data: bytes, addr, transport_route=None) -> None:
        self.traffic["udpReceived"] += 1
        if not data:
            return
        if data[0] == crypto.MSG_INIT:
            self._handshake(data, addr, transport_route)
        elif data[0] in (crypto.MSG_DATA, crypto.MSG_CTRL) and len(data) >= 5:
            entry = self.by_idx.get(data[1:5])
            if entry:
                if data[0] == crypto.MSG_CTRL:
                    self._control(entry, data, addr, transport_route)
                else:
                    self._data(entry, data, addr, transport_route)
            else:
                self.traffic["unknownSession"] += 1

    def load_policy(self) -> None:
        """Compile policy.json off the hot path when it changes; an invalid file keeps the active policy."""
        path = config.home() / "policy.json"
        try:
            mtime = path.stat().st_mtime_ns if path.is_file() and not path.is_symlink() else None
        except OSError:
            mtime = None
        if mtime == self.policy_mtime:
            return
        self.policy_mtime = mtime
        try:
            self.policy.swap(policy.compile_policy(json.loads(path.read_text())) if mtime else policy.Policy("none", "allow", ()))
            emit("vpn", "policy.activated", mode=self.policy.policy.version)
        except (OSError, ValueError) as exc:
            self.policy.error = str(exc)[:200]
            emit("vpn", "policy.rejected", "ERROR", errorType=type(exc).__name__)
            log.error("policy.json rejected, previous policy stays active: %s", exc)

    @staticmethod
    def _load_hwm() -> dict:
        """Persisted per-peer handshake high-water marks, so a captured Msg1 stays dead after a restart."""
        try:
            state = config.load("handshake-state.json")
            return {k: v for k, v in state.items() if isinstance(k, str) and type(v) is int}
        except (OSError, ValueError, AttributeError):
            return {}

    def _save_hwm(self) -> None:
        self.hwm = {crypto.b64(k): p.last_ts for k, p in self.auth_peers.items() if p.last_ts}
        try:
            config._write(config.home() / "handshake-state.json", self.hwm)
        except OSError as exc:  # the ±120 s window still bounds replays
            log.warning("no se pudo guardar handshake-state.json: %s", exc)

    def _allow_init(self, ip: str) -> bool:
        """Token buckets bound the DH cost of unauthenticated Msg1. Sources that already authenticated
        (current peer endpoints) only use their own bucket, so junk from other addresses cannot starve a
        legitimate re-handshake. shortcut: a spoofer of that exact IP can still exhaust its own bucket; a
        MAC1/cookie reply needs a wire change in the client too."""
        now = time.monotonic()
        limits = [(ip, 20, 20)] if ip in self.known_ips else [("*", 200, 400), (ip, 5, 10)]
        level = {}
        for key, rate, burst in limits:
            tokens, last = self.init_buckets.get(key, (burst, now))
            level[key] = min(burst, tokens + (now - last) * rate)
        ok = all(tokens >= 1 for tokens in level.values())
        for key, tokens in level.items():
            self.init_buckets[key] = (tokens - ok, now)
            self.init_buckets.move_to_end(key)
        while len(self.init_buckets) > 4096:  # evict the oldest source instead of resetting everybody
            self.init_buckets.popitem(last=False)
        return ok

    def _refresh_known(self) -> None:
        self.known_ips = {p.endpoint[0] for p in self.peers.values() if p.endpoint}

    def _handshake(self, data, addr, transport_route=None) -> None:
        if not self._allow_init(addr[0]):
            self.traffic["handshakesRejected"] += 1
            return
        try:
            reply, sess, pub, ts = crypto.respond(self.priv, data, {k: self.hwm.get(crypto.b64(k), p.last_ts)
                                                                     for k, p in self.auth_peers.items()})
        except crypto.HandshakeError as exc:
            self.traffic["handshakesRejected"] += 1
            log.debug("handshake rechazado desde %s: %s", addr, exc)
            if len(data) == crypto.LEGACY_INIT_LEN:  # old client without ML-KEM: say so, never downgrade
                self.traffic["handshakesClassicRefused"] += 1
                if time.monotonic() - self.classic_warned >= 60:
                    self.classic_warned = time.monotonic()
                    log.warning("Refused a classical (pre-quantum) handshake from %s: update that client to the "
                                "post-quantum X25519+ML-KEM-768 protocol.", addr[0])
            return
        peer = self.auth_peers[pub]
        now = int(time.time())
        if peer.revoked or (peer.expires_at and peer.expires_at <= now):
            self.traffic["handshakesRejected"] += 1
            emit("vpn", "peer.handshake_rejected", "WARNING", peer=peer.name,
                 reason=peer.revocation_reason or "credential_expired" if peer.expires_at and peer.expires_at <= now else "credential_revoked")
            return
        peer.prev, peer.session = peer.session, sess
        peer.sessions[sess.local_idx] = sess
        while len(peer.sessions) > 2:
            old_idx, _old_session = peer.sessions.popitem(last=False)
            self.by_idx.pop(old_idx, None)
        peer.last_ts, peer.endpoint, peer.last_handshake = ts, addr, time.time()
        peer.transport_route = transport_route
        peer.protocol, peer.control_seq, peer.control_inbox = 1, 0, contracts.Inbox()
        self._refresh_known()
        self._save_hwm()
        self.by_idx[sess.local_idx] = (peer, sess)
        self._send_peer(reply, peer)
        self.traffic["handshakesAccepted"] += 1
        emit("vpn", "peer.handshake", peer=peer.name)
        log.info("handshake con %s (%s) desde %s", peer.name, peer.ip, addr[0])

    def _send_control(self, peer, kind, body):
        if not peer.session or peer.protocol < 2:
            return
        payload = contracts.encode(kind, body, peer.control_seq)
        peer.control_seq += 1
        self._send_peer(peer.session.encrypt(payload, crypto.MSG_CTRL), peer)

    def _control(self, entry, data, addr, transport_route=None):
        peer, session = entry
        try:
            kind, payload = session.decrypt_frame(data)
            if kind != crypto.MSG_CTRL:
                raise crypto.HandshakeError("se esperaba un frame de control")
            message = contracts.decode(payload)
            if not peer.control_inbox.accept(message):
                return
        except (crypto.HandshakeError, contracts.ContractError):
            self.traffic["decryptRejected"] += 1
            return
        peer.endpoint, peer.transport_route = addr, transport_route
        if message["type"] == "FlowStats":
            body = message["body"]
            flow_id = body.get("flow_id")
            if not isinstance(flow_id, str) or not 1 <= len(flow_id) <= 64:
                return
            # Keep only the latest bounded observation; never let attribution affect forwarding.
            peer.flow_stats[flow_id] = dict(body)
            peer.flow_stats.move_to_end(flow_id)
            while len(peer.flow_stats) > 1024:
                peer.flow_stats.popitem(last=False)
            return
        if message["type"] != "ClientHello":
            return
        body = message["body"]
        if body.get("device_id") != peer.device_id or body.get("credential_version", 1) != peer.credential_version:
            return
        versions = body.get("versions", [1])
        capabilities = body.get("capabilities", [])
        if not isinstance(versions, list) or not isinstance(capabilities, list):
            return
        try:
            version, common = contracts.negotiate([1, 2], versions, ["control.v1", "health"], capabilities)
        except contracts.ContractError:
            self._send_control(peer, "Error", {"code": "no_compatible_protocol"})
            return
        peer.protocol = version
        self._send_control(peer, "ServerHello", {
            "version": version,
            "capabilities": common,
            "ref": "vpn4hound-server",
        })

    def _data(self, entry, data, addr, transport_route=None) -> None:
        peer, sess = entry
        try:
            pkt = sess.decrypt(data)
        except crypto.HandshakeError:
            self.traffic["decryptRejected"] += 1
            return
        if peer.endpoint != addr:
            peer.endpoint = addr  # roaming: solo tras autenticar
            self._refresh_known()
        peer.transport_route = transport_route
        if not pkt:  # keepalive
            return
        info = parse_packet(pkt)
        if not info:
            self.traffic["invalidIpv4" if pkt[0] >> 4 == 4 else "invalidIpv6"] += 1
            return
        if info.src.packed not in {peer.ip_raw, peer.ip6_raw}:  # anti-spoofing per family
            self.traffic["spoofRejected"] += 1
            log.warning("origen falsificado de %s: %s", peer.name, info.src)
            return
        allowed, why = self.policy.decide(peer.name, pkt)
        peer.policy_decision = {"allowed": allowed, "reason": why, "version": self.policy.policy.version}
        if not allowed:
            self.traffic["policyDropped"] += 1
            return
        peer.rx += len(pkt)
        self._observe_packet(pkt, outbound=True)
        self._mirror(pkt, str(info.src), str(info.dst))
        try:
            os.write(self.tun_fd, pkt)
        except (BlockingIOError, OSError):
            self.traffic["tunWriteDropped"] += 1

    # --- TUN -> peer
    def on_tun(self, pkt: bytes) -> None:
        self.traffic["tunReceived"] += 1
        info = parse_packet(pkt)
        peer = self.by_ip.get(info.dst.packed) if info else None
        if not peer or not peer.session or not peer.endpoint:
            self.traffic["unroutableTun"] += 1
            return
        try:
            self._send_peer(peer.session.encrypt(pkt), peer)
        except crypto.HandshakeError:
            return
        peer.tx += len(pkt)
        self._observe_packet(pkt, outbound=False)
        self._mirror(pkt, str(info.src), str(info.dst))

    def _send_peer(self, packet, peer):
        if peer.transport_route is not None:
            # Preserve the authenticated transport's ingress/source address.
            # An explicit output interface avoids a same-host CLI's local
            # policy table routing our UDP transport back into its own TUN.
            ancillary = peer.transport_route if isinstance(peer.transport_route, tuple) else (socket.IPPROTO_IP, IP_PKTINFO, peer.transport_route)
            self.sock.sendmsg([packet], [ancillary], 0, peer.endpoint)
        else:
            self.sock.sendto(packet, peer.endpoint)

    def _receive_udp(self):
        data, ancillary, flags, address = self.sock.recvmsg(65535, socket.CMSG_SPACE(20))
        if flags & (socket.MSG_TRUNC | socket.MSG_CTRUNC):
            raise ValueError("Truncated UDP transport or interface metadata")
        for level, kind, info in ancillary:
            if level == socket.IPPROTO_IP and kind == IP_PKTINFO and len(info) >= 12:
                interface, local, _destination = struct.unpack("=I4s4s", info[:12])
                # Local peers already use the local routing table. Keep the
                # addressed source IP instead of forcing loopback's 127/8.
                if interface == self.loopback_index:
                    interface = 0
                return data, address, struct.pack("=I4s4s", interface, local, bytes(4))
            if level == socket.IPPROTO_IPV6 and kind == IPV6_PKTINFO and len(info) >= 20:
                local, interface = struct.unpack("=16sI", info[:20])
                if interface == self.loopback_index:
                    interface = 0
                return data, address, (socket.IPPROTO_IPV6, IPV6_PKTINFO, struct.pack("=16sI", local, interface))
        raise ValueError("Missing UDP transport interface metadata")

    def _observe_packet(self, pkt, *, outbound):
        """Port/flag counts only: no addresses, DNS names, bodies or keys."""
        info = parse_packet(pkt)
        if not info or info.transport_offset is None:
            return
        offset = info.transport_offset
        if info.protocol == 17 and len(pkt) >= offset + 12:
            src = int.from_bytes(pkt[offset:offset + 2], "big")
            dst = int.from_bytes(pkt[offset + 2:offset + 4], "big")
            response = bool(pkt[offset + 10] & 0x80)
            if outbound and dst == 53 and not response:
                self.traffic["dnsQueries"] += 1
            elif not outbound and src == 53 and response:
                self.traffic["dnsReplies"] += 1
        elif info.protocol == 6 and len(pkt) >= offset + 14:
            flags = pkt[offset + 13]
            if outbound and flags & 0x02 and not flags & 0x10:
                self.traffic["tcpSyn"] += 1
            elif not outbound and flags & 0x12 == 0x12:
                self.traffic["tcpSynAck"] += 1
        elif not outbound and info.protocol in (1, 58) and len(pkt) >= offset + 1 and pkt[offset] in (1, 2, 3, 4, 11, 12):
            self.traffic["icmpErrors"] += 1

    def _mirror(self, pkt: bytes, src_ip: str, dst_ip: str) -> None:
        if self.mirror_fd is None:
            return
        frame = tun.mirror_frame(pkt, src_ip, dst_ip)
        self.evidence.add(frame)
        try:
            os.write(self.mirror_fd, frame)
            self.traffic["mirrorWritten"] += 1
        except (BlockingIOError, OSError):
            self.traffic["mirrorDropped"] += 1  # never hold up the tunnel

    def status(self) -> dict:
        now = time.time()
        return {"updated": now, "started": self.started, "pid": os.getpid(), "role": "server", "network_namespace": self.network_namespace, "network": dict(self.network_info),
                "handshake": {"protocol": crypto.PROTO.decode(), "kem": crypto.KEM, "postQuantum": True},
                "traffic": dict(self.traffic), "policy": self.policy.status(),
                "dns": {"enabled": self.dns is not None, "error": self.dns_error, **(self.dns.status() if self.dns else {})}, "capture": {"pid": self.capture.pid if self.capture else None,
                "exitCode": self.capture.poll() if self.capture else None, "database": str(packet_db())}, "peers": [
            {"name": p.name, "ip": p.ip, "ip6": p.ip6, "families": [4] + ([6] if p.ip6 else []),
             "endpoint": p.endpoint[0] if p.endpoint else None,
             "transportFamily": 6 if p.endpoint and ":" in p.endpoint[0] else 4 if p.endpoint else None,
             "protocol": p.protocol,
             "last_handshake": p.last_handshake, "rx": p.rx, "tx": p.tx,
             "attribution": {"flowCount": len(p.flow_stats)}, "policyDecision": p.policy_decision,
             "online": bool(p.last_handshake and now - p.last_handshake < ONLINE_SECS)}
            for p in self.peers.values()]}

    def write_status(self) -> None:
        tmp = os.path.join(private_run_dir(), "status.json.tmp")
        fd = os.open(tmp, os.O_WRONLY | os.O_CREAT | os.O_TRUNC | os.O_NOFOLLOW, 0o600)
        os.fchmod(fd, 0o600)  # a stale 0644 temp file from an older version keeps its mode otherwise
        with os.fdopen(fd, "w") as f:
            json.dump(self.status(), f)
        user = invoking_user()
        if user:  # peers/endpoints/paths: readable by root and by the operator who started the server only
            _chown(tmp, user[0])
        os.replace(tmp, os.path.join(os.path.dirname(tmp), "status.json"))

    def _drain(self, source: str) -> None:
        for _ in range(64):
            try:
                if source == "udp":
                    self.on_udp(*self._receive_udp())
                else:
                    self.on_tun(os.read(self.tun_fd, 65535))
            except BlockingIOError:
                return
            except Exception:  # un paquete defectuoso nunca debe tumbar el servidor
                log.exception("error procesando paquete (%s)", source)

    def loop(self, stop, reload_config=None) -> None:
        sel = selectors.DefaultSelector()
        sel.register(self.sock, selectors.EVENT_READ, "udp")
        sel.register(self.tun_fd, selectors.EVENT_READ, "tun")
        next_status = next_event = 0.0
        capture_exit = None
        while not stop():
            for key, _ in sel.select(1.0):
                self._drain(key.data)
            if time.monotonic() >= next_status:
                next_status = time.monotonic() + 3
                try:
                    if reload_config:
                        self.reload_peers(reload_config())
                    self.write_status()
                    self.evidence.tick()
                    self.load_policy()
                    self.load_dns()
                    if time.monotonic() >= next_event:
                        next_event = time.monotonic() + 15
                        emit("vpn", "traffic.summary", rx=sum(p.rx for p in self.peers.values()), tx=sum(p.tx for p in self.peers.values()), **self.traffic)
                    if self.capture is not None and self.capture.poll() is not None and capture_exit is None:
                        capture_exit = self.capture.poll()
                        emit("vpn", "capture.exited", "ERROR", exitCode=capture_exit)
                except (OSError, ValueError) as exc:
                    log.warning("no se pudo escribir status: %s", exc)


def invoking_user() -> tuple[int, str] | None:
    """(uid, home) del usuario real detrás de sudo, o None si se corre como root puro."""
    import pwd
    # The desktop launcher elevates through Polkit and forwards the invoking
    # uid under this project-specific name.  Keep the sudo/legacy names for
    # the CLI, but prefer the explicit desktop handoff so the root VPN server
    # can still start the capture service owned by the desktop user.
    uid = (
        os.environ.get("SNIFF4HOUND_INVOKING_UID")
        or os.environ.get("SUDO_UID")
        or os.environ.get("VPN4HOUND_UID")
    )
    if not uid or not uid.isdigit() or int(uid) == 0:
        return None
    return int(uid), pwd.getpwuid(int(uid)).pw_dir


def _chown(path: str, uid: int) -> None:
    try:
        os.chown(path, uid, -1)
    except OSError:  # p. ej. dentro de un user namespace (pruebas): el dueño ya es el correcto
        pass


def start_capture(cfg: dict, network_namespace=None):
    """Lanza el proceso de captura (root) sobre el espejo; su socket/token quedan para el usuario real."""
    import secrets
    import subprocess
    import sys
    user = invoking_user()
    uid, home = user if user else (os.geteuid(), os.path.expanduser("~"))
    run = private_run_dir()
    token = os.path.join(run, "capture.token")
    fd = os.open(token, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
    with os.fdopen(fd, "w") as f:
        f.write(secrets.token_urlsafe(32))
    _chown(token, uid)
    database = packet_db()
    data = str(database.parent)
    os.makedirs(data, exist_ok=True)
    _chown(data, uid)
    env = {**os.environ, "SNIFF4HOUND_IPC_SOCKET": os.path.join(run, "capture.sock"),
           "SNIFF4HOUND_IPC_TOKEN_FILE": token, "SNIFF4HOUND_IPC_OWNER_UID": str(uid),
           # This token belongs to the VPN server's long-lived capture child.
           # It must remain available so the desktop dashboard can reconnect
           # after a restart; only standalone/admin-relaunch spill files are
           # ephemeral.
           "SNIFF4HOUND_IPC_TOKEN_FILE_EPHEMERAL": "0",
           "SNIFF4HOUND_DATA_DIR": data, "SNIFF4HOUND_DB_PATH": str(database), "VPN4HOUND_SERVER_CAPTURE": "1",
           "SNIFF4HOUND_CAPTURE_INTERFACES": cfg["mirror"], "SNIFF4HOUND_CAPTURE_AUTO_START": "1",
           "SNIFF4HOUND_RUNTIME_MODE": "sniffer", "HOME": home}
    command = [sys.executable, "-I", "-m", "vpn4hound.inspect.capture_service"]
    if network_namespace:
        command = ["ip", "netns", "exec", network_namespace, *command]
    emit("vpn", "capture.starting", interface=cfg["mirror"], namespace=network_namespace)
    return subprocess.Popen(command, env={**env, "PYTHONUNBUFFERED": "1"})


def serve(cfg: dict) -> None:
    if os.geteuid() != 0:
        raise PermissionError("el servidor necesita root (TUN, iptables)")
    crypto.require_pq()
    host, port = config.split_endpoint(cfg["listen"])
    try:
        family = socket.AF_INET6 if ipaddress.ip_address(host).version == 6 else socket.AF_INET
    except ValueError:  # host name; retain the established IPv4 resolver behavior
        family = socket.AF_INET
    sock = socket.socket(family, socket.SOCK_DGRAM)
    if hasattr(sock, "setsockopt"):
        if family == socket.AF_INET6:
            # A wildcard IPv6 listener accepts IPv4-mapped clients too. A
            # concrete IPv6 bind remains IPv6-only by routing semantics.
            if host == "::":
                sock.setsockopt(socket.IPPROTO_IPV6, socket.IPV6_V6ONLY, 0)
            sock.setsockopt(socket.IPPROTO_IPV6, IPV6_RECVPKTINFO, 1)
        else:
            sock.setsockopt(socket.IPPROTO_IP, IP_PKTINFO, 1)
    sock.bind((host, port))
    sock.setblocking(False)
    from .network import recover_crashed
    recovered = recover_crashed()
    if recovered:
        emit("vpn", "network.recovered", "WARNING", rules=recovered["rules"])
        log.warning("Removed resources left by a crashed server: %s", recovered)
    network = ServerNetwork(cfg)
    tun_fd = mirror_fd = capture = None
    try:
        tun_fd, mirror_fd = network.up()
        capture = start_capture(cfg, network.name)
        srv = Server({**cfg, "_network_namespace": network.name, "_network_info": getattr(network, "details", lambda: {})()}, tun_fd, sock, mirror_fd)
        srv.capture = capture
        emit("vpn", "gateway.ready", interface=srv.network_info.get("wan"), namespace=network.name)
        emit("vpn", "service.started", namespace=network.name)
        done = []
        for s in (signal.SIGINT, signal.SIGTERM):
            signal.signal(s, lambda *_: done.append(1))

        def evidence_requested(*_args):
            try:
                requested = json.loads(evidence.request_path().read_text())
                evidence.request_path().unlink()
            except (OSError, ValueError):
                requested = {"reason": "signal without request file"}
            if not srv.evidence.trigger(requested if isinstance(requested, dict) else {}):
                emit("vpn", "evidence.merged", "WARNING")  # an open window already covers this request
        signal.signal(signal.SIGUSR1, evidence_requested)
        if os.environ.get("SNIFF4HOUND_DESKTOP") == "1":
            # Electron owns the pipe. If it closes unexpectedly, do not leave
            # a root VPN process orphaned and holding UDP 51821 forever.
            def watch_desktop_parent():
                try:
                    while sys.stdin.buffer.read(1):
                        pass
                except (OSError, ValueError):
                    pass
                done.append(1)

            threading.Thread(target=watch_desktop_parent, name="vpn4hound-desktop-lifetime", daemon=True).start()
        log.info("Server listening on %s; isolated backend %s. Connect from Vpn4HoundCli. Host default route, policy rules and DNS unchanged.", cfg["listen"], network.name)
        from .config import load
        try:
            srv.loop(lambda: bool(done), reload_config=load)
        finally:
            if srv.dns is not None:
                srv.dns.close()
    finally:
        emit("vpn", "service.stopping")
        if capture is not None:
            capture.terminate()  # capture_service cierra motores y borra su socket al recibir SIGTERM
            try:
                capture.wait(10)
            except Exception:
                capture.kill()
        try:
            network.close()
        finally:
            sock.close()

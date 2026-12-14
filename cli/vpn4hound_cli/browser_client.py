"""Browser-only VPN: host sockets, isolated TUN/routes, SOCKS5 bridge.

The UDP transport and loopback listener are opened BEFORE unshare. New outbound
TCP/DNS sockets are opened AFTER unshare and have only the TUN default route.
No veth, host routes, host DNS changes or host firewall rules are needed.
"""
import ipaddress
import os
import secrets
import select
import signal
import socket
import struct
import sys
import threading
from pathlib import Path

from . import crypto, netlink, platforms, telemetry, tun
from .client import Client, open_transport


def dns_servers(cfg):
    configured = cfg.get("dns", [])
    if isinstance(configured, str):
        configured = [configured]
    if not configured:
        configured = [line.split()[1] for line in Path("/etc/resolv.conf").read_text().splitlines()
                      if line.startswith("nameserver ") and len(line.split()) >= 2]
    servers = []
    for value in configured:
        try:
            address = ipaddress.ip_address(value)
            if not address.is_loopback and not address.is_unspecified:
                servers.append(str(address))
        except ValueError:  # ip_address() raises plain ValueError for names
            pass
    # A host-local DNS stub is unreachable in the isolated namespace. These
    # fallback resolvers are contacted ONLY through the VPN, never from the host.
    return servers or ["1.1.1.1", "9.9.9.9"]


def resolve_ip(host, resolvers):
    try:
        return str(ipaddress.ip_address(host))
    except ValueError:  # ip_address() raises plain ValueError for names
        pass
    labels = host.rstrip(".").encode("idna").split(b".")
    if not labels or any(not label or len(label) > 63 for label in labels) or len(host) > 253:
        raise OSError("invalid DNS name")
    ident = secrets.token_bytes(2)
    query_name = b"".join(bytes([len(label)]) + label for label in labels) + b"\x00"

    def skip_name(data, offset):
        for _ in range(128):
            n = data[offset]
            if n & 0xC0 == 0xC0:
                return offset + 2
            offset += n + 1
            if n == 0:
                return offset
        raise ValueError("invalid DNS name")

    for qtype, size, constructor in ((1, 4, ipaddress.IPv4Address), (28, 16, ipaddress.IPv6Address)):
        query = ident + b"\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00" + query_name + struct.pack("!HH", qtype, 1)
        for resolver in resolvers:
            try:
                resolver_ip = ipaddress.ip_address(resolver)
                family = socket.AF_INET6 if resolver_ip.version == 6 else socket.AF_INET
                endpoint = (resolver, 53, 0, 0) if family == socket.AF_INET6 else (resolver, 53)
                with socket.socket(family, socket.SOCK_DGRAM) as query_socket:
                    query_socket.settimeout(4)
                    query_socket.connect(endpoint)
                    query_socket.send(query)
                    data = query_socket.recv(4096)
                if data[:2] != ident or len(data) < 12 or data[3] & 15 or not data[2] & 128:
                    continue
                questions, answers = struct.unpack_from("!HH", data, 4)
                offset = 12
                for _ in range(questions):
                    offset = skip_name(data, offset) + 4
                for _ in range(answers):
                    offset = skip_name(data, offset)
                    kind, cls, _ttl, record_size = struct.unpack_from("!HHIH", data, offset)
                    offset += 10
                    if kind == qtype and cls == 1 and record_size == size:
                        return str(constructor(data[offset:offset + size]))
                    offset += record_size
            except (OSError, ValueError, IndexError, struct.error):
                continue
    raise OSError("DNS lookup through VPN failed")


def resolve_ipv4(host, resolvers):
    target = resolve_ip(host, resolvers)
    if ipaddress.ip_address(target).version != 4:
        raise OSError("DNS returned no IPv4 address")
    return target


def read_exact(sock, length):
    data = b""
    while len(data) < length:
        block = sock.recv(length - len(data))
        if not block:
            raise ConnectionError("connection closed")
        data += block
    return data


def socks_connection(conn, resolvers, online, stopped):
    with conn:
        conn.settimeout(10)
        try:
            version, count = read_exact(conn, 2)
            methods = read_exact(conn, count)
            if version != 5 or 0 not in methods:
                conn.sendall(b"\x05\xff")
                return
            conn.sendall(b"\x05\x00")
            version, cmd, reserved, kind = read_exact(conn, 4)
            if version != 5 or cmd != 1 or reserved or not online():
                raise OSError("VPN not connected or unsupported SOCKS command")
            if kind == 1:
                host = socket.inet_ntoa(read_exact(conn, 4))
            elif kind == 4:
                host = socket.inet_ntop(socket.AF_INET6, read_exact(conn, 16))
            elif kind == 3:
                host = read_exact(conn, read_exact(conn, 1)[0]).decode("ascii")
            else:
                conn.sendall(b"\x05\x08\x00\x01" + bytes(6))
                return
            port = struct.unpack("!H", read_exact(conn, 2))[0]
            target = resolve_ip(host, resolvers)
            # Loopback in this namespace is not the server/host loopback.
            if ipaddress.ip_address(target).is_loopback or ipaddress.ip_address(target).is_unspecified:
                raise OSError("destination unavailable in the isolated VPN")
            with socket.create_connection((target, port), timeout=10) as upstream:
                conn.sendall(b"\x05\x00\x00\x01" + bytes(6))
                conn.settimeout(10)
                upstream.settimeout(10)
                while not stopped() and online():
                    ready, _, _ = select.select([conn, upstream], [], [], 1)
                    for source in ready:
                        block = source.recv(65536)
                        if not block:
                            return
                        (upstream if source is conn else conn).sendall(block)
        except (OSError, UnicodeError, ValueError):
            try:
                conn.sendall(b"\x05\x01\x00\x01" + bytes(6))
            except OSError:
                pass


def connect_browser(cfg):
    crypto.require_pq()
    platforms.require("socks")
    if os.geteuid() != 0:
        raise PermissionError("The isolated SOCKS client requires Linux and root for TUN setup.")
    resolvers = dns_servers(cfg)
    transport, _server_ip = open_transport(cfg)
    listener = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    tun_fd = None
    stopped = threading.Event()
    try:
        listener.bind(("127.0.0.1", 0))
        listener.listen(64)
        listener.settimeout(1)
        proxy_port = listener.getsockname()[1]
        try:
            os.unshare(os.CLONE_NEWNET)
        except OSError as exc:
            raise PermissionError("Cannot create isolated network; check Linux namespace support.") from exc
        netlink.set_link("lo")
        tun_fd = tun.open_tun(cfg["iface"], cfg["address"], cfg["mtu"], cfg.get("address6"))
        netlink.default_route(True, cfg["iface"], netlink.MAIN)
        if cfg.get("address6"):
            netlink.default_route(True, cfg["iface"], netlink.MAIN, family=6)
        events = telemetry.Telemetry()

        def report(status, details):
            events.emit("STATE", {"status": status, "proxyPort": proxy_port, "isolated": True, **details}, critical=True)

        def report_health(health):
            events.emit("HEALTH", {**health, "telemetryDropped": dict(events.dropped), "logsDropped": telemetry.dropped_logs()})

        client = Client(cfg, tun_fd, transport, on_state=report, on_health=report_health)
        for sig in (signal.SIGINT, signal.SIGTERM):
            signal.signal(sig, lambda *_: stopped.set())

        def parent_lifetime():
            try:
                while sys.stdin.buffer.read(1):
                    pass
            except (OSError, ValueError):
                pass
            stopped.set()

        slots = threading.BoundedSemaphore(64)

        def handle(conn):
            try:
                socks_connection(conn, resolvers, lambda: client.session is not None, stopped.is_set)
            finally:
                slots.release()

        def accept():
            while not stopped.is_set():
                try:
                    conn, _addr = listener.accept()
                except socket.timeout:
                    continue
                except OSError:
                    return
                if not slots.acquire(blocking=False):
                    conn.close()
                    continue
                threading.Thread(target=handle, args=(conn,), daemon=True).start()

        # No privileged work remains; keep the already-open UDP/listener/TUN
        # descriptors but serve browser sockets as the invoking desktop user.
        uid = int(os.environ.get("SUDO_UID", "0"))
        gid = int(os.environ.get("SUDO_GID", str(uid)))
        if uid:
            os.setgroups([])
            os.setgid(gid)
            os.setuid(uid)
        threading.Thread(target=parent_lifetime, daemon=True).start()
        threading.Thread(target=accept, daemon=True).start()
        try:
            client.loop(stopped.is_set)
        finally:
            events.close()
    finally:
        stopped.set()
        listener.close()
        transport.close()
        if tun_fd is not None:
            os.close(tun_fd)

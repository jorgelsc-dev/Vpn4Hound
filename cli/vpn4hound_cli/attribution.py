"""Best-effort Linux flow attribution kept outside the packet hot path."""
from dataclasses import dataclass, asdict
import hashlib
import ipaddress
import os
from pathlib import Path
import queue
import socket
import struct
import threading
import time


@dataclass(frozen=True)
class Flow:
    src: str
    dst: str
    protocol: str
    src_port: int
    dst_port: int

    @property
    def flow_id(self) -> str:
        return hashlib.sha256(repr(self).encode()).hexdigest()[:24]


def parse_ipv4(packet: bytes) -> Flow | None:
    if len(packet) < 20 or packet[0] >> 4 != 4:
        return None
    header = (packet[0] & 0x0F) * 4
    total = int.from_bytes(packet[2:4], "big")
    if header < 20 or total < header or total > len(packet) or int.from_bytes(packet[6:8], "big") & 0x1FFF:
        return None
    protocol = {6: "tcp", 17: "udp"}.get(packet[9])
    if not protocol or len(packet) < header + 4:
        return None
    return Flow(str(ipaddress.IPv4Address(packet[12:16])), str(ipaddress.IPv4Address(packet[16:20])),
                protocol, int.from_bytes(packet[header:header + 2], "big"),
                int.from_bytes(packet[header + 2:header + 4], "big"))


def _proc_endpoint(value: str) -> tuple[str, int]:
    address, port = value.split(":")
    packed = struct.pack("<I", int(address, 16))
    return str(ipaddress.IPv4Address(packed)), int(port, 16)


def _socket_inodes(flow: Flow) -> set[str]:
    wanted = {(flow.src, flow.src_port, flow.dst, flow.dst_port),
              (flow.dst, flow.dst_port, flow.src, flow.src_port)}
    inodes = set()
    for name in ("tcp", "udp"):
        try:
            lines = Path(f"/proc/net/{name}").read_text().splitlines()[1:]
        except OSError:
            continue
        for line in lines:
            fields = line.split()
            if len(fields) <= 11:
                continue
            try:
                local_ip, local_port = _proc_endpoint(fields[1])
                remote_ip, remote_port = _proc_endpoint(fields[2])
            except (ValueError, IndexError, OSError):
                continue
            if (local_ip, local_port, remote_ip, remote_port) in wanted and fields[9].isdigit():
                inodes.add(fields[9])
    return inodes


def _process_for_inode(inodes: set[str]) -> dict:
    if not inodes:
        return {"process": "unknown", "confidence": 0.0}
    matches = []
    for proc in Path("/proc").glob("[0-9]*"):
        try:
            for fd in (proc / "fd").iterdir():
                if os.readlink(fd) not in {f"socket:[{inode}]" for inode in inodes}:
                    continue
                pid = int(proc.name)
                exe = os.readlink(proc / "exe")
                stat = (proc / "status").read_text().splitlines()
                uid = next((line.split()[1] for line in stat if line.startswith("Uid:")), None)
                stat_line = (proc / "stat").read_text()
                stat_fields = stat_line[stat_line.rfind(")") + 1:].split()
                parent_pid = int(stat_fields[1]) if len(stat_fields) > 1 else None
                parent_exe = "unknown"
                if parent_pid:
                    try:
                        parent_exe = Path(os.readlink(f"/proc/{parent_pid}/exe")).name or "unknown"
                    except OSError:
                        pass
                namespace = os.readlink(proc / "ns/net")
                digest = None
                try:
                    if Path(exe).stat().st_size <= 32 * 1024 * 1024:
                        hasher = hashlib.sha256()
                        with open(exe, "rb") as executable:
                            for chunk in iter(lambda: executable.read(1024 * 1024), b""):
                                hasher.update(chunk)
                        digest = hasher.hexdigest()
                except (OSError, PermissionError):
                    pass
                matches.append({"process": Path(exe).name or "unknown", "pid": pid,
                                "uid": int(uid) if uid else None, "parent_pid": parent_pid,
                                "parent_process": parent_exe, "namespace": namespace,
                                "executable": exe, "executable_sha256": digest})
                break
        except (OSError, ValueError):
            continue
    if not matches:
        return {"process": "unknown", "confidence": 0.0}
    if len(matches) == 1:
        return {**matches[0], "confidence": 1.0}
    return {"process": "shared", "processes": matches, "confidence": 0.5}


class Attributor:
    def __init__(self, ttl=2.0, max_entries=1024):
        self.ttl, self.max_entries = ttl, max_entries
        self.cache = {}

    def lookup(self, flow: Flow, now=None) -> dict:
        now = time.monotonic() if now is None else now
        cached = self.cache.get(flow)
        if cached and cached[0] > now:
            return cached[1]
        result = {"flow_id": flow.flow_id, **asdict(flow), **_process_for_inode(_socket_inodes(flow)),
                  "expires_at": time.time() + self.ttl}
        if len(self.cache) >= self.max_entries:
            self.cache.pop(next(iter(self.cache)))
        self.cache[flow] = (now + self.ttl, result)
        return result

    def invalidate(self, flow: Flow) -> None:
        self.cache.pop(flow, None)


class Worker:
    """Bounded producer/consumer; submit never waits for /proc."""

    def __init__(self, callback, maxsize=256):
        self.callback, self.queue = callback, queue.Queue(maxsize)
        self.stop = threading.Event()
        self.attributor = Attributor()
        self.thread = threading.Thread(target=self._run, name="flow-attribution", daemon=True)
        self.thread.start()

    def submit(self, packet):
        try:
            self.queue.put_nowait(packet)
        except queue.Full:
            return False
        return True

    def _run(self):
        while not self.stop.is_set():
            try:
                packet = self.queue.get(timeout=0.2)
            except queue.Empty:
                continue
            flow = parse_ipv4(packet)
            if flow:
                try:
                    self.callback(self.attributor.lookup(flow))
                except Exception:
                    # Attribution is advisory and must never terminate the worker.
                    continue

    def close(self):
        self.stop.set()
        self.thread.join(1)

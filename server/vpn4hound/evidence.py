"""PCAP evidence from the server's mirror frames, with a SHA-256 manifest kept apart from configuration and keys.

The VPN server keeps a bounded ring of recent mirror frames (Ethernet, as written to the TAP). An operator request
(`request()`: request file + SIGUSR1) seals 30 s before and 60 s after the trigger into
`$VPN4HOUND_DATA/evidence/<id>.pcap` plus `<id>.json`. Reading back is offline only: nothing here opens a socket.
"""
import collections
import hashlib
import json
import os
import re
import signal
import struct
import threading
import time
from pathlib import Path

from .tunnel.packet import parse_packet

PRE, POST = 30, 60
RING_FRAMES = 8192  # ~11 MiB at the default MTU; overflow is reported as truncation, never hidden
SNAPLEN = 65535
KEEP, QUOTA = 50, 512 * 1024 * 1024
ADMIN_RESERVE = 0.2      # last 20 % of captures/bytes is reserved for admin-triggered captures
ACTOR_INTERVAL = 600     # one non-admin request per actor every 10 minutes
_last_request = {}
_ID = re.compile(r"[0-9]{8}T[0-9]{6}-[0-9a-f]{8}\Z")


def directory() -> Path:
    return Path(os.environ.get("VPN4HOUND_DATA", "/var/lib/vpn4hound")) / "evidence"


def request_path() -> Path:
    return Path(os.environ.get("VPN4HOUND_RUN", "/run/vpn4hound")) / "evidence-request.json"


def pcap_bytes(frames) -> bytes:
    """Classic libpcap, microsecond timestamps, LINKTYPE_ETHERNET."""
    out = [struct.pack("<IHHiIII", 0xA1B2C3D4, 2, 4, 0, 0, SNAPLEN, 1)]
    for ts, frame in frames:
        seconds, micros = int(ts), int((ts % 1) * 1_000_000)
        data = frame[:SNAPLEN]
        out.append(struct.pack("<IIII", seconds, micros, len(data), len(frame)) + data)
    return b"".join(out)


def read_pcap(data: bytes) -> list[tuple[float, bytes]]:
    """Offline parse of a sealed file (used by verify/replay); raises ValueError on a malformed capture."""
    if len(data) < 24 or struct.unpack_from("<I", data)[0] != 0xA1B2C3D4:
        raise ValueError("Not a little-endian microsecond PCAP file.")
    frames, offset = [], 24
    while offset < len(data):
        if offset + 16 > len(data):
            raise ValueError("Truncated PCAP record header.")
        seconds, micros, caplen, _length = struct.unpack_from("<IIII", data, offset)
        offset += 16
        if caplen > SNAPLEN or offset + caplen > len(data):
            raise ValueError("Truncated PCAP record.")
        frames.append((seconds + micros / 1_000_000, data[offset:offset + caplen]))
        offset += caplen
    return frames


def pcapng_bytes(frames) -> bytes:
    """PCAPNG section/interface plus Enhanced Packet Blocks (microsecond timestamps)."""
    blocks = [struct.pack("<IIIHHqI", 0x0A0D0D0A, 28, 0x1A2B3C4D, 1, 0, -1, 28),
              struct.pack("<IIHHII", 1, 20, 1, 0, SNAPLEN, 20)]
    for ts, frame in frames:
        data = frame[:SNAPLEN]
        stamp = int(ts * 1_000_000)
        padding = bytes((-len(data)) % 4)
        total = 32 + len(data) + len(padding)
        blocks.append(struct.pack("<IIIIIII", 6, total, 0, stamp >> 32, stamp & 0xFFFFFFFF,
                                  len(data), len(frame)) + data + padding + struct.pack("<I", total))
    return b"".join(blocks)


def read_pcapng(data: bytes) -> list[tuple[float, bytes]]:
    if len(data) < 48 or struct.unpack_from("<III", data)[:3] != (0x0A0D0D0A, 28, 0x1A2B3C4D):
        raise ValueError("Invalid little-endian PCAPNG section.")
    frames, offset = [], 28
    while offset < len(data):
        if offset + 12 > len(data):
            raise ValueError("Truncated PCAPNG block.")
        kind, size = struct.unpack_from("<II", data, offset)
        if size < 12 or size % 4 or offset + size > len(data) or struct.unpack_from("<I", data, offset + size - 4)[0] != size:
            raise ValueError("Invalid PCAPNG block length.")
        if kind == 6:
            if size < 32:
                raise ValueError("Truncated PCAPNG packet block.")
            _iface, high, low, captured, _original = struct.unpack_from("<IIIII", data, offset + 8)
            if captured > SNAPLEN or 28 + captured + 4 > size:
                raise ValueError("Invalid PCAPNG captured length.")
            frames.append((((high << 32) | low) / 1_000_000, data[offset + 28:offset + 28 + captured]))
        offset += size
    return frames


def read_capture(data: bytes, fmt: str) -> list[tuple[float, bytes]]:
    return read_pcapng(data) if fmt == "pcapng" else read_pcap(data)


def _packet(frame: bytes):
    if len(frame) < 15 or frame[12:14] not in (b"\x08\x00", b"\x86\xdd"):
        return None
    return parse_packet(frame[14:])


def _select(frames, request):
    peer_ip, flow = request.get("peer_ip"), request.get("flow") or {}
    selected = []
    for ts, frame in frames:
        info = _packet(frame)
        if peer_ip and (not info or peer_ip not in {str(info.src), str(info.dst)}):
            continue
        if flow:
            if not info or any(flow.get(key) is not None and flow[key] != value for key, value in
                               (("src", str(info.src)), ("dst", str(info.dst)), ("proto", info.protocol))):
                continue
            if flow.get("port") is not None:
                offset = info.transport_offset
                if offset is None or len(frame) < 14 + offset + 4 or flow["port"] not in {
                        int.from_bytes(frame[14 + offset:16 + offset], "big"),
                        int.from_bytes(frame[16 + offset:18 + offset], "big")}:
                    continue
        if request.get("redaction") == "payload" and info and info.transport_offset is not None:
            start = 14 + info.transport_offset
            if info.protocol == 6 and len(frame) >= start + 13:
                header = max(20, (frame[start + 12] >> 4) * 4)
            else:
                header = 8
            frame = frame[:start + header] + bytes(max(0, len(frame) - start - header))
        selected.append((ts, frame))
    return selected


class Recorder:
    """Lives in the server loop: O(1) append per mirrored frame, sealing runs in a thread."""

    def __init__(self):
        self.ring = collections.deque(maxlen=RING_FRAMES)
        self.overflowed_since = 0.0  # time of the newest frame pushed out of the ring
        self.pending = []  # at most one (trigger time, request dict); overlapping requests merge into it
        self.sealing = None

    def add(self, frame: bytes) -> None:
        if len(self.ring) == self.ring.maxlen:
            self.overflowed_since = self.ring[0][0]
        self.ring.append((time.time(), frame))

    def trigger(self, request: dict) -> bool:
        """False when a capture window is already open: the running one covers it, nothing new is sealed."""
        if self.pending:
            return False
        self.pending.append((time.time(), request))
        return True

    def tick(self, now=None) -> None:
        now = time.time() if now is None else now
        if not self.pending or now < self.pending[0][0] + POST or (self.sealing and self.sealing.is_alive()):
            return
        when, request = self.pending.pop()
        frames = [f for f in self.ring if when - PRE <= f[0] <= when + POST]
        truncated = self.overflowed_since >= when - PRE  # frames inside the window were evicted
        self.sealing = threading.Thread(target=_seal_logged, args=(frames, when, request, truncated), daemon=True)
        self.sealing.start()  # single worker: one seal at a time


def _seal_logged(*args) -> None:
    try:
        seal(*args)
    except (OSError, ValueError) as exc:
        from .diagnostics import emit
        emit("vpn", "evidence.refused", "ERROR", errorType=type(exc).__name__)


def _check_quota(admin: bool, extra: int = 0) -> None:
    """Never rotates earlier evidence out; non-admins cannot consume the admin reserve. Refusals alert loudly."""
    count, used = _usage()
    share = 1.0 if admin else 1.0 - ADMIN_RESERVE
    if count >= KEEP * share or used + extra > QUOTA * share:
        from .diagnostics import emit
        emit("vpn", "evidence.quota_reached", "ERROR", running=admin)
        raise ValueError("Evidence quota reached" + ("" if admin else " for non-admin captures (the rest is reserved for admins)")
                         + "; an admin must review and delete old captures.")


def _usage() -> tuple[int, int]:
    items = list_evidence()
    return len(items), sum(item.get("bytes", 0) for item in items)


def seal(frames, when: float, request: dict, truncated: bool) -> dict:
    fmt = request.get("format", "pcap")
    if fmt not in {"pcap", "pcapng"} or request.get("redaction", "none") not in {"none", "payload"}:
        raise ValueError("Evidence format/redaction is invalid.")
    frames = _select(frames, request)
    data = pcapng_bytes(frames) if fmt == "pcapng" else pcap_bytes(frames)
    _check_quota(request.get("role") == "admin", len(data))
    digest = hashlib.sha256(data).hexdigest()
    ident = time.strftime("%Y%m%dT%H%M%S", time.gmtime(when)) + "-" + digest[:8]
    target = directory()
    target.mkdir(parents=True, exist_ok=True, mode=0o700)
    manifest = {"id": ident, "sha256": digest, "bytes": len(data), "packets": len(frames), "trigger": when,
                "window": [when - PRE, when + POST], "first": frames[0][0] if frames else None,
                "last": frames[-1][0] if frames else None, "truncated": truncated, "source": "server mirror (all peers)",
                "linktype": "ETHERNET", "reason": str(request.get("reason", ""))[:200],
                "operator": str(request.get("operator", ""))[:64], "format": fmt,
                "filter": {key: request[key] for key in ("peer", "peer_ip", "flow") if request.get(key)},
                "alertId": request.get("alert_id"), "policyVersion": request.get("policy_version"),
                "redaction": "payload zeroed" if request.get("redaction") == "payload" else "none: raw frames may contain secrets"}
    for name, payload in ((f"{ident}.{fmt}", data), (f"{ident}.json", json.dumps(manifest, indent=2).encode())):
        fd = os.open(target / name, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW, 0o600)
        with os.fdopen(fd, "wb") as f:
            f.write(payload)
            f.flush()
            os.fsync(f.fileno())
    return manifest


def delete(ident: str) -> dict:
    """Admin-only (destructive, audited by the panel). The manifest goes last so a crash never orphans a capture."""
    if not isinstance(ident, str) or not _ID.fullmatch(ident) or not (directory() / f"{ident}.json").is_file():
        raise ValueError("Unknown evidence id.")
    manifest = json.loads((directory() / f"{ident}.json").read_text())
    (directory() / f"{ident}.{manifest.get('format', 'pcap')}").unlink(missing_ok=True)
    (directory() / f"{ident}.json").unlink()
    return {"ok": True, "deleted": ident}


def list_evidence() -> list[dict]:
    if not directory().is_dir():
        return []
    items = []
    for path in directory().glob("*.json"):
        try:
            items.append(json.loads(path.read_text()))
        except (OSError, ValueError):
            continue
    return sorted(items, key=lambda m: m.get("trigger", 0), reverse=True)


def verify(ident: str) -> tuple[dict, bytes]:
    """(manifest, pcap bytes) if the file still matches its manifest hash; ValueError otherwise."""
    if not isinstance(ident, str) or not _ID.fullmatch(ident):
        raise ValueError("Invalid evidence id.")
    manifest = json.loads((directory() / f"{ident}.json").read_text())
    fmt = manifest.get("format", "pcap")
    data = (directory() / f"{ident}.{fmt}").read_bytes()
    if hashlib.sha256(data).hexdigest() != manifest["sha256"] or len(read_capture(data, fmt)) != manifest["packets"]:
        raise ValueError("Evidence file does not match its manifest (altered or truncated).")
    return manifest, data


def replay(ident: str) -> list[dict]:
    """Isolated replay: re-decodes the sealed frames in memory. It has no output path (no socket, no TUN)."""
    _manifest, data = verify(ident)
    rows = []
    for ts, frame in read_capture(data, _manifest.get("format", "pcap")):
        packet = frame[14:]
        row = {"time": ts, "bytes": len(frame)}
        if len(packet) >= 20 and packet[0] >> 4 == 4:
            row.update(src=".".join(map(str, packet[12:16])), dst=".".join(map(str, packet[16:20])), proto=packet[9])
        rows.append(row)
    return rows


def request(reason: str, operator: str, role: str = "admin", *, peer=None, flow=None, redaction="none",
            format="pcap", alert_id=None) -> dict:
    """Ask the running server (fresh status.json) to seal evidence; returns when it will be ready."""
    try:
        status = json.loads((request_path().parent / "status.json").read_text())
    except (OSError, ValueError):
        status = {}
    if status.get("role") != "server" or not 0 <= time.time() - status.get("updated", 0) < 15:
        raise ValueError("No running VPN server to capture from.")
    _check_quota(role == "admin")
    if role != "admin" and time.time() - _last_request.get(operator, 0) < ACTOR_INTERVAL:
        raise ValueError(f"One capture request per {ACTOR_INTERVAL // 60} minutes for non-admin roles.")
    if request_path().exists():
        raise ValueError("A capture request is already pending.")
    if redaction not in {"none", "payload"} or format not in {"pcap", "pcapng"}:
        raise ValueError("Choose redaction none|payload and format pcap|pcapng.")
    if alert_id is not None and (not isinstance(alert_id, str) or not 1 <= len(alert_id) <= 128):
        raise ValueError("alert_id must contain 1-128 characters.")
    peer_ip = None
    if peer is not None:
        from .tunnel import config
        match = next((item for item in config.load()["peers"] if item["name"] == peer), None)
        if match is None:
            raise ValueError("Unknown evidence peer.")
        peer_ip = match["ip"]
    if flow is not None and (not isinstance(flow, dict) or flow.keys() - {"src", "dst", "proto", "port"}):
        raise ValueError("flow accepts src, dst, proto and port.")
    payload = {"reason": str(reason)[:200], "operator": str(operator)[:64], "role": role,
               "peer": peer, "peer_ip": peer_ip, "flow": flow, "redaction": redaction,
               "format": format, "alert_id": alert_id, "policy_version": (status.get("policy") or {}).get("version")}
    fd = os.open(request_path(), os.O_WRONLY | os.O_CREAT | os.O_TRUNC | os.O_NOFOLLOW, 0o600)
    with os.fdopen(fd, "w") as f:
        json.dump(payload, f)
    _last_request[operator] = time.time()
    os.kill(int(status["pid"]), signal.SIGUSR1)
    return {"ok": True, "readyIn": POST, "message": f"Evidence covers {PRE} s before and {POST} s after now."}

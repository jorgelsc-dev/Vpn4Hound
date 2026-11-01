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
    data = pcap_bytes(frames)
    _check_quota(request.get("role") == "admin", len(data))
    digest = hashlib.sha256(data).hexdigest()
    ident = time.strftime("%Y%m%dT%H%M%S", time.gmtime(when)) + "-" + digest[:8]
    target = directory()
    target.mkdir(parents=True, exist_ok=True, mode=0o700)
    manifest = {"id": ident, "sha256": digest, "bytes": len(data), "packets": len(frames), "trigger": when,
                "window": [when - PRE, when + POST], "first": frames[0][0] if frames else None,
                "last": frames[-1][0] if frames else None, "truncated": truncated, "source": "server mirror (all peers)",
                "linktype": "ETHERNET", "reason": str(request.get("reason", ""))[:200],
                "operator": str(request.get("operator", ""))[:64], "redaction": "none: raw frames may contain secrets"}
    for name, payload in ((f"{ident}.pcap", data), (f"{ident}.json", json.dumps(manifest, indent=2).encode())):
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
    (directory() / f"{ident}.pcap").unlink(missing_ok=True)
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
    data = (directory() / f"{ident}.pcap").read_bytes()
    if hashlib.sha256(data).hexdigest() != manifest["sha256"] or len(read_pcap(data)) != manifest["packets"]:
        raise ValueError("Evidence file does not match its manifest (altered or truncated).")
    return manifest, data


def replay(ident: str) -> list[dict]:
    """Isolated replay: re-decodes the sealed frames in memory. It has no output path (no socket, no TUN)."""
    _manifest, data = verify(ident)
    rows = []
    for ts, frame in read_pcap(data):
        packet = frame[14:]
        row = {"time": ts, "bytes": len(frame)}
        if len(packet) >= 20 and packet[0] >> 4 == 4:
            row.update(src=".".join(map(str, packet[12:16])), dst=".".join(map(str, packet[16:20])), proto=packet[9])
        rows.append(row)
    return rows


def request(reason: str, operator: str, role: str = "admin") -> dict:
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
    fd = os.open(request_path(), os.O_WRONLY | os.O_CREAT | os.O_TRUNC | os.O_NOFOLLOW, 0o600)
    with os.fdopen(fd, "w") as f:
        json.dump({"reason": str(reason)[:200], "operator": str(operator)[:64], "role": role}, f)
    _last_request[operator] = time.time()
    os.kill(int(status["pid"]), signal.SIGUSR1)
    return {"ok": True, "readyIn": POST, "message": f"Evidence covers {PRE} s before and {POST} s after now."}

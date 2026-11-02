"""Change control: stage → validate/simulate → manual activation → 30 s health window → automatic rollback.

The watchdog is a separate process (`Vpn4HoundServer watchdog`), so a change that breaks the panel or the
API is still rolled back. Rollback uses the verified snapshot taken just before activation.
"""
from __future__ import annotations

import hashlib
import json
import os
import socket
import subprocess
import sys
import time
from pathlib import Path

from . import policy, snapshots
from .tunnel import config, dns_service

WINDOW = 30
CHECK_EVERY = 2
VALIDATORS = {"policy.json": policy.compile_policy, "dns.json": dns_service.load_document}


def _dir() -> Path:
    path = config.home() / "staged"
    path.mkdir(mode=0o700, parents=True, exist_ok=True)
    return path


def window_path() -> Path:
    return config.home() / "change-window.json"


def _private(path: Path, payload: dict) -> None:
    tmp = path.with_name(f".{path.name}.tmp")
    fd = os.open(tmp, os.O_WRONLY | os.O_CREAT | os.O_TRUNC | os.O_NOFOLLOW, 0o600)
    with os.fdopen(fd, "w") as f:
        json.dump(payload, f, indent=2)
        f.flush()
        os.fsync(f.fileno())
    os.replace(tmp, path)


def record(entry: dict) -> None:
    """Append-only change history (author, reason, version, hash, result, rollback); never document contents."""
    path = config.home() / "logs" / "changes.ndjson"
    path.parent.mkdir(mode=0o700, parents=True, exist_ok=True)
    fd = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_APPEND | os.O_NOFOLLOW, 0o600)
    with os.fdopen(fd, "a") as f:
        f.write(json.dumps({"time": time.time(), **entry}) + "\n")


def history(limit: int = 100) -> list[dict]:
    path = config.home() / "logs" / "changes.ndjson"
    if not path.is_file():
        return []
    return [json.loads(line) for line in path.read_text().splitlines()[-max(1, min(limit, 1000)):] if line.strip()]


def prepare(name: str, document, author: str, reason: str = "") -> dict:
    if name not in VALIDATORS:
        raise ValueError(f"Staged changes cover {', '.join(VALIDATORS)}.")
    VALIDATORS[name](document)  # invalid documents are never staged
    body = json.dumps(document, sort_keys=True).encode()
    digest = hashlib.sha256(body).hexdigest()
    ident = time.strftime("%Y%m%dT%H%M%S") + "-" + digest[:8]
    staged = {"id": ident, "file": name, "document": document, "sha256": digest, "author": str(author)[:64],
              "reason": str(reason)[:200], "created": time.time()}
    _private(_dir() / f"{ident}.json", staged)
    record({"event": "prepared", "id": ident, "file": name, "sha256": digest, "author": staged["author"], "reason": staged["reason"]})
    return {k: v for k, v in staged.items() if k != "document"}


def list_staged() -> list[dict]:
    items = []
    for path in sorted(_dir().glob("*.json"), reverse=True):
        try:
            items.append({k: v for k, v in json.loads(path.read_text()).items() if k != "document"})
        except (OSError, ValueError):
            continue
    return items


def _load_staged(ident: str) -> dict:
    if not isinstance(ident, str) or "/" in ident or ident.startswith(".") or not (_dir() / f"{ident}.json").is_file():
        raise ValueError("Unknown staged change.")
    staged = json.loads((_dir() / f"{ident}.json").read_text())
    if hashlib.sha256(json.dumps(staged["document"], sort_keys=True).encode()).hexdigest() != staged["sha256"]:
        raise ValueError("Staged change was altered after preparation.")
    VALIDATORS[staged["file"]](staged["document"])
    return staged


def _baseline(panel_port: int | None) -> dict:
    status = _status()
    return {"serverFresh": _fresh(status), "policyError": bool((status.get("policy") or {}).get("error")),
            "dnsError": bool((status.get("dns") or {}).get("error")), "panelPort": panel_port if _panel_up(panel_port) else None}


def activate(ident: str, author: str, confirm: str, *, panel_port: int | None = None) -> dict:
    """Manual activation (confirm == "activate"); opens the health window and starts the independent watchdog."""
    if confirm != "activate":
        raise ValueError('Activation is manual: send {"id": ..., "confirm": "activate"}.')
    current = read_window()
    if current and current.get("state") == "validating" and time.time() < current["deadline"] + 30:
        raise ValueError("Another change is still in its validation window; wait for its result.")
    staged = _load_staged(ident)
    snapshots.take(f"before activating {ident}", author)
    newest = snapshots.list_snapshots()
    if not newest:
        raise ValueError("Could not snapshot the current configuration; nothing was changed.")
    window = {"id": ident, "file": staged["file"], "sha256": staged["sha256"], "author": str(author)[:64],
              "reason": staged["reason"], "snapshot": newest[0]["id"], "started": time.time(),
              "deadline": time.time() + WINDOW, "state": "validating", "baseline": _baseline(panel_port)}
    _private(window_path(), window)
    config._write(config.home() / staged["file"], staged["document"])
    (_dir() / f"{ident}.json").unlink(missing_ok=True)
    record({"event": "activated", "id": ident, "file": staged["file"], "sha256": staged["sha256"], "author": window["author"],
            "reason": window["reason"], "snapshot": window["snapshot"], "version": snapshots.current_version()})
    launch_watchdog()
    return {"ok": True, "window": WINDOW, "snapshot": window["snapshot"],
            "message": f"Activated; health checks run for {WINDOW} s and roll back automatically on failure."}


def launch_watchdog() -> None:
    subprocess.Popen([sys.executable, "-m", "vpn4hound.cli", "watchdog"], start_new_session=True,
                     stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, env=os.environ.copy())


def read_window() -> dict | None:
    try:
        return json.loads(window_path().read_text())
    except (OSError, ValueError):
        return None


def _status() -> dict:
    try:
        return json.loads((Path(os.environ.get("VPN4HOUND_RUN", "/run/vpn4hound")) / "status.json").read_text())
    except (OSError, ValueError):
        return {}


def _fresh(status: dict) -> bool:
    return status.get("role") == "server" and 0 <= time.time() - status.get("updated", 0) < 15


def _panel_up(port) -> bool:
    if not port:
        return False
    try:
        with socket.create_connection(("127.0.0.1", int(port)), timeout=1):
            return True
    except OSError:
        return False


def health(baseline: dict) -> str | None:
    """None when healthy, otherwise the critical failure. Only regressions against the baseline count."""
    status = _status()
    if baseline.get("serverFresh") and not _fresh(status):
        return "VPN server stopped publishing status"
    if not baseline.get("policyError") and (status.get("policy") or {}).get("error"):
        return "policy rejected by the running server"
    if not baseline.get("dnsError") and (status.get("dns") or {}).get("error"):
        return "DNS configuration rejected by the running server"
    if baseline.get("panelPort") and not _panel_up(baseline["panelPort"]):
        return "administrative panel stopped answering"
    return None


def run_window(*, sleep=time.sleep, clock=time.time, check=health) -> dict:
    window = read_window()
    if not window or window.get("state") != "validating":
        return {"state": "idle"}
    while clock() < window["deadline"]:
        failure = check(window["baseline"])
        if failure:
            # Only the changed file goes back: peers revoked or other settings saved during the window stay as they are.
            snapshots.restore_file(window["snapshot"], window["file"], "watchdog")
            window.update(state="rolled_back", reason_failed=failure, finished=clock())
            _private(window_path(), window)
            record({"event": "rolled_back", "id": window["id"], "file": window["file"], "snapshot": window["snapshot"],
                    "result": failure, "version": snapshots.current_version()})
            from .diagnostics import emit
            emit("web", "change.rolled_back", "ERROR")
            return window
        sleep(CHECK_EVERY)
    window.update(state="passed", finished=clock())
    _private(window_path(), window)
    record({"event": "passed", "id": window["id"], "file": window["file"], "result": "healthy", "version": snapshots.current_version()})
    return window


def verify_update(artifact: Path, signature: Path, key: Path | None = None) -> dict:
    """Ed25519-verify a release artifact against the admin-installed key. Never installs anything."""
    from cryptography.exceptions import InvalidSignature
    from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PublicKey
    from cryptography.hazmat.primitives.serialization import load_pem_public_key
    import base64
    key = key or config.home() / "update-signing.pub"
    public = load_pem_public_key(Path(key).read_bytes())
    if not isinstance(public, Ed25519PublicKey):
        raise ValueError("The update signing key must be Ed25519.")
    data, raw = Path(artifact).read_bytes(), Path(signature).read_bytes()
    try:  # raw 64-byte signature, or base64 text (never strip binary: its edges may be whitespace bytes)
        sig = raw if len(raw) == 64 else base64.b64decode(raw.strip(), validate=True)
    except ValueError:
        raise ValueError("Signature file is neither raw Ed25519 nor base64.") from None
    try:
        public.verify(sig, data)
    except InvalidSignature:
        raise ValueError("Signature does not match: do not install this artifact.") from None
    return {"ok": True, "sha256": hashlib.sha256(data).hexdigest(), "bytes": len(data),
            "message": "Signature valid. Install manually after a snapshot, then watch Diagnostics."}

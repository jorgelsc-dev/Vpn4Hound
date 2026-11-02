"""Configuration snapshots with verifiable manifests and rollback that works without the panel (CLI).

A snapshot holds server.json, mitm.json, web.json and peers/*.json (private keys included, so the directory is
0700 and files 0600). The inspection CA (rotated separately) and the TLS key log are never copied.
"""
import hashlib
import json
import os
import shutil
import time
from pathlib import Path

from .tunnel import config

FILES = ("server.json", "mitm.json", "web.json", "policy.json", "dns.json")
KEEP = 20


def root() -> Path:
    return config.home() / "snapshots"


def _sha(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def _current() -> dict:
    """relative name -> bytes of the live configuration."""
    home, files = config.home(), {}
    for name in FILES:
        if (home / name).is_file() and not (home / name).is_symlink():
            files[name] = (home / name).read_bytes()
    peers = home / "peers"
    if peers.is_dir() and not peers.is_symlink():
        for path in sorted(peers.glob("*.json")):
            if not path.is_symlink():
                files[f"peers/{path.name}"] = path.read_bytes()
    return files


def _digest(hashes: dict) -> str:
    return _sha(json.dumps(hashes, sort_keys=True).encode())


def current_version() -> str | None:
    """Content-addressed version of the live, snapshot-managed configuration.

    The value is safe for audit logs: it contains no configuration data and
    changes whenever a managed file changes.
    """
    files = _current()
    if not files:
        return None
    return _digest({name: _sha(data) for name, data in files.items()})


def _write_private(path: Path, data: bytes) -> None:
    fd = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW, 0o600)
    with os.fdopen(fd, "wb") as f:
        f.write(data)
        f.flush()
        os.fsync(f.fileno())


def take(reason: str, author: str = "cli") -> dict | None:
    """Snapshot the live configuration; None when it equals the newest snapshot."""
    files = _current()
    if not files:
        return None
    hashes = {name: _sha(data) for name, data in files.items()}
    digest = _digest(hashes)
    existing = list_snapshots()
    if existing and existing[0]["hash"] == digest:
        return None
    snap_id = time.strftime("%Y%m%dT%H%M%S") + f"-{time.time_ns() % 10**6:06d}-{digest[:8]}"
    root().mkdir(mode=0o700, exist_ok=True)
    tmp = root() / f".{snap_id}"
    tmp.mkdir(mode=0o700)
    try:
        (tmp / "peers").mkdir(mode=0o700)
        for name, data in files.items():
            _write_private(tmp / name, data)
        manifest = {"id": snap_id, "created": time.time(), "author": author, "reason": str(reason)[:200],
                    "files": hashes, "hash": digest}
        _write_private(tmp / "manifest.json", json.dumps(manifest, indent=2).encode())
        os.rename(tmp, root() / snap_id)  # a crash leaves only a hidden .tmp directory, never a partial snapshot
    except BaseException:
        shutil.rmtree(tmp, ignore_errors=True)
        raise
    for old in list_snapshots()[KEEP:]:
        shutil.rmtree(root() / old["id"], ignore_errors=True)
    return manifest


def list_snapshots() -> list[dict]:
    if not root().is_dir():
        return []
    manifests = []
    for path in root().iterdir():
        if path.name.startswith(".") or not (path / "manifest.json").is_file():
            continue
        try:
            manifests.append(json.loads((path / "manifest.json").read_text()))
        except (OSError, ValueError):
            continue
    return sorted(manifests, key=lambda m: m.get("created", 0), reverse=True)


def verify(snap_id: str) -> dict:
    """Manifest of an intact snapshot; ValueError if any file is missing, extra or altered."""
    if not isinstance(snap_id, str) or "/" in snap_id or snap_id.startswith("."):
        raise ValueError("Invalid snapshot id.")
    path = root() / snap_id
    if path.is_symlink() or not (path / "manifest.json").is_file():
        raise ValueError(f"Unknown snapshot {snap_id!r}.")
    manifest = json.loads((path / "manifest.json").read_text())
    present = {name for name in FILES if (path / name).is_file()} | {f"peers/{p.name}" for p in (path / "peers").glob("*.json")}
    if present != set(manifest["files"]) or _digest(manifest["files"]) != manifest["hash"]:
        raise ValueError("Snapshot manifest does not match its files.")
    for name, digest in manifest["files"].items():
        if (path / name).is_symlink() or _sha((path / name).read_bytes()) != digest:
            raise ValueError(f"Snapshot file {name} was altered.")
    return manifest


def restore(snap_id: str, author: str = "cli") -> dict:
    """Verify, snapshot the current state (so the rollback itself can be undone), then restore atomically per file.
    Peer profiles created after the snapshot are removed, matching the restored server.json."""
    manifest = verify(snap_id)
    take(f"before restoring {snap_id}", author)
    source, home = root() / snap_id, config.home()
    for name in manifest["files"]:
        target = home / name
        target.parent.mkdir(mode=0o700, exist_ok=True)
        if target.is_symlink():
            raise ValueError(f"{target} is a symbolic link; refusing to restore over it.")
        tmp = target.with_name(f".{target.name}.restore")
        tmp.unlink(missing_ok=True)
        _write_private(tmp, (source / name).read_bytes())
        os.replace(tmp, target)
    for name in FILES:
        if name not in manifest["files"] and (home / name).is_file():
            (home / name).unlink()
    if (home / "peers").is_dir():
        for path in (home / "peers").glob("*.json"):
            if f"peers/{path.name}" not in manifest["files"]:
                path.unlink()
    return {"ok": True, "restored": snap_id, "message": "Configuration restored. Restart VPN, MITM and the panel to apply it."}


def restore_file(snap_id: str, name: str, author: str = "cli") -> dict:
    """Roll back one managed file (verified) and leave every other file as it is now."""
    if name not in FILES:
        raise ValueError("Only snapshot-managed top-level files can be restored individually.")
    manifest = verify(snap_id)
    take(f"before restoring {name} from {snap_id}", author)
    target = config.home() / name
    if target.is_symlink():
        raise ValueError(f"{target} is a symbolic link; refusing to restore over it.")
    if name in manifest["files"]:
        tmp = target.with_name(f".{target.name}.restore")
        tmp.unlink(missing_ok=True)
        _write_private(tmp, (root() / snap_id / name).read_bytes())
        os.replace(tmp, target)
    else:
        target.unlink(missing_ok=True)  # the file did not exist before the change
    return {"ok": True, "restored": snap_id, "file": name}


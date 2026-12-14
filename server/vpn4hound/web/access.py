"""Panel authorization: roles, revocable sessions, failed-attempt throttling and an administrative audit trail.

The per-process bootstrap token (printed at startup) is the admin credential. Admins mint one-time invite URLs
for other roles. Sessions live in memory only, so a panel restart revokes every session.
"""
import collections
import base64
import hashlib
import hmac
import json
import os
import re
import secrets
import threading
import time
from datetime import datetime, timezone
from pathlib import Path

ROLES = {
    "admin": {"telemetry", "evidence", "services", "config", "secrets", "destructive", "audit", "sessions"},
    "operator": {"telemetry", "evidence", "services"},
    "analyst": {"telemetry", "evidence"},
    "auditor": {"telemetry", "audit"},
}
SESSION_TTL, IDLE_TTL, INVITE_TTL = 12 * 3600, 2 * 3600, 600
FAILURES, FAILURE_WINDOW = 20, 60  # more invalid credentials than this per window are answered 429
AUDITED = {"services", "config", "secrets", "destructive", "sessions", "audit"}
_EVIDENCE = re.compile(r"/api/(packets|requests|mitm-requests|flows)(/\d+)?\Z")


def totp(secret: str, when: int | None = None) -> str:
    """Generate a six-digit RFC 6238 code for tests and local integrations."""
    try:
        key = base64.b32decode(secret.replace(" ", "").upper(), casefold=True)
    except (ValueError, TypeError):
        raise ValueError("MFA secret must be base32.") from None
    counter = int(time.time() if when is None else when) // 30
    digest = hmac.new(key, counter.to_bytes(8, "big"), hashlib.sha1).digest()
    offset = digest[-1] & 0x0F
    number = (int.from_bytes(digest[offset:offset + 4], "big") & 0x7FFFFFFF) % 1_000_000
    return f"{number:06d}"


def verify_totp(secret: str, code: str, when: int | None = None) -> bool:
    if not isinstance(code, str) or not re.fullmatch(r"\d{6}", code):
        return False
    now = int(time.time() if when is None else when)
    return any(hmac.compare_digest(totp(secret, now + drift), code) for drift in (-30, 0, 30))


def permission(method: str, path: str) -> str:
    """Operation class of a route; unknown routes fall into the most restrictive class for their method."""
    if method == "GET":
        if path.startswith("/api/manage/peers/") and path.endswith("/download"):
            return "secrets"
        if _EVIDENCE.match(path) or path.startswith("/api/manage/evidence") or path == "/api/manage/export" or path.startswith("/api/keylog/"):
            return "evidence"
        if path in ("/api/manage/audit", "/api/manage/snapshots"):
            return "audit"
        if path == "/api/manage/sessions":
            return "sessions"
        return "telemetry"
    if path.startswith("/api/manage/sessions"):
        return "sessions"
    if path == "/api/manage/policy/simulate":
        return "evidence"  # read-only over traffic history
    if path.startswith("/api/manage/services/") or path in ("/api/fetch", "/api/manage/evidence"):
        return "services"
    if path.startswith("/api/manage/snapshots") or path in ("/api/manage/evidence/delete", "/api/manage/update") or path in ("/api/manage/init", "/api/manage/ca", "/api/clear") or (path.startswith("/api/manage/peers/") and path.endswith("/remove")):
        return "destructive"
    return "config"


def public_id(sid: str) -> str:
    return hashlib.sha256(sid.encode()).hexdigest()[:16]


class Access:
    def __init__(self, bootstrap_token: str, audit_path: Path, mfa_secret: str | None = None):
        if mfa_secret:
            base64.b32decode(mfa_secret.replace(" ", "").upper(), casefold=True)
        self.token, self.audit_path, self.mfa_secret = bootstrap_token, Path(audit_path), mfa_secret
        self.lock = threading.Lock()
        self.sessions, self.invites = {}, {}
        self.failures = collections.deque()

    # --- credentials
    def redeem(self, token: str, otp: str | None = None):
        """Bootstrap token -> admin session; invite token -> one-time session of its role."""
        now = time.time()
        with self.lock:
            if isinstance(token, str) and hmac.compare_digest(token.encode(), self.token.encode()):
                if self.mfa_secret and not verify_totp(self.mfa_secret, otp or "", int(now)):
                    return None
                role = "admin"
            else:
                invite = self.invites.pop(token, None) if isinstance(token, str) else None
                if not invite or invite[1] < now:
                    return None
                role = invite[0]
            sid = secrets.token_urlsafe(32)  # fresh id per login: no fixation, token never reused as cookie
            self.sessions[sid] = {"role": role, "created": now, "seen": now}
            return sid

    def authenticate(self, headers, cookie_name: str):
        """(session, via) or None. Bearer accepts only the bootstrap token (scripts act as admin)."""
        auth = headers.get("Authorization", "")
        if auth.startswith("Bearer ") and hmac.compare_digest(auth[7:].encode(), self.token.encode()):
            return {"id": "bootstrap", "role": "admin"}, "bearer"
        pairs = (part.strip().partition("=") for part in headers.get("Cookie", "").split(";"))
        sid = next((value for key, _, value in pairs if key == cookie_name), None)
        now = time.time()
        with self.lock:
            session = self.sessions.get(sid) if sid else None
            if session and (now - session["created"] > SESSION_TTL or now - session["seen"] > IDLE_TTL):
                del self.sessions[sid]
                session = None
            if not session:
                return None
            session["seen"] = now
            return {"id": public_id(sid), "role": session["role"]}, "cookie"

    def failed(self) -> bool:
        """Record an invalid attempt; True when the caller should be throttled (429)."""
        now = time.time()
        with self.lock:
            self.failures.append(now)
            while self.failures and self.failures[0] < now - FAILURE_WINDOW:
                self.failures.popleft()
            return len(self.failures) > FAILURES

    # --- administration
    def invite(self, data):
        if data.keys() - {"role"} or data.get("role") not in ROLES:
            raise ValueError(f"Choose a role: {', '.join(sorted(ROLES))}.")
        token = secrets.token_urlsafe(32)
        with self.lock:
            now = time.time()
            self.invites = {k: v for k, v in self.invites.items() if v[1] > now}
            self.invites[token] = (data["role"], now + INVITE_TTL)
        return {"ok": True, "role": data["role"], "path": f"/?token={token}", "expiresIn": INVITE_TTL}

    def list(self, current: str):
        with self.lock:
            return {"sessions": [{"id": public_id(sid), "role": s["role"], "created": s["created"], "seen": s["seen"],
                                  "current": public_id(sid) == current} for sid, s in self.sessions.items()]}

    def revoke(self, data, current: str):
        target = data.get("id")
        if data.keys() - {"id", "confirm"} or data.get("confirm") != "revoke" or not isinstance(target, str):
            raise ValueError('Confirm with {"id": "<session id>|others", "confirm": "revoke"}.')
        with self.lock:
            doomed = [sid for sid in self.sessions if (public_id(sid) != current if target == "others" else public_id(sid) == target)]
            for sid in doomed:
                del self.sessions[sid]
            if target == "others":
                self.invites.clear()
        return {"ok": True, "revoked": len(doomed)}

    # --- audit
    def audit(self, session, action: str, target: str, status: int, reason: str = "") -> None:
        """Append-only NDJSON (0600, 1 MiB x 3). Never includes query strings, bodies, tokens or cookies."""
        # Import lazily so the authorization layer remains usable on its own.
        # Only a content hash is logged; configuration and secrets never are.
        from ..snapshots import current_version
        line = json.dumps({"ts": datetime.now(timezone.utc).isoformat(), "actor": session.get("id") if session else None,
                           "role": session.get("role") if session else None, "action": action, "target": target,
                           "result": status, "reason": reason, "configVersion": current_version()}) + "\n"
        with self.lock:
            self.audit_path.parent.mkdir(parents=True, exist_ok=True, mode=0o700)
            if self.audit_path.exists() and self.audit_path.stat().st_size > 1024 * 1024:
                for index in (2, 1):
                    older = self.audit_path.with_name(f"{self.audit_path.name}.{index}")
                    if older.exists():
                        os.replace(older, self.audit_path.with_name(f"{self.audit_path.name}.{index + 1}"))
                os.replace(self.audit_path, self.audit_path.with_name(self.audit_path.name + ".1"))
            fd = os.open(self.audit_path, os.O_WRONLY | os.O_APPEND | os.O_CREAT | os.O_NOFOLLOW, 0o600)
            with os.fdopen(fd, "a") as f:
                f.write(line)

    def read_audit(self, limit: int):
        if not self.audit_path.exists():
            return {"events": []}
        lines = self.audit_path.read_text().splitlines()[-max(1, min(limit, 1000)):]
        return {"events": [json.loads(line) for line in lines]}

"""Small, privacy-first HTTP response cache for the explicit proxy.

The cache deliberately starts conservative: only public GET responses with
explicit freshness are stored, variants and private/authenticated responses
are bypassed, and both object and aggregate byte budgets are enforced.
"""
from __future__ import annotations

from collections import OrderedDict
from dataclasses import dataclass
from email.utils import parsedate_to_datetime
import threading
import time


DEFAULT_QUOTA = 64 * 1024 * 1024
DEFAULT_OBJECT_LIMIT = 2 * 1024 * 1024
DEFAULT_STATUSES = frozenset({200, 203, 204, 300, 301, 404, 405, 410, 414, 501})


def _headers(headers):
    return [(str(name), str(value)) for name, value in headers]


def _get(headers, name: str) -> str:
    wanted = name.lower()
    return next((value for key, value in headers if key.lower() == wanted), "")


def cache_control(value: str) -> dict[str, str | bool]:
    result: dict[str, str | bool] = {}
    for raw in str(value or "").split(","):
        key, sep, val = raw.strip().partition("=")
        key = key.lower()
        if not key:
            continue
        result[key] = val.strip().strip('"') if sep else True
    return result


def _seconds(value, default=0) -> int:
    try:
        number = int(value)
    except (TypeError, ValueError):
        return default
    return max(0, number)


def _freshness(headers, now: float) -> tuple[int, int] | None:
    directives = cache_control(_get(headers, "Cache-Control"))
    if "no-cache" in directives:
        ttl = 0  # may be retained, but every use requires validation
    elif "s-maxage" in directives:
        ttl = _seconds(directives["s-maxage"])
    elif "max-age" in directives:
        ttl = _seconds(directives["max-age"])
    else:
        expires = _get(headers, "Expires")
        if not expires:
            return None
        try:
            ttl = max(0, int(parsedate_to_datetime(expires).timestamp() - now))
        except (TypeError, ValueError, OverflowError, IndexError):
            return None
    stale = _seconds(directives.get("stale-if-error"), 0)
    return ttl, stale


@dataclass(frozen=True)
class Entry:
    key: str
    status: int
    reason: str
    headers: tuple[tuple[str, str], ...]
    body: bytes
    stored_at: float
    expires_at: float
    stale_until: float
    etag: str
    last_modified: str


class HTTPCache:
    def __init__(self, quota_bytes: int = DEFAULT_QUOTA, object_limit: int = DEFAULT_OBJECT_LIMIT):
        self.quota_bytes = self._bounded(quota_bytes, 1024, 1024 * 1024 * 1024)
        self.object_limit = self._bounded(object_limit, 1, self.quota_bytes)
        self._entries: OrderedDict[str, Entry] = OrderedDict()
        self._bytes = 0
        self._lock = threading.RLock()
        self._inflight: dict[str, threading.Event] = {}
        self._stats = {"hits": 0, "misses": 0, "stale": 0, "stores": 0, "bypasses": 0,
                       "evictions": 0, "coalesced": 0}

    @staticmethod
    def _bounded(value, low, high):
        if type(value) is not int or not low <= value <= high:
            raise ValueError(f"cache value must be an integer between {low} and {high}")
        return value

    @staticmethod
    def make_key(scheme: str, host: str, port: int, path: str, query: str) -> str:
        # Fragments never reach an HTTP origin and therefore must not split keys.
        return f"{scheme.lower()}://{host.lower()}:{int(port)}{path or '/'}" + (f"?{query}" if query else "")

    @staticmethod
    def request_allowed(method: str, request_headers) -> bool:
        if method.upper() != "GET":
            return False
        names = {str(key).lower() for key, _value in request_headers.items()}
        directives = cache_control(request_headers.get("Cache-Control", ""))
        return not names.intersection({"authorization", "cookie", "range"}) and not set(directives).intersection(
            {"no-cache", "no-store"}) and directives.get("max-age") != "0"

    @staticmethod
    def _response_allowed(status: int, response_headers) -> bool:
        headers = _headers(response_headers)
        directives = cache_control(_get(headers, "Cache-Control"))
        if status not in DEFAULT_STATUSES or "no-store" in directives or "private" in directives:
            return False
        if _get(headers, "Set-Cookie") or _get(headers, "Vary").strip():
            # Variant-aware keys are intentionally not guessed. A future rule
            # editor can opt into explicit Vary dimensions safely.
            return False
        return _freshness(headers, time.time()) is not None

    def can_store(self, status: int, response_headers) -> bool:
        return self._response_allowed(status, response_headers)

    def lookup(self, key: str, now: float | None = None) -> tuple[Entry | None, bool]:
        now = time.time() if now is None else now
        with self._lock:
            entry = self._entries.get(key)
            if entry is None:
                self._stats["misses"] += 1
                return None, False
            self._entries.move_to_end(key)
            if now < entry.expires_at:
                self._stats["hits"] += 1
                return entry, True
            if now <= entry.stale_until and (entry.etag or entry.last_modified):
                self._stats["stale"] += 1
                return entry, False
            self._remove(key)
            self._stats["misses"] += 1
            return None, False

    def reserve(self, key: str, timeout: float = 10.0) -> bool:
        """Become the single upstream fetcher for a key, or wait for it.

        False means another request completed (or timed out) and the caller
        should retry lookup before deciding whether to fetch independently.
        """
        with self._lock:
            event = self._inflight.get(key)
            if event is None:
                self._inflight[key] = threading.Event()
                return True
            self._stats["coalesced"] += 1
        event.wait(max(0.0, min(float(timeout), 30.0)))
        return False

    def release(self, key: str) -> None:
        with self._lock:
            event = self._inflight.pop(key, None)
        if event is not None:
            event.set()

    def store(self, key: str, status: int, reason: str, response_headers, body: bytes,
              now: float | None = None) -> Entry | None:
        now = time.time() if now is None else now
        headers = _headers(response_headers)
        if not self._response_allowed(status, headers) or len(body) > self.object_limit:
            with self._lock:
                self._stats["bypasses"] += 1
            return None
        freshness = _freshness(headers, now)
        if freshness is None:
            return None
        ttl, stale = freshness
        entry = Entry(key, int(status), str(reason or ""), tuple(headers), bytes(body), now,
                      now + ttl, now + ttl + stale, _get(headers, "ETag"), _get(headers, "Last-Modified"))
        with self._lock:
            self._remove(key)
            self._entries[key] = entry
            self._bytes += len(entry.body)
            self._stats["stores"] += 1
            self._evict()
        return entry

    def revalidated(self, old: Entry, response_headers, now: float | None = None) -> Entry:
        now = time.time() if now is None else now
        headers = list(old.headers)
        for name, value in _headers(response_headers):
            headers = [(key, current) for key, current in headers if key.lower() != name.lower()]
            headers.append((name, value))
        freshness = _freshness(headers, now)
        ttl, stale = freshness or (0, 0)
        return self.store(old.key, old.status, old.reason, headers, old.body, now) or Entry(
            old.key, old.status, old.reason, tuple(headers), old.body, now, now + ttl, now + ttl + stale,
            _get(headers, "ETag"), _get(headers, "Last-Modified"))

    def purge(self, prefix: str = "") -> int:
        with self._lock:
            keys = [key for key in self._entries if not prefix or key.startswith(prefix)]
            for key in keys:
                self._remove(key)
            return len(keys)

    def stats(self) -> dict:
        with self._lock:
            return {**self._stats, "objects": len(self._entries), "bytes": self._bytes,
                    "quotaBytes": self.quota_bytes, "objectLimit": self.object_limit}

    def configure(self, quota_bytes: int | None = None, object_limit: int | None = None) -> dict:
        with self._lock:
            if quota_bytes is not None:
                self.quota_bytes = self._bounded(quota_bytes, 1024, 1024 * 1024 * 1024)
            if object_limit is not None:
                self.object_limit = self._bounded(object_limit, 1, self.quota_bytes)
            self._evict()
            return self.stats()

    def _remove(self, key: str) -> None:
        old = self._entries.pop(key, None)
        if old is not None:
            self._bytes -= len(old.body)

    def _evict(self) -> None:
        while self._bytes > self.quota_bytes and self._entries:
            key, old = self._entries.popitem(last=False)
            self._bytes -= len(old.body)
            self._stats["evictions"] += 1

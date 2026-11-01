import pytest

from vpn4hound.web.http_cache import HTTPCache, cache_control


def headers(**values):
    return list(values.items())


def test_cache_control_and_public_get_rules():
    assert cache_control('public, max-age=60, stale-if-error="10"') == {
        "public": True, "max-age": "60", "stale-if-error": "10"
    }
    cache = HTTPCache(quota_bytes=1024 * 1024, object_limit=1024)
    assert cache.request_allowed("GET", {"Accept": "*/*"})
    assert not cache.request_allowed("POST", {})
    assert not cache.request_allowed("GET", {"Cookie": "sid=secret"})
    assert not cache.can_store(200, headers(**{"Cache-Control": "public, max-age=60", "Vary": "Accept-Encoding"}))


def test_fresh_stale_revalidation_and_age():
    cache = HTTPCache(quota_bytes=1024 * 1024, object_limit=1024)
    now = 1000.0
    old = cache.store("http://example:80/a", 200, "OK",
                      headers(**{"Cache-Control": "public, max-age=10, stale-if-error=20", "ETag": '"v1"'}),
                      b"body", now)
    assert old is not None
    assert cache.lookup(old.key, now + 5)[1]
    stale, fresh = cache.lookup(old.key, now + 15)
    assert stale is not None and not fresh and stale.etag == '"v1"'
    refreshed = cache.revalidated(stale, headers(**{"Cache-Control": "public, max-age=30", "ETag": '"v2"'}), now + 15)
    assert refreshed.body == b"body" and refreshed.etag == '"v2"'
    assert cache.lookup(old.key, now + 40)[1]


def test_quota_evicts_lru_and_rejects_large_objects():
    cache = HTTPCache(quota_bytes=1024, object_limit=700)
    common = headers(**{"Cache-Control": "public, max-age=60"})
    assert cache.store("a", 200, "OK", common, b"a" * 600, 100) is not None
    assert cache.store("b", 200, "OK", common, b"b" * 600, 100) is not None
    assert cache.lookup("a", 101)[0] is None
    assert cache.store("too-large", 200, "OK", common, b"x" * 701, 100) is None
    assert cache.stats()["evictions"] >= 1


def test_invalid_limits_are_rejected():
    with pytest.raises(ValueError):
        HTTPCache(quota_bytes=100, object_limit=1024)

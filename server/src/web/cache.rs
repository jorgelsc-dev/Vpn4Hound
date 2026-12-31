//! Small in-memory cache for plain HTTP pages of the browser proxy. Only public answers with an explicit lifetime
//! are kept: nothing with credentials, cookies, variants or ranges.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use wsbuilder::{obj, Json};

use crate::capture::query::seconds;
use crate::files::unix_now;
use crate::mitm::exchange::{header, Headers};

const QUOTA: usize = 64 * 1024 * 1024;
pub const OBJECT_LIMIT: usize = 2 * 1024 * 1024;
const STATUSES: [i64; 10] = [200, 203, 204, 300, 301, 404, 405, 410, 414, 501];

#[derive(Debug, Clone)]
pub struct Entry {
    pub status: i64,
    pub headers: Headers,
    pub body: Arc<[u8]>,
    stored: f64,
    expires: f64,
    /// Until then it may be used when the site fails.
    pub stale_until: f64,
    used: Instant,
}

impl Entry {
    pub fn is_fresh(&self) -> bool {
        unix_now() < self.expires
    }

    pub fn age(&self) -> i64 {
        (unix_now() - self.stored).max(0.0) as i64
    }
}

#[derive(Default)]
struct Kept {
    entries: HashMap<String, Entry>,
    bytes: usize,
    hits: i64,
    misses: i64,
    evictions: i64,
}

impl Kept {
    fn remove(&mut self, key: &str) {
        if let Some(old) = self.entries.remove(key) {
            self.bytes -= old.body.len();
        }
    }
}

pub struct Cache {
    kept: Mutex<Kept>,
    quota: usize,
}

impl Default for Cache {
    fn default() -> Cache {
        Cache { kept: Mutex::default(), quota: QUOTA }
    }
}

/// Value of a `Cache-Control` directive; `Some("")` when it has none.
fn directive<'a>(headers: &'a Headers, name: &str) -> Option<&'a str> {
    header(headers, "cache-control").split(',').find_map(|part| {
        let (key, value) = part.trim().split_once('=').unwrap_or((part.trim(), ""));
        key.eq_ignore_ascii_case(name).then_some(value.trim().trim_matches('"'))
    })
}

fn date(text: &str) -> Option<f64> {
    let parts: Vec<&str> = text.split_ascii_whitespace().collect();
    let [_, day, month, year, time, "GMT"] = parts[..] else { return None };
    let months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let month = months.iter().position(|name| *name == month)? + 1;
    seconds(&format!("{year}-{month:02}-{day}T{time}Z"))
}

/// Seconds that an answer stays valid, and how much longer it may cover for a failing site.
fn lifetime(headers: &Headers) -> Option<(f64, f64)> {
    let number = |name| directive(headers, name).map(|value| value.parse::<f64>().unwrap_or(0.0).max(0.0));
    let valid = if directive(headers, "no-cache").is_some() {
        0.0 // may be kept, but every use is checked with the site
    } else if let Some(seconds) = number("s-maxage").or(number("max-age")) {
        seconds
    } else {
        (date(header(headers, "expires"))? - unix_now()).max(0.0)
    };
    Some((valid, number("stale-if-error").unwrap_or(0.0)))
}

/// True if the answer to this request may come from the cache.
pub fn is_cacheable(method: &str, headers: &Headers) -> bool {
    method == "GET"
        && ["authorization", "cookie", "range", "upgrade", "content-length", "transfer-encoding"].iter().all(|name| header(headers, name).is_empty())
        && directive(headers, "no-cache").or(directive(headers, "no-store")).is_none()
        && directive(headers, "max-age") != Some("0")
}

impl Cache {
    fn kept(&self) -> std::sync::MutexGuard<'_, Kept> {
        self.kept.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// An answer that can be used now, or checked with the site if it is not fresh.
    pub fn get(&self, key: &str) -> Option<Entry> {
        let mut kept = self.kept();
        let found = kept.entries.get_mut(key).map(|entry| {
            entry.used = Instant::now();
            entry.clone()
        });
        let can_check = |entry: &Entry| !header(&entry.headers, "etag").is_empty() || !header(&entry.headers, "last-modified").is_empty();
        let usable = found.filter(|entry| entry.is_fresh() || can_check(entry));
        match &usable {
            Some(entry) if entry.is_fresh() => kept.hits += 1,
            _ => kept.misses += 1,
        }
        if usable.is_none() {
            kept.remove(key);
        }
        usable
    }

    pub fn put(&self, key: &str, status: i64, headers: &Headers, body: &[u8]) {
        let varies = !header(headers, "set-cookie").is_empty() || !header(headers, "vary").is_empty();
        let private = directive(headers, "no-store").or(directive(headers, "private")).is_some();
        if varies || private || !STATUSES.contains(&status) || body.len() > OBJECT_LIMIT.min(self.quota) {
            return;
        }
        let Some((valid, extra)) = lifetime(headers) else { return };
        let now = unix_now();
        let entry = Entry {
            status, headers: headers.clone(), body: body.into(), stored: now, expires: now + valid, stale_until: now + valid + extra, used: Instant::now(),
        };
        let mut kept = self.kept();
        kept.remove(key);
        kept.bytes += entry.body.len();
        kept.entries.insert(key.into(), entry);
        while kept.bytes > self.quota {
            let Some(oldest) = kept.entries.iter().min_by_key(|(_, entry)| entry.used).map(|(key, _)| key.clone()) else { break };
            kept.remove(&oldest);
            kept.evictions += 1;
        }
    }

    /// The site confirmed `old` (304): it is kept again with the new headers.
    pub fn renew(&self, key: &str, old: &Entry, news: &Headers) -> Entry {
        let replaced = |name: &str| !header(news, name).is_empty();
        let mut headers: Headers = old.headers.iter().filter(|(name, _)| !replaced(name)).cloned().collect();
        headers.extend(news.iter().filter(|(name, _)| !["content-length", "transfer-encoding", "connection"].iter().any(|skip| name.eq_ignore_ascii_case(skip))).cloned());
        self.put(key, old.status, &headers, &old.body);
        Entry { headers, stored: unix_now(), ..old.clone() }
    }

    pub fn stats(&self) -> Json {
        let kept = self.kept();
        obj! {
            "objects" => kept.entries.len() as i64, "bytes" => kept.bytes as i64, "quotaBytes" => self.quota as i64, "hits" => kept.hits,
            "misses" => kept.misses, "evictions" => kept.evictions,
        }
    }

    pub fn clear(&self) {
        let mut kept = self.kept();
        kept.entries.clear();
        kept.bytes = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::int;

    fn headers(list: &[(&str, &str)]) -> Headers {
        list.iter().map(|(name, value)| (name.to_string(), value.to_string())).collect()
    }

    #[test]
    fn only_public_requests_and_answers_are_kept() {
        assert!(is_cacheable("GET", &headers(&[("Accept", "*/*")])) && !is_cacheable("POST", &headers(&[])));
        for (name, value) in [("Cookie", "a"), ("Authorization", "b"), ("Range", "bytes=0-1"), ("Cache-Control", "no-cache"), ("Cache-Control", "max-age=0")] {
            assert!(!is_cacheable("GET", &headers(&[(name, value)])), "{name}");
        }
        let cache = Cache::default();
        let stays = |status, list: &[(&str, &str)]| {
            cache.clear();
            cache.put("k", status, &headers(list), b"body");
            cache.get("k").is_some()
        };
        assert!(stays(200, &[("Cache-Control", "public, max-age=60")]));
        assert!(stays(200, &[("Expires", "Wed, 01 Jan 2120 00:00:00 GMT")]));
        assert!(!stays(200, &[("Expires", "Wed, 01 Jan 2020 00:00:00 GMT")]) && !stays(200, &[("Expires", "0")]) && !stays(200, &[]));
        for more in [("Vary", "Accept-Encoding"), ("Set-Cookie", "a=b"), ("Cache-Control", "private, max-age=60")] {
            assert!(!stays(200, &[more, ("Cache-Control", "max-age=60")]), "{more:?}");
        }
        assert!(!stays(206, &[("Cache-Control", "max-age=60")]));
    }

    #[test]
    fn expired_answers_are_checked_and_renewed() {
        let cache = Cache::default();
        cache.put("k", 200, &headers(&[("Cache-Control", "no-cache, stale-if-error=30"), ("ETag", "\"1\""), ("X", "old")]), b"body");
        let old = cache.get("k").unwrap();
        assert!(!old.is_fresh() && old.stale_until > unix_now());
        let renewed = cache.renew("k", &old, &headers(&[("Cache-Control", "max-age=60"), ("Content-Length", "0")]));
        assert_eq!((header(&renewed.headers, "etag"), header(&renewed.headers, "content-length"), &*renewed.body), ("\"1\"", "", &b"body"[..]));
        assert!(cache.get("k").unwrap().is_fresh());
        cache.put("shared", 200, &headers(&[("Cache-Control", "max-age=60, s-maxage=0")]), b"");
        assert!(cache.get("shared").is_none(), "expired and impossible to check");
    }

    #[test]
    fn the_least_used_goes_first() {
        let cache = Cache { quota: 1000, ..Cache::default() };
        let list = headers(&[("Cache-Control", "max-age=60")]);
        for key in ["a", "b"] {
            cache.put(key, 200, &list, &[0; 400]);
        }
        cache.get("a");
        cache.put("c", 200, &list, &[0; 400]);
        cache.put("huge", 200, &list, &[0; 1001]);
        assert!(cache.get("a").is_some() && cache.get("b").is_none() && cache.get("c").is_some() && cache.get("huge").is_none());
        assert_eq!((int(&cache.stats(), "bytes", 0), int(&cache.stats(), "evictions", 0)), (800, 1));
    }
}

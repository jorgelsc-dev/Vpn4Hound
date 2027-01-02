//! In-memory cache for plain HTTP pages of the browser proxy. Only public answers with an explicit lifetime are kept:
//! nothing with credentials, cookies or ranges. The rules of the operator may give a lifetime to the pages of a site, or
//! keep a site out, but never make a private answer public.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use wsbuilder::{obj, Json};

use crate::capture::query::seconds;
use crate::files::{int, items, only_fields, text, unix_now};
use crate::mitm::exchange::{header, Headers};
use crate::Res;

pub const QUOTA_MB: i64 = 64;
const MAX_RULES: usize = 64;
pub const OBJECT_LIMIT: usize = 2 * 1024 * 1024;
const STATUSES: [i64; 10] = [200, 203, 204, 300, 301, 404, 405, 410, 414, 501];

/// A cache that the operator made for a site (`http_cache` in `web.json`).
#[derive(Debug, Clone, PartialEq)]
pub struct Rule {
    pub name: String,
    /// `example.com` and its subdomains; empty for every site.
    host: String,
    /// Start of the path.
    path: String,
    /// Seconds that an answer stays valid, whatever the site says; `None` keeps the pages out of the cache.
    keep: Option<f64>,
    /// Seconds more that it may be used when the site fails.
    stale: f64,
    enabled: bool,
}

impl Rule {
    fn compile(item: &Json) -> Res<Rule> {
        if !only_fields(item, &["name", "host", "path", "action", "ttl", "stale", "enabled"]) {
            return Err("A cache rule accepts name, host, path, action, ttl, stale and enabled.".into());
        }
        let (name, host, path) = (text(item, "name").trim(), text(item, "host").trim().trim_start_matches("*.").to_ascii_lowercase(), text(item, "path").trim());
        if !(1..=40).contains(&name.chars().count()) || name.chars().any(char::is_control) {
            return Err("Give each cache a name of 1 to 40 characters.".into());
        }
        let is_host = host.len() <= 253 && host.bytes().all(|b| b.is_ascii_alphanumeric() || b".-:[]".contains(&b));
        if !is_host || path.len() > 512 || !path.is_empty() && !path.starts_with('/') || path.bytes().any(|b| !b.is_ascii_graphic()) {
            return Err(format!("{name}: write the host as example.com and the path as /start/of/path."));
        }
        let number = |field: &str, default: i64, least: i64| {
            let value = int(item, field, default);
            let is_number = item.get(field).is_none_or(|value| value.as_i64().is_some());
            (is_number && (least..=2_592_000).contains(&value)).then_some(value as f64).ok_or_else(|| format!("{name}: {field} must be between {least} and 2592000 seconds."))
        };
        let keep = match text(item, "action") {
            "keep" => Some(number("ttl", 300, 1)?),
            "skip" => None,
            _ => return Err(format!("{name}: action must be keep or skip.")),
        };
        Ok(Rule { name: name.into(), host, path: path.into(), keep, stale: number("stale", 0, 0)?, enabled: item.get("enabled") != Some(&Json::Bool(false)) })
    }

    fn matches(&self, url: &str) -> bool {
        let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
        let (site, path) = rest.split_at(rest.find('/').unwrap_or(rest.len()));
        let is_in = |site: &str| site.strip_suffix(self.host.as_str()).is_some_and(|rest| rest.is_empty() || rest.ends_with('.'));
        let without_port = site.rsplit_once(':').map_or(site, |(host, _)| host);
        self.enabled && (self.host.is_empty() || is_in(site) || is_in(without_port)) && path.starts_with(&self.path)
    }

    pub fn to_json(&self) -> Json {
        obj! {
            "name" => self.name.as_str(), "host" => self.host.as_str(), "path" => self.path.as_str(), "action" => if self.keep.is_some() { "keep" } else { "skip" },
            "ttl" => self.keep.map(|ttl| ttl as i64), "stale" => self.stale as i64, "enabled" => self.enabled,
        }
    }
}

/// Size and rules of the cache.
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub quota_mb: i64,
    pub rules: Vec<Rule>,
}

impl Default for Plan {
    fn default() -> Plan {
        Plan { quota_mb: QUOTA_MB, rules: Vec::new() }
    }
}

impl Plan {
    pub fn compile(document: &Json) -> Res<Plan> {
        if !only_fields(document, &["quota_mb", "rules"]) || !document.get("rules").is_none_or(|rules| matches!(rules, Json::Array(_))) {
            return Err("http_cache accepts quota_mb and a list of rules.".into());
        }
        let quota_mb = document.get("quota_mb").map_or(Some(QUOTA_MB), Json::as_i64).filter(|size| (1..=512).contains(size));
        let rules = items(document, "rules").iter().map(Rule::compile).collect::<Res<Vec<_>>>()?;
        if rules.len() > MAX_RULES || rules.iter().map(|rule| &rule.name).collect::<HashSet<_>>().len() != rules.len() {
            return Err(format!("Use at most {MAX_RULES} caches, each with its own name."));
        }
        Ok(Plan { quota_mb: quota_mb.ok_or("quota_mb must be between 1 and 512.")?, rules })
    }

    pub fn to_json(&self) -> Json {
        // A rule that keeps nothing has no ttl.
        let rule = |rule: &Rule| match rule.to_json() {
            Json::Object(fields) => Json::Object(fields.into_iter().filter(|(_, value)| !value.is_null()).collect()),
            other => other,
        };
        obj! { "quota_mb" => self.quota_mb, "rules" => self.rules.iter().map(rule).collect::<Vec<_>>() }
    }
}

#[derive(Debug, Clone)]
pub struct Entry {
    pub status: i64,
    pub headers: Headers,
    pub body: Arc<[u8]>,
    stored: f64,
    expires: f64,
    /// Until then it may be used when the site fails.
    pub stale_until: f64,
    /// `Accept-Encoding` of the request, when the answer depends on it.
    encoding: Option<String>,
    /// The rule that gave its lifetime.
    rule: Option<String>,
    hits: i64,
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
    plan: Plan,
    bytes: usize,
    hits: i64,
    misses: i64,
    evictions: i64,
    /// Bytes that did not have to come from the sites again.
    saved: i64,
}

impl Kept {
    fn remove(&mut self, key: &str) {
        if let Some(old) = self.entries.remove(key) {
            self.bytes -= old.body.len();
        }
    }

    fn quota(&self) -> usize {
        (self.plan.quota_mb as usize) << 20
    }

    fn fit(&mut self) {
        while self.bytes > self.quota() {
            let Some(oldest) = self.entries.iter().min_by_key(|(_, entry)| entry.used).map(|(key, _)| key.clone()) else { break };
            self.remove(&oldest);
            self.evictions += 1;
        }
    }
}

#[derive(Default)]
pub struct Cache {
    kept: Mutex<Kept>,
}

/// What an answer depends on besides its address, when the cache can follow it: nothing, or only `Accept-Encoding`.
fn variant(headers: &Headers) -> Option<bool> {
    let mut names = headers.iter().filter(|(name, _)| name.eq_ignore_ascii_case("vary")).flat_map(|(_, value)| value.split(','));
    let first = names.next();
    names.chain(first).map(str::trim).filter(|name| !name.is_empty()).try_fold(false, |_, name| name.eq_ignore_ascii_case("accept-encoding").then_some(true))
}

/// Why an answer never enters a shared cache, whatever the rules say.
fn refusal(status: i64, headers: &Headers) -> Option<&'static str> {
    Some(match () {
        () if directive(headers, "no-store").is_some() => "the site forbids it (no-store)",
        () if directive(headers, "private").is_some() => "it is for one person (private)",
        () if !header(headers, "set-cookie").is_empty() => "it sets cookies",
        () if variant(headers).is_none() => "it changes with other headers (Vary)",
        () if !STATUSES.contains(&status) => "its status is not kept",
        () => return None,
    })
}

/// What a cache may do with an answer, for people.
pub fn verdict(method: &str, status: i64, headers: &Headers) -> String {
    match (refusal(status, headers), lifetime(headers)) {
        _ if method != "GET" => "only GET is kept".into(),
        (Some(reason), _) => format!("no: {reason}"),
        (None, None) => "no: the site gives no lifetime".into(),
        (None, Some((valid, _))) if valid <= 0.0 => "checked each time".into(),
        (None, Some((valid, _))) => format!("yes, for {} s", valid as i64),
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

    /// Applies a new size and new rules. What the old rules kept goes: its lifetime is not the one of the site.
    pub fn configure(&self, plan: Plan) {
        let mut kept = self.kept();
        if kept.plan.rules != plan.rules {
            let gone: Vec<String> = kept.entries.iter().filter(|(url, entry)| entry.rule.is_some() || plan.rules.iter().any(|rule| rule.matches(url))).map(|(url, _)| url.clone()).collect();
            gone.iter().for_each(|url| kept.remove(url));
        }
        kept.plan = plan;
        kept.fit();
    }

    /// An answer that can be used now, or checked with the site if it is not fresh.
    pub fn get(&self, key: &str, request: &Headers) -> Option<Entry> {
        let mut kept = self.kept();
        let found = kept.entries.get_mut(key).filter(|entry| entry.encoding.as_deref().is_none_or(|known| known == header(request, "accept-encoding"))).map(|entry| {
            entry.used = Instant::now();
            entry.hits += i64::from(entry.is_fresh());
            entry.clone()
        });
        let was_found = found.is_some();
        let can_check = |entry: &Entry| !header(&entry.headers, "etag").is_empty() || !header(&entry.headers, "last-modified").is_empty();
        let usable = found.filter(|entry| entry.is_fresh() || can_check(entry));
        match &usable {
            Some(entry) if entry.is_fresh() => {
                kept.hits += 1;
                kept.saved += entry.body.len() as i64;
            }
            _ => kept.misses += 1,
        }
        if was_found && usable.is_none() {
            kept.remove(key);
        }
        usable
    }

    /// Keeps the answer to `request` if it may: the first rule that matches decides for how long, or else the site.
    pub fn put(&self, key: &str, status: i64, request: &Headers, headers: &Headers, body: &[u8]) {
        let mut kept = self.kept();
        if refusal(status, headers).is_some() || body.len() > OBJECT_LIMIT.min(kept.quota()) {
            return;
        }
        let rule = kept.plan.rules.iter().find(|rule| rule.matches(key)).map(|rule| (rule.name.clone(), rule.keep, rule.stale));
        let (valid, extra, rule) = match rule {
            Some((_, None, _)) => return,
            // A rule is for pages: a passing error is not kept longer than the site says.
            Some((name, Some(ttl), stale)) if status < 400 => (ttl, stale, Some(name)),
            _ => match lifetime(headers) {
                Some((valid, extra)) => (valid, extra, None),
                None => return,
            },
        };
        let now = unix_now();
        let encoding = (variant(headers) == Some(true)).then(|| header(request, "accept-encoding").to_string());
        let hits = kept.entries.get(key).map_or(0, |old| old.hits);
        let entry = Entry {
            status, headers: headers.clone(), body: body.into(), stored: now, expires: now + valid, stale_until: now + valid + extra, encoding, rule, hits, used: Instant::now(),
        };
        kept.remove(key);
        kept.bytes += entry.body.len();
        kept.entries.insert(key.into(), entry);
        kept.fit();
    }

    /// The site confirmed `old` (304): it is kept again with the new headers.
    pub fn renew(&self, key: &str, old: &Entry, request: &Headers, news: &Headers) -> Entry {
        let replaced = |name: &str| !header(news, name).is_empty();
        let mut headers: Headers = old.headers.iter().filter(|(name, _)| !replaced(name)).cloned().collect();
        headers.extend(news.iter().filter(|(name, _)| !["content-length", "transfer-encoding", "connection"].iter().any(|skip| name.eq_ignore_ascii_case(skip))).cloned());
        self.put(key, old.status, request, &headers, &old.body);
        Entry { headers, stored: unix_now(), ..old.clone() }
    }

    pub fn stats(&self) -> Json {
        let kept = self.kept();
        obj! {
            "objects" => kept.entries.len() as i64, "bytes" => kept.bytes as i64, "quotaBytes" => kept.quota() as i64, "hits" => kept.hits,
            "misses" => kept.misses, "evictions" => kept.evictions, "savedBytes" => kept.saved,
        }
    }

    /// The pages that are kept, the most used first, without their content.
    pub fn list(&self, most: usize) -> Json {
        let (kept, now) = (self.kept(), unix_now());
        let mut entries: Vec<(&String, &Entry)> = kept.entries.iter().collect();
        entries.sort_by(|(a, x), (b, y)| y.hits.cmp(&x.hits).then_with(|| y.stored.total_cmp(&x.stored)).then_with(|| a.cmp(b)));
        let entry = |(url, entry): &(&String, &Entry)| {
            obj! {
                "url" => url.as_str(), "status" => entry.status, "type" => header(&entry.headers, "content-type"), "bytes" => entry.body.len() as i64, "hits" => entry.hits,
                "age" => entry.age(), "ttl" => (entry.expires - now).max(0.0) as i64, "stale" => (entry.stale_until - now).max(0.0) as i64, "rule" => entry.rule.clone(),
            }
        };
        Json::Array(entries.iter().take(most).map(entry).collect())
    }

    /// Forgets one page, or those that a rule kept; returns how many.
    pub fn forget(&self, url: &str, rule: &str) -> usize {
        let mut kept = self.kept();
        let gone: Vec<String> =
            kept.entries.iter().filter(|(key, entry)| *key == url || !rule.is_empty() && entry.rule.as_deref() == Some(rule)).map(|(key, _)| key.clone()).collect();
        gone.iter().for_each(|key| kept.remove(key));
        gone.len()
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
            cache.put("k", status, &vec![], &headers(list), b"body");
            cache.get("k", &vec![]).is_some()
        };
        assert!(stays(200, &[("Cache-Control", "public, max-age=60")]));
        assert!(stays(200, &[("Expires", "Wed, 01 Jan 2120 00:00:00 GMT")]));
        assert!(!stays(200, &[("Expires", "Wed, 01 Jan 2020 00:00:00 GMT")]) && !stays(200, &[("Expires", "0")]) && !stays(200, &[]));
        for more in [("Vary", "Accept-Encoding, Cookie"), ("Vary", "*"), ("Set-Cookie", "a=b"), ("Cache-Control", "private, max-age=60")] {
            assert!(!stays(200, &[more, ("Cache-Control", "max-age=60")]), "{more:?}");
        }
        assert!(!stays(206, &[("Cache-Control", "max-age=60")]));
    }

    #[test]
    fn expired_answers_are_checked_and_renewed() {
        let cache = Cache::default();
        cache.put("k", 200, &vec![], &headers(&[("Cache-Control", "no-cache, stale-if-error=30"), ("ETag", "\"1\""), ("X", "old")]), b"body");
        let old = cache.get("k", &vec![]).unwrap();
        assert!(!old.is_fresh() && old.stale_until > unix_now());
        let renewed = cache.renew("k", &old, &vec![], &headers(&[("Cache-Control", "max-age=60"), ("Content-Length", "0")]));
        assert_eq!((header(&renewed.headers, "etag"), header(&renewed.headers, "content-length"), &*renewed.body), ("\"1\"", "", &b"body"[..]));
        assert!(cache.get("k", &vec![]).unwrap().is_fresh());
        cache.put("shared", 200, &vec![], &headers(&[("Cache-Control", "max-age=60, s-maxage=0")]), b"");
        assert!(cache.get("shared", &vec![]).is_none(), "expired and impossible to check");
    }

    #[test]
    fn the_least_used_goes_first() {
        const PART: usize = 400 << 10;
        let (cache, asks) = (Cache::default(), vec![]);
        cache.configure(Plan { quota_mb: 1, rules: vec![] });
        let list = headers(&[("Cache-Control", "max-age=60")]);
        for key in ["a", "b"] {
            cache.put(key, 200, &asks, &list, &[0; PART]);
        }
        cache.get("a", &asks);
        cache.put("c", 200, &asks, &list, &[0; PART]);
        cache.put("huge", 200, &asks, &list, &vec![0; (1 << 20) + 1]);
        let has = |key| cache.get(key, &vec![]).is_some();
        assert!(has("a") && !has("b") && has("c") && !has("huge"));
        assert_eq!((int(&cache.stats(), "bytes", 0), int(&cache.stats(), "evictions", 0)), (2 * PART as i64, 1));
    }

    #[test]
    fn an_answer_for_one_encoding_is_not_given_to_another() {
        let (cache, zipped) = (Cache::default(), headers(&[("Accept-Encoding", "gzip")]));
        cache.put("k", 200, &zipped, &headers(&[("Cache-Control", "max-age=60"), ("Vary", "Accept-Encoding")]), b"body");
        assert!(cache.get("k", &vec![]).is_none() && cache.get("k", &zipped).is_some());
    }

    #[test]
    fn rules_give_a_lifetime_but_never_share_what_is_private() {
        let cache = Cache::default();
        let plan = Json::parse(
            r#"{"rules": [{"name": "never", "host": "example.com", "path": "/live", "action": "skip"}, {"name": "site", "host": "example.com", "action": "keep", "ttl": 60},
                {"name": "off", "host": "other.net", "action": "keep", "enabled": false}]}"#,
        );
        let plan = Plan::compile(&plan.unwrap()).unwrap();
        assert_eq!(Plan::compile(&plan.to_json()).unwrap(), plan);
        cache.configure(plan);
        let stays = |url: &str, status, list: &[(&str, &str)]| {
            cache.put(url, status, &vec![], &headers(list), b"body");
            cache.get(url, &vec![]).is_some()
        };
        assert!(stays("http://www.example.com:8080/a", 200, &[]) && stays("http://example.com/b", 200, &[("Cache-Control", "no-cache")]));
        assert!(!stays("http://example.com/live/1", 200, &[("Cache-Control", "max-age=60")]), "the first rule decides");
        assert!(!stays("http://notexample.com/", 200, &[]) && !stays("http://other.net/", 200, &[]) && !stays("http://example.com/gone", 404, &[]));
        for private in [("Cache-Control", "no-store"), ("Cache-Control", "private"), ("Set-Cookie", "a=b"), ("Vary", "Cookie")] {
            assert!(!stays("http://example.com/mine", 200, &[private]), "{private:?}");
        }
        let list = cache.list(10);
        assert_eq!(list.as_array().unwrap().iter().filter(|entry| text(entry, "rule") == "site" && int(entry, "ttl", 0) > 50).count(), 2, "{list:?}");
        assert_eq!((cache.forget("http://example.com/b", ""), cache.forget("", "site"), cache.forget("", "")), (1, 1, 0));
        assert!(stays("http://example.com/b", 200, &[]));
        cache.configure(Plan::default());
        assert!(cache.get("http://example.com/b", &vec![]).is_none(), "what a rule kept goes with it");
    }

    #[test]
    fn bad_rules_are_refused_and_answers_are_explained() {
        for bad in [
            r#"{"x": 1}"#, r#"{"quota_mb": 0}"#, r#"{"rules": {}}"#, r#"{"rules": [{"name": "", "action": "keep"}]}"#, r#"{"rules": [{"name": "a", "action": "maybe"}]}"#,
            r#"{"rules": [{"name": "a", "action": "keep", "ttl": 0}]}"#, r#"{"rules": [{"name": "a", "action": "keep", "ttl": "9"}]}"#,
            r#"{"rules": [{"name": "a", "action": "keep", "host": "a b"}]}"#, r#"{"rules": [{"name": "a", "action": "keep", "path": "x"}]}"#,
            r#"{"rules": [{"name": "a", "action": "skip"}, {"name": "a", "action": "skip"}]}"#,
        ] {
            assert!(Plan::compile(&Json::parse(bad).unwrap()).is_err(), "{bad}");
        }
        assert_eq!(verdict("GET", 200, &headers(&[("Cache-Control", "max-age=60"), ("Vary", "accept-encoding")])), "yes, for 60 s");
        assert_eq!(verdict("GET", 200, &headers(&[("Cache-Control", "no-cache")])), "checked each time");
        assert!(verdict("GET", 200, &headers(&[])).contains("no lifetime") && verdict("GET", 200, &headers(&[("Set-Cookie", "a")])).contains("cookies"));
        assert_eq!(verdict("POST", 200, &headers(&[])), "only GET is kept");
    }
}

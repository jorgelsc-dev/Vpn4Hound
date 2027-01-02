//! The views of the panel by protocol: what the packet history, the inspection and the caches say about each one.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

use wsbuilder::{obj, Json};

use crate::capture::views::{self, Ask, Peers};
use crate::changes;
use crate::files::{flag, home, int, items, lock_dir, mitm_db, num, packet_db, read_object, text, unix_now};
use crate::mitm::exchange::{header, Headers};
use crate::mitm::store::{self, Kind};
use crate::tunnel::dns::{normalize, Zone};
use crate::tunnel::server::{blocked_path, dns_cache_path, live_status};
use crate::web::{cache, settings, Panel};
use crate::Res;

/// Requests and connections read for a view.
const MAX_ROWS: i64 = 500;
/// What a page over HTTPS should tell the browser, and what it is for.
const PROTECTIONS: [(&str, &str); 3] =
    [("strict-transport-security", "HSTS"), ("content-security-policy", "CSP"), ("x-content-type-options", "nosniff")];

fn headers(row: &Json, name: &str) -> Headers {
    let part = |pair: &Json, at: usize| pair.at(at).and_then(Json::as_str).unwrap_or("").to_string();
    items(row, name).iter().map(|pair| (part(pair, 0), part(pair, 1))).collect()
}

/// True for what the chosen device sent, or without one.
fn is_of(ask: &Ask, row: &Json) -> bool {
    ask.device.as_deref().is_none_or(|device| text(row, "client") == device)
}

fn host(url: &str) -> &str {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    rest.split(['/', '?']).next().unwrap_or("")
}

fn list(set: &BTreeSet<String>) -> Json {
    Json::Array(set.iter().map(|name| name.as_str().into()).collect())
}

#[derive(Default)]
struct Site {
    requests: i64,
    errors: i64,
    bytes: i64,
    millis: i64,
    cached: i64,
    missing: BTreeSet<String>,
    plain: bool,
    /// An HTTPS page was seen, so that its protections are known.
    checked: bool,
    last: f64,
}

/// The requests that were read, by the transparent inspection and by the browser proxy, and what they have in common.
fn http(panel: &Panel, ask: &Ask, search: &str) -> Json {
    let since = unix_now() - ask.seconds as f64;
    let peers = Peers::load();
    let inspected = store::heads(&mitm_db(), Kind::Requests, since, MAX_ROWS).into_iter().map(|row| ("mitm", row));
    let browsed = panel.proxy.captures.heads(MAX_ROWS as usize).into_iter().filter(|row| num(row, "time") >= since).map(|row| ("http", row));
    let mut rows: Vec<(&str, Json)> = inspected.chain(browsed).filter(|(_, row)| is_of(ask, row) && text(row, "url").to_lowercase().contains(search)).collect();
    rows.sort_by(|a, b| num(&b.1, "time").total_cmp(&num(&a.1, "time")));
    let mut sites: HashMap<String, Site> = HashMap::new();
    let (mut methods, mut statuses, mut kinds) = (BTreeMap::<String, i64>::new(), BTreeMap::<String, i64>::new(), BTreeMap::<String, i64>::new());
    let mut requests = Vec::new();
    for (source, row) in &rows {
        let (url, method, mode, status) = (text(row, "url"), text(row, "method"), text(row, "mode"), int(row, "status", 0));
        // CONNECT is a tunnel that stayed encrypted, and WebSocket messages are not requests.
        if method == "CONNECT" || method.starts_with("WS") {
            continue;
        }
        let answer = headers(row, "responseHeaders");
        let kind = header(&answer, "content-type").split(';').next().unwrap_or("").trim().to_ascii_lowercase();
        let (bytes, millis) = (int(row, "upBytes", 0) + int(row, "downBytes", 0), int(row, "durationMs", 0));
        let from_cache = mode.strip_prefix("HTTP cache ").unwrap_or("");
        let is_plain = url.starts_with("http://");
        let site = sites.entry(host(url).to_string()).or_default();
        site.requests += 1;
        site.errors += i64::from(status >= 400 || !text(row, "error").is_empty());
        site.bytes += bytes;
        site.millis += millis;
        site.cached += i64::from(!from_cache.is_empty());
        site.plain |= is_plain;
        site.last = site.last.max(num(row, "time"));
        if !is_plain && kind == "text/html" && status == 200 {
            site.checked = true;
            site.missing.extend(PROTECTIONS.iter().filter(|(name, _)| header(&answer, name).is_empty()).map(|(_, short)| short.to_string()));
        }
        *methods.entry(method.into()).or_default() += 1;
        *statuses.entry(if status > 0 { format!("{}xx", status / 100) } else { "no answer".into() }).or_default() += 1;
        if !kind.is_empty() {
            *kinds.entry(kind.clone()).or_default() += 1;
        }
        if requests.len() < 300 {
            requests.push(obj! {
                "source" => *source, "id" => int(row, "id", 0), "at" => num(row, "time"), "method" => method, "url" => url, "status" => status, "type" => kind, "bytes" => bytes,
                "ms" => millis, "fromCache" => from_cache, "cacheable" => if status > 0 { cache::verdict(method, status, &answer) } else { String::new() },
                "plain" => is_plain, "note" => text(row, "note"), "device" => if *source == "mitm" { peers.name(text(row, "client")) } else { "browser proxy" },
            });
        }
    }
    let counts = |map: BTreeMap<String, i64>| {
        let mut list: Vec<(String, i64)> = map.into_iter().collect();
        list.sort_by_key(|(_, count)| -count);
        Json::Array(list.into_iter().take(10).map(|(name, count)| obj! { "name" => name, "count" => count }).collect())
    };
    let mut sites: Vec<(String, Site)> = sites.into_iter().collect();
    sites.sort_by(|a, b| b.1.requests.cmp(&a.1.requests).then_with(|| a.0.cmp(&b.0)));
    let sites = sites.into_iter().take(100).map(|(host, site)| {
        obj! {
            "host" => host, "requests" => site.requests, "errors" => site.errors, "bytes" => site.bytes, "ms" => site.millis / site.requests.max(1), "fromCache" => site.cached,
            "missing" => list(&site.missing), "checked" => site.checked, "plain" => site.plain, "last" => site.last,
        }
    });
    let kept = &panel.proxy.cache;
    obj! {
        "now" => unix_now(), "requests" => requests, "sites" => sites.collect::<Vec<_>>(), "methods" => counts(methods), "statuses" => counts(statuses), "types" => counts(kinds),
        "plain" => views::plain_http(&packet_db(), &peers, ask), "proxy" => panel.proxy.local().to_string(),
        "cache" => obj! { "stats" => kept.stats(), "entries" => kept.list(300), "plan" => settings::http_cache().to_json() },
    }
}

/// Adds what the inspection did with each name to the TLS view.
fn tls(ask: &Ask) -> Json {
    let mut view = views::tls(&packet_db(), &Peers::load(), ask);
    let mut connections = store::heads(&mitm_db(), Kind::Connections, unix_now() - ask.seconds as f64, MAX_ROWS);
    connections.retain(|row| is_of(ask, row));
    let (mut outcomes, mut totals) = (HashMap::<&str, &str>::new(), BTreeMap::<&str, i64>::new());
    for row in &connections {
        let mode = text(row, "mode");
        let outcome = match () {
            () if text(row, "errorStage") == "client_tls" => "refused by the device",
            () if !text(row, "error").is_empty() => "failed",
            () if mode.contains("decrypted") => "decrypted",
            () if mode.contains("passthrough") => "encrypted",
            () => continue,
        };
        *totals.entry(outcome).or_default() += 1;
        outcomes.entry(text(row, "sni")).or_insert(outcome); // the newest comes first
    }
    let sites = items(&view, "sites").iter().map(|site| {
        let mut site = site.clone();
        let outcome = outcomes.get(text(&site, "name")).copied().unwrap_or("not inspected");
        site.set("inspection", outcome);
        site
    });
    let sites: Vec<Json> = sites.collect();
    if flag(&view, "available") {
        view.set("sites", sites).set("inspection", Json::Object(totals.iter().map(|(name, count)| (name.to_string(), (*count).into())).collect()));
    }
    view
}

/// What the server showed last when somebody asked (its cached answers, its latest blocks), if it was a moment ago.
fn recent(path: &Path) -> Json {
    let shown = read_object(path);
    let age = unix_now() - num(&shown, "at");
    if live_status().is_none() || !(-1.0..60.0).contains(&age) {
        return obj! { "available" => false, "running" => live_status().is_some() };
    }
    let mut shown = shown;
    shown.set("available", true).set("running", true).set("shownAgo", age.max(0.0));
    shown
}

impl Panel {
    /// The answer of `/api/views/NAME`; `None` without such a view.
    pub(super) fn view(&self, name: &str, query: &[(String, String)]) -> Res<Option<Json>> {
        let ask = Ask::read(query)?;
        let search = query.iter().find(|(key, _)| key == "search").map_or(String::new(), |(_, value)| value.trim().to_lowercase());
        Ok(Some(match name {
            "traffic" => views::traffic(&packet_db(), &Peers::load(), &ask),
            "dns" => views::dns(&packet_db(), &Peers::load(), &ask),
            "dns-cache" => recent(&dns_cache_path()),
            "blocked" => recent(&blocked_path()),
            "http" => http(self, &ask, &search),
            "tls" => tls(&ask),
            "messages" => views::messages(&packet_db(), &Peers::load(), &ask),
            _ => return Ok(None),
        }))
    }
}

/// Changes one list of `dns.json` and checks the whole document before it is saved.
fn edit_dns(key: &str, change: impl FnOnce(Vec<Json>) -> Vec<Json>) -> Res<()> {
    let _lock = lock_dir(&home())?;
    let mut document = changes::document("dns.json", Json::object());
    Zone::compile(&document).map_err(|error| format!("dns.json has an error; correct it first in Server DNS. {error}"))?;
    let list = change(items(&document, key).to_vec());
    document.set(key, list);
    Zone::compile(&document)?;
    changes::replace("dns.json", &document)
}

/// Blocks, allows or keeps out of the cache one name and those under it, for everyone or one device; `remove` ends it.
/// Rules that do more than that (an upstream, a priority) are left as they are.
pub fn set_dns_rule(data: &Json) -> Res<String> {
    let (suffix, action, device) = (normalize(text(data, "suffix"))?, text(data, "action"), text(data, "device"));
    if !matches!(action, "allow" | "deny" | "no_cache" | "remove") {
        return Err("action must be allow, deny, no_cache or remove.".into());
    }
    let is_simple = |rule: &Json| ["upstream", "priority", "ttl"].iter().all(|field| rule.get(field).is_none()) && matches!(text(rule, "action"), "allow" | "deny" | "no_cache");
    let is_same = |rule: &Json| normalize(text(rule, "suffix")).as_ref() == Ok(&suffix) && text(rule, "device") == device && is_simple(rule);
    let mut removed = false;
    edit_dns("rules", |mut rules| {
        let before = rules.len();
        rules.retain(|rule| !is_same(rule));
        removed = rules.len() < before;
        if action != "remove" {
            let mut rule = obj! { "suffix" => suffix.as_str(), "action" => action };
            if !device.is_empty() {
                rule.set("device", device);
            }
            rules.push(rule);
        }
        rules
    })?;
    let what = match action {
        "allow" => "is always allowed",
        "deny" => "is blocked",
        "no_cache" => "is never cached",
        _ if removed => "has no rule of its own now",
        _ => return Err(format!("No simple rule for {suffix}. Edit dns.json in Server DNS.")),
    };
    Ok(format!("{suffix} {what}. The server applies it within 3 s."))
}

/// Adds a record of the operator, or removes it with `remove`.
pub fn set_dns_record(data: &Json) -> Res<String> {
    let (name, kind, value) = (normalize(text(data, "name"))?, text(data, "type").to_ascii_uppercase(), text(data, "value").trim());
    let is_same = |record: &Json| {
        let own = record.get("type").map_or("A", |_| text(record, "type"));
        normalize(text(record, "name")).as_ref() == Ok(&name) && own.eq_ignore_ascii_case(&kind) && text(record, "value") == value
    };
    let is_removal = flag(data, "remove");
    edit_dns("records", |mut records| {
        records.retain(|record| !is_same(record));
        if !is_removal {
            records.push(obj! { "name" => name.as_str(), "type" => kind.as_str(), "value" => value, "ttl" => int(data, "ttl", 300) });
        }
        records
    })?;
    Ok(format!("{name} {kind} {}. The server applies it within 3 s.", if is_removal { "removed" } else { "saved" }))
}

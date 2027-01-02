//! DNS for the peers: a private zone with their names, rules, and forwarding with failover.
//!
//! It runs in its own threads, so forwarding packets never waits for a lookup. Only counters are kept: names,
//! client addresses and answers are never logged.

use std::collections::{BTreeMap, VecDeque};
use std::net::{IpAddr, SocketAddr, UdpSocket};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
use std::sync::mpsc::{sync_channel, Receiver, TrySendError};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use vpn4hound_common::crypto;
use wsbuilder::{obj, Json};

use crate::bounded::Bounded;
use crate::files::{home, int, items, only_fields, read_json, text};
use crate::packet::u16_at;
use crate::security::Severity;
use crate::tunnel::blocklists::{self, Lists, Source};
use crate::Res;

const NOERROR: u8 = 0;
const FORMERR: u8 = 1;
const SERVFAIL: u8 = 2;
const NXDOMAIN: u8 = 3;
const NOTIMP: u8 = 4;
const REFUSED: u8 = 5;

const NEGATIVE_TTL: u32 = 30;
const MAX_CACHE_TTL: u32 = 3600;
const MAX_CACHE: usize = 4096;
/// Names of blocked questions kept for the security alerts of the server.
const MAX_HITS: usize = 256;
const DEFAULT_UPSTREAMS: [&str; 2] = ["1.1.1.1", "9.9.9.9"];
/// Names that never leave the server: `home.arpa` is reserved for home networks (RFC 8375).
const DEFAULT_ZONES: [&str; 1] = ["home.arpa"];
const AUTOMATIC_TTL: u32 = 60;
/// Services of the catalog answered at most, so a noisy network cannot fill the memory of the resolver.
const MAX_CATALOG: usize = 256;
const HTTPS: u16 = 65;

pub fn path() -> PathBuf {
    home().join("dns.json")
}

/// The name of the panel in the tunnel (`panel` in `dns.json`), `vpn.internal` unless the operator chose another.
pub fn panel_name() -> String {
    let zone = Zone::load().ok();
    zone.as_ref().and_then(Zone::panel_name).unwrap_or(crate::panel_tls::DEFAULT_NAME).to_string()
}

/// Lowercase ASCII name without the final dot.
pub(crate) fn normalize(name: &str) -> Res<String> {
    let name = name.trim().trim_end_matches('.').to_ascii_lowercase();
    let label = |label: &str| (1..=63).contains(&label.len()) && label.bytes().all(|b| b.is_ascii_graphic());
    if name.len() > 253 || !name.split('.').all(label) {
        return Err("Invalid DNS name (write international names in their xn-- form).".into());
    }
    Ok(name)
}

fn in_zone(name: &str, zone: &str) -> bool {
    name.strip_suffix(zone).is_some_and(|rest| rest.is_empty() || rest.ends_with('.'))
}

pub(crate) fn encode_name(name: &str) -> Vec<u8> {
    let mut out: Vec<u8> = name.split('.').flat_map(|label| std::iter::once(label.len() as u8).chain(label.bytes())).collect();
    out.push(0);
    out
}

/// `(name, offset after it)`, following a bounded number of compression pointers.
pub(crate) fn read_name(data: &[u8], mut at: usize) -> Option<(String, usize)> {
    let (mut name, mut end, mut jumps) = (String::new(), None, 0);
    loop {
        let length = usize::from(*data.get(at)?);
        match length >> 6 {
            3 => {
                jumps += 1;
                if jumps > 16 {
                    return None;
                }
                end = end.or(Some(at + 2));
                at = (length & 0x3f) << 8 | usize::from(*data.get(at + 1)?);
            }
            0 if length == 0 => return Some((name, end.unwrap_or(at + 1))),
            0 => {
                if !name.is_empty() {
                    name.push('.');
                }
                name.push_str(&String::from_utf8_lossy(data.get(at + 1..at + 1 + length)?).to_ascii_lowercase());
                at += 1 + length;
            }
            _ => return None,
        }
    }
}

struct Query<'a> {
    flags: u16,
    name: String,
    kind: u16,
    class: u16,
    raw: &'a [u8],
    question: &'a [u8],
}

fn parse_query(raw: &[u8]) -> Option<Query<'_>> {
    let flags = u16_at(raw, 2)?;
    if raw.len() < 12 || flags & 0x8000 != 0 || raw[4..10] != [0, 1, 0, 0, 0, 0] {
        return None;
    }
    let (name, end) = read_name(raw, 12)?;
    Some(Query { flags, name, kind: u16_at(raw, end)?, class: u16_at(raw, end + 2)?, raw, question: &raw[12..end + 4] })
}

fn type_code(name: &str) -> Option<u16> {
    Some(match name {
        "A" => 1,
        "CNAME" => 5,
        "PTR" => 12,
        "MX" => 15,
        "TXT" => 16,
        "AAAA" => 28,
        "SRV" => 33,
        _ => return None,
    })
}

fn type_name(code: u16) -> String {
    let known = ["A", "CNAME", "PTR", "MX", "TXT", "AAAA", "SRV"].into_iter().find(|name| type_code(name) == Some(code));
    let other = match code {
        2 => Some("NS"),
        6 => Some("SOA"),
        HTTPS => Some("HTTPS"),
        _ => None,
    };
    known.or(other).map_or_else(|| format!("TYPE{code}"), String::from)
}

#[derive(Clone, PartialEq)]
struct Record {
    name: String,
    kind: u16,
    ttl: u32,
    data: Vec<u8>,
    priority: i64,
}

fn encode_value(kind: &str, value: &str) -> Res<Vec<u8>> {
    let ip = || value.parse::<IpAddr>().ok();
    let parts: Vec<&str> = value.split_whitespace().collect();
    // Leading numbers, then a host name.
    let numbers_and_host = |count: usize| {
        let numbers = parts[..count.min(parts.len())].iter().map(|part| part.parse::<u16>().ok()).collect::<Option<Vec<_>>>()?;
        let host = (parts.len() == count + 1).then(|| normalize(parts[count]).ok())??;
        Some([numbers.into_iter().flat_map(u16::to_be_bytes).collect(), encode_name(&host)].concat())
    };
    let encoded = match (kind, ip()) {
        ("A", Some(IpAddr::V4(ip))) => Some(ip.octets().to_vec()),
        ("AAAA", Some(IpAddr::V6(ip))) => Some(ip.octets().to_vec()),
        ("CNAME" | "PTR", _) => Some(encode_name(&normalize(value)?)),
        ("TXT", _) if (1..=1024).contains(&value.len()) => {
            Some(value.as_bytes().chunks(255).flat_map(|chunk| std::iter::once(chunk.len() as u8).chain(chunk.iter().copied())).collect())
        }
        ("MX", _) => numbers_and_host(1),
        ("SRV", _) => numbers_and_host(3),
        _ => None,
    };
    encoded.ok_or_else(|| {
        let hint = match kind {
            "A" => "an IPv4 address",
            "AAAA" => "an IPv6 address",
            "MX" => "'preference host'",
            "SRV" => "'priority weight port target'",
            _ => "valid text",
        };
        format!("{kind} value must be {hint}")
    })
}

#[derive(Clone, Copy, PartialEq)]
enum Action {
    Allow,
    Deny,
    Local,
    NoCache,
}

struct Rule {
    suffix: String,
    action: Action,
    priority: i64,
    device: Option<String>,
    upstream: Option<SocketAddr>,
}

pub fn parse_upstream(text: &str) -> Res<SocketAddr> {
    let text = text.trim();
    let address = text.parse::<SocketAddr>().ok().or_else(|| Some(SocketAddr::new(text.parse().ok()?, 53)));
    address.filter(|address| address.port() != 0).ok_or_else(|| format!("Invalid DNS upstream: {text:?}. Use an IP address, optionally with a port."))
}

/// How long answers stay in the cache, and how many.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CachePolicy {
    pub size: usize,
    pub min_ttl: u32,
    pub max_ttl: u32,
    pub negative_ttl: u32,
}

impl Default for CachePolicy {
    fn default() -> Self {
        CachePolicy { size: MAX_CACHE, min_ttl: 0, max_ttl: MAX_CACHE_TTL, negative_ttl: NEGATIVE_TTL }
    }
}

fn cache_policy(document: &Json) -> Res<CachePolicy> {
    let Some(cache) = document.get("cache").filter(|cache| !matches!(cache, Json::Null)) else { return Ok(CachePolicy::default()) };
    if !only_fields(cache, &["size", "min_ttl", "max_ttl", "negative_ttl"]) {
        return Err("cache accepts size, min_ttl, max_ttl and negative_ttl.".into());
    }
    let number = |name: &str, default: i64, least: i64, most: i64| {
        let value = int(cache, name, default);
        let is_number = cache.get(name).is_none_or(|value| value.as_i64().is_some());
        (is_number && (least..=most).contains(&value)).then_some(value).ok_or_else(|| format!("cache.{name} must be between {least} and {most}."))
    };
    let policy = CachePolicy {
        size: number("size", MAX_CACHE as i64, 0, 200_000)? as usize,
        min_ttl: number("min_ttl", 0, 0, 3600)? as u32,
        max_ttl: number("max_ttl", MAX_CACHE_TTL.into(), 1, 86400)? as u32,
        negative_ttl: number("negative_ttl", NEGATIVE_TTL.into(), 1, 3600)? as u32,
    };
    if policy.min_ttl > policy.max_ttl {
        return Err("cache.min_ttl cannot be above cache.max_ttl.".into());
    }
    Ok(policy)
}

/// A service of the private network, found by mDNS, that the resolver also answers by unicast DNS-SD.
#[derive(Clone, Debug, PartialEq)]
pub struct Advertised {
    /// Instance name, as the device chose it (`Office printer`).
    pub instance: String,
    /// `_ipp._tcp` and the like.
    pub kind: String,
    /// Host name without `.local`.
    pub host: String,
    pub port: u16,
    pub addresses: Vec<IpAddr>,
    pub txt: Vec<Vec<u8>>,
}

/// Wire form of a name from its labels; a label longer than 63 bytes is cut at a character boundary.
fn encode_labels(labels: &[&str]) -> Vec<u8> {
    let mut out = Vec::new();
    for label in labels.iter().filter(|label| !label.is_empty()) {
        let mut end = label.len().min(63);
        while !label.is_char_boundary(end) {
            end -= 1;
        }
        out.push(end as u8);
        out.extend(&label.as_bytes()[..end]);
    }
    out.push(0);
    out
}

/// How [`read_name`] shows the same labels, to compare with questions.
fn shown(labels: &[&str]) -> String {
    let wire = encode_labels(labels);
    read_name(&wire, 0).map(|(name, _)| name).unwrap_or_default()
}

/// A host label from an mDNS host name: `HP-Office.local.` → `hp-office`.
fn host_label(host: &str) -> String {
    let host = host.trim_end_matches('.').trim_end_matches(".local");
    let label: String = host.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c.to_ascii_lowercase() } else { '-' }).collect();
    let label = label.trim_matches('-');
    if label.is_empty() { "device".into() } else { label.chars().take(63).collect() }
}

/// The records of DNS-SD (RFC 6763) for the services, under `domain`.
fn catalog_records(services: &[Advertised], domain: &str) -> Vec<Record> {
    let mut records = Vec::new();
    let mut push = |name: String, kind: u16, data: Vec<u8>| {
        let record = Record { name, kind, ttl: AUTOMATIC_TTL, data, priority: 0 };
        if !records.contains(&record) {
            records.push(record);
        }
    };
    let domain_labels: Vec<&str> = domain.split('.').collect();
    fn under<'a>(first: &[&'a str], domain: &[&'a str]) -> Vec<&'a str> {
        first.iter().chain(domain).copied().collect()
    }
    for browse in ["b", "lb", "db"] {
        push(shown(&under(&[browse, "_dns-sd", "_udp"], &domain_labels)), 12, encode_labels(&domain_labels));
    }
    for service in services.iter().take(MAX_CATALOG) {
        let kind: Vec<&str> = service.kind.split('.').filter(|label| !label.is_empty()).collect();
        if kind.len() != 2 || !kind.iter().all(|label| label.starts_with('_')) {
            continue;
        }
        let type_name = under(&kind, &domain_labels);
        let instance = under(&[&[service.instance.as_str()][..], &kind].concat(), &domain_labels);
        let host = host_label(&service.host);
        let host_name = under(&[host.as_str()], &domain_labels);
        push(shown(&under(&["_services", "_dns-sd", "_udp"], &domain_labels)), 12, encode_labels(&type_name));
        push(shown(&type_name), 12, encode_labels(&instance));
        let srv = [&[0, 0, 0, 0][..], &service.port.to_be_bytes(), &encode_labels(&host_name)].concat();
        push(shown(&instance), 33, srv);
        let txt: Vec<u8> = if service.txt.is_empty() {
            vec![0]
        } else {
            service.txt.iter().take(32).flat_map(|entry| std::iter::once(entry.len().min(255) as u8).chain(entry.iter().take(255).copied())).collect()
        };
        push(shown(&instance), 16, txt);
        for ip in &service.addresses {
            let (kind, data) = match ip {
                IpAddr::V4(ip) => (1, ip.octets().to_vec()),
                IpAddr::V6(ip) => (28, ip.octets().to_vec()),
            };
            push(shown(&host_name), kind, data);
        }
    }
    records
}

/// A validated `dns.json`.
pub struct Zone {
    pub enabled: bool,
    /// Devices may ask no other resolver: DNS (53) and DNS over TLS (853) elsewhere is dropped.
    pub enforce: bool,
    pub blocklists: Vec<Source>,
    pub cache: CachePolicy,
    suffix: String,
    upstreams: Vec<SocketAddr>,
    timeout: Duration,
    block_rebinding: bool,
    records: Vec<Record>,
    rules: Vec<Rule>,
    /// Name of the panel in the tunnel; `None` when the operator turned it off with `"panel": ""`.
    panel: Option<String>,
    /// Suffixes answered only here, like the suffix of the devices.
    zones: Vec<String>,
    /// Whether services found by mDNS on the networks of the server are answered by DNS-SD.
    pub catalog: bool,
}

fn priority(item: &Json) -> Res<i64> {
    match item.get("priority") {
        None => Ok(100),
        Some(&Json::Int(value @ 0..=1_000_000)) => Ok(value),
        _ => Err("priority must be between 0 and 1000000".into()),
    }
}

fn list<'a>(document: &'a Json, key: &str) -> Res<&'a [Json]> {
    match document.get(key) {
        None | Some(Json::Array(_)) => Ok(items(document, key)),
        _ => Err(format!("{key} must be a list.")),
    }
}

impl Zone {
    pub fn compile(document: &Json) -> Res<Zone> {
        const FIELDS: [&str; 13] = [
            "enabled", "suffix", "upstreams", "timeout", "block_rebinding", "records", "rules", "enforce", "cache", "blocklists", "panel", "zones", "catalog",
        ];
        if !only_fields(document, &FIELDS) {
            return Err(format!("dns.json accepts {}.", FIELDS.join(", ")));
        }
        if document.get("enforce").is_some_and(|value| value.as_bool().is_none()) {
            return Err("enforce must be true or false.".into());
        }
        let suffix = normalize(document.get("suffix").map_or(Some("vpn4hound.internal"), Json::as_str).ok_or("suffix must be a name.")?)?;
        let upstreams = match document.get("upstreams") {
            None => DEFAULT_UPSTREAMS.iter().map(|text| parse_upstream(text)).collect::<Res<_>>()?,
            Some(_) => list(document, "upstreams")?.iter().map(|item| parse_upstream(item.as_str().unwrap_or(""))).collect::<Res<_>>()?,
        };
        let timeout = document.get("timeout").map_or(Some(2.0), Json::as_f64).filter(|t| (0.2..=5.0).contains(t));
        let timeout = Duration::from_secs_f64(timeout.ok_or("timeout must be between 0.2 and 5 seconds.")?);
        let mut records = Vec::new();
        for item in list(document, "records")? {
            if !only_fields(item, &["name", "type", "value", "ttl", "priority"]) {
                return Err("records accept name, type, value, ttl and priority.".into());
            }
            let kind = item.get("type").map_or(Some("A"), Json::as_str).unwrap_or("").to_ascii_uppercase();
            let ttl = u32::try_from(int(item, "ttl", 300)).ok().filter(|ttl| (1..=86400).contains(ttl));
            records.push(Record {
                name: normalize(text(item, "name"))?,
                kind: type_code(&kind).ok_or("Unsupported record type.")?,
                ttl: ttl.ok_or("TTL must be between 1 and 86400 seconds.")?,
                data: encode_value(&kind, text(item, "value"))?,
                priority: priority(item)?,
            });
        }
        records.sort_by_key(|record| -record.priority);
        let mut rules = Vec::new();
        for item in list(document, "rules")? {
            if !only_fields(item, &["suffix", "action", "priority", "device", "upstream", "ttl"]) {
                return Err("rules accept suffix, action, priority, device, upstream and ttl.".into());
            }
            let optional = |key| item.get(key).and_then(Json::as_str).filter(|value| !value.is_empty());
            rules.push(Rule {
                suffix: normalize(text(item, "suffix"))?,
                action: match text(item, "action") {
                    "allow" | "upstream" => Action::Allow,
                    "deny" => Action::Deny,
                    "local" => Action::Local,
                    "no_cache" => Action::NoCache,
                    _ => return Err("Rule action must be allow, deny, local, upstream or no_cache.".into()),
                },
                priority: priority(item)?,
                device: optional("device").map(String::from),
                upstream: optional("upstream").map(parse_upstream).transpose()?,
            });
        }
        rules.sort_by(|a, b| (b.priority, b.suffix.len(), &a.suffix).cmp(&(a.priority, a.suffix.len(), &b.suffix)));
        let panel = match document.get("panel").map(Json::as_str) {
            None => Some(crate::panel_tls::DEFAULT_NAME.to_string()),
            Some(Some("")) => None,
            Some(Some(name)) => Some(normalize(name)?),
            Some(None) => return Err("panel must be a name, or \"\" for none.".into()),
        };
        let zones = match document.get("zones") {
            None => DEFAULT_ZONES.iter().map(|zone| zone.to_string()).collect(),
            Some(_) => list(document, "zones")?.iter().map(|zone| normalize(zone.as_str().unwrap_or(""))).collect::<Res<Vec<_>>>()?,
        };
        if document.get("catalog").is_some_and(|value| value.as_bool().is_none()) {
            return Err("catalog must be true or false.".into());
        }
        Ok(Zone {
            panel,
            zones,
            catalog: document.get("catalog") == Some(&Json::Bool(true)),
            enabled: document.get("enabled") != Some(&Json::Bool(false)),
            enforce: document.get("enforce") == Some(&Json::Bool(true)),
            blocklists: blocklists::compile(document)?,
            cache: cache_policy(document)?,
            suffix,
            upstreams,
            timeout,
            block_rebinding: document.get("block_rebinding") != Some(&Json::Bool(false)),
            records,
            rules,
        })
    }

    /// Adds what the server knows and `dns.json` cannot: the panel name points to the addresses of the server in the
    /// tunnel, with an HTTPS record that announces HTTP/3. Records of the operator for the same name win.
    pub fn with_server(mut self, addresses: &[IpAddr], http2: bool) -> Zone {
        let Some(name) = self.panel.clone() else { return self };
        let mut automatic = Vec::new();
        for ip in addresses {
            let (kind, data) = match ip {
                IpAddr::V4(ip) => (1, ip.octets().to_vec()),
                IpAddr::V6(ip) => (28, ip.octets().to_vec()),
            };
            automatic.push(Record { name: name.clone(), kind, ttl: AUTOMATIC_TTL, data, priority: -1 });
        }
        // SvcPriority 1 and the same name (.), then alpn, no-default-alpn (not even HTTP/1.1 over TCP) and port (RFC 9460).
        let alpn = [&[2][..], b"h3", if http2 { b"\x02h2\x08http/1.1" } else { b"" }].concat();
        let mut https = vec![0, 1, 0];
        let port = crate::web::tunnel::PORT.to_be_bytes();
        for (key, value) in [(1u16, Some(&alpn[..])), (2, (!http2).then_some(&[][..])), (3, Some(&port[..]))] {
            if let Some(value) = value {
                https.extend([&key.to_be_bytes()[..], &(value.len() as u16).to_be_bytes(), value].concat());
            }
        }
        automatic.push(Record { name: name.clone(), kind: HTTPS, ttl: AUTOMATIC_TTL, data: https, priority: -1 });
        automatic.retain(|record| !self.records.iter().any(|own| own.name == record.name && own.kind == record.kind));
        self.records.extend(automatic);
        self
    }

    pub fn panel_name(&self) -> Option<&str> {
        self.panel.as_deref()
    }

    pub fn zones(&self) -> &[String] {
        &self.zones
    }

    /// The domain of the catalog: the first of `zones`.
    fn catalog_domain(&self) -> Option<&str> {
        self.zones.first().map(String::as_str).filter(|_| self.catalog)
    }

    fn is_local(&self, name: &str) -> bool {
        in_zone(name, &self.suffix) || self.panel.as_ref().is_some_and(|panel| in_zone(name, panel)) || self.zones.iter().any(|zone| in_zone(name, zone))
    }

    /// The zone of `dns.json`. Without the file the DNS is on: only it knows the name of the panel.
    pub fn load() -> Res<Zone> {
        Zone::compile(&if path().exists() { read_json(&path())? } else { Json::object() })
    }

    /// The addresses that the server itself asks.
    pub fn upstream_addresses(&self) -> Vec<IpAddr> {
        self.upstreams.iter().map(SocketAddr::ip).collect()
    }

    fn rule(&self, name: &str, device: Option<&str>) -> Option<&Rule> {
        self.rules.iter().find(|rule| in_zone(name, &rule.suffix) && (rule.device.is_none() || rule.device.as_deref() == device))
    }
}

#[derive(Clone)]
pub struct Device {
    pub name: String,
    pub addresses: Vec<IpAddr>,
}

type CacheKey = (String, u16, Option<SocketAddr>);
type Cache = Bounded<CacheKey, Kept>;

/// A reply that is given again until it expires.
struct Kept {
    stored: Instant,
    expires: Instant,
    reply: Vec<u8>,
    hits: i64,
}

const COUNTERS: [&str; 14] = [
    "queries", "local", "cacheHits", "upstream", "nxdomain", "servfail", "refused", "timeouts", "failovers", "rebindingBlocked", "formerr",
    "denied", "blocklisted", "cacheFlushes",
];

/// A question that a block list stopped.
#[derive(Clone, Debug)]
pub struct Hit {
    pub client: IpAddr,
    pub list: String,
    pub category: String,
    pub alert: Option<Severity>,
    pub name: String,
}

struct Shared {
    zone: Zone,
    devices: Vec<Device>,
    cache: Cache,
    upstreams: BTreeMap<String, (i64, i64)>,
    lists: Arc<Lists>,
    list_hits: BTreeMap<String, i64>,
    hits: VecDeque<Hit>,
    catalog: Vec<Advertised>,
    catalog_records: Vec<Record>,
}

/// Answers DNS messages. Cheap to share: the lock is never held while waiting for an upstream.
pub struct Resolver {
    shared: Mutex<Shared>,
    counters: [AtomicI64; COUNTERS.len()],
    micros: AtomicI64,
    /// The latest load of the block lists; an older one that ends later is thrown away.
    generation: AtomicU64,
}

pub(crate) fn is_private(ip: IpAddr) -> bool {
    match ip.to_canonical() {
        IpAddr::V4(ip) => {
            let [a, b, ..] = ip.octets();
            ip.is_private() || ip.is_loopback() || ip.is_link_local() || a == 0 || a == 100 && b & 0xc0 == 64
        }
        IpAddr::V6(ip) => ip.is_loopback() || ip.is_unspecified() || matches!(ip.segments()[0] & 0xffc0, 0xfe80 | 0xfec0) || ip.segments()[0] & 0xfe00 == 0xfc00,
    }
}

pub(crate) struct Answer {
    pub rcode: u8,
    ttl: u32,
    pub addresses: Vec<IpAddr>,
    targets: Vec<String>,
}

pub(crate) fn read_answer(data: &[u8]) -> Option<Answer> {
    let mut at = 12;
    for _ in 0..u16_at(data, 4)? {
        at = read_name(data, at)?.1 + 4;
    }
    let count = u16_at(data, 6)?;
    let ttl = if count == 0 { NEGATIVE_TTL } else { MAX_CACHE_TTL };
    let mut answer = Answer { rcode: data[3] & 0xf, ttl, addresses: vec![], targets: vec![] };
    for _ in 0..count {
        at = read_name(data, at)?.1;
        let kind = u16_at(data, at)?;
        answer.ttl = answer.ttl.min(u32::from_be_bytes(data.get(at + 4..at + 8)?.try_into().ok()?));
        let value = data.get(at + 10..at + 10 + usize::from(u16_at(data, at + 8)?))?;
        match (kind, value.len()) {
            (1, 4) => answer.addresses.push(<[u8; 4]>::try_from(value).ok()?.into()),
            (28, 16) => answer.addresses.push(<[u8; 16]>::try_from(value).ok()?.into()),
            (5 | 39, _) => answer.targets.push(read_name(data, at + 10)?.0),
            _ => {}
        }
        at += 10 + value.len();
    }
    Some(answer)
}

fn respond(query: &Query, rcode: u8, records: &[Record], authoritative: bool) -> Vec<u8> {
    let flags = 0x8080 | query.flags & 0x7900 | u16::from(authoritative) << 10 | u16::from(rcode);
    let mut out = [&query.raw[..2], &flags.to_be_bytes(), &[0, 1], &(records.len() as u16).to_be_bytes(), &[0; 4], query.question].concat();
    for record in records {
        out.extend([0xc0, 0x0c]);
        out.extend(record.kind.to_be_bytes());
        out.extend([0, 1]);
        out.extend(record.ttl.to_be_bytes());
        out.extend((record.data.len() as u16).to_be_bytes());
        out.extend(&record.data);
    }
    out
}

impl Resolver {
    pub fn new(zone: Zone) -> Resolver {
        let cache = Bounded::new(zone.cache.size.max(1));
        let shared = Shared {
            zone, devices: vec![], cache, upstreams: BTreeMap::new(), lists: Arc::default(), list_hits: BTreeMap::new(), hits: VecDeque::new(),
            catalog: vec![], catalog_records: vec![],
        };
        Resolver { shared: Mutex::new(shared), counters: Default::default(), micros: AtomicI64::new(0), generation: AtomicU64::new(0) }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Shared> {
        self.shared.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn count(&self, name: &str) {
        if let Some(index) = COUNTERS.iter().position(|counter| *counter == name) {
            self.counters[index].fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Swaps the zone; the devices and the loaded block lists stay until new lists are loaded.
    pub fn replace(&self, zone: Zone) {
        let mut shared = self.lock();
        shared.cache = Bounded::new(zone.cache.size.max(1));
        shared.catalog_records = zone.catalog_domain().map(|domain| catalog_records(&shared.catalog, domain)).unwrap_or_default();
        shared.zone = zone;
    }

    /// Forgets every cached answer; returns how many there were.
    pub fn flush(&self) -> usize {
        let mut shared = self.lock();
        let count = shared.cache.len();
        shared.cache = Bounded::new(shared.zone.cache.size.max(1));
        self.count("cacheFlushes");
        count
    }

    /// Forgets the cached answers of `name` and of the names under it; returns how many.
    pub fn forget(&self, name: &str) -> Res<usize> {
        let name = normalize(name)?;
        Ok(self.lock().cache.retain(|(cached, ..)| !in_zone(cached, &name)))
    }

    /// The answers that are valid now, the most used first. They are names that devices asked for: only for who asks to
    /// see them, never for the status or the logs.
    pub fn cached(&self, most: usize) -> Json {
        let (shared, now) = (self.lock(), Instant::now());
        let mut valid: Vec<(&CacheKey, &Kept)> = shared.cache.iter().filter(|(_, kept)| kept.expires > now).collect();
        valid.sort_by(|(a, x), (b, y)| y.hits.cmp(&x.hits).then_with(|| y.stored.cmp(&x.stored)).then_with(|| a.cmp(b)));
        let entries = valid.iter().take(most).map(|((name, kind, upstream), kept)| {
            let answer = read_answer(&kept.reply);
            let (rcode, values) = answer.map_or((SERVFAIL, vec![]), |answer| {
                (answer.rcode, answer.targets.into_iter().chain(answer.addresses.iter().map(IpAddr::to_string)).take(16).map(Json::from).collect())
            });
            obj! {
                "name" => name.as_str(), "type" => type_name(*kind), "answers" => values, "missing" => rcode == NXDOMAIN, "hits" => kept.hits,
                "ttl" => (kept.expires - now).as_secs() as i64, "age" => (now - kept.stored).as_secs() as i64, "bytes" => kept.reply.len() as i64,
                "upstream" => upstream.map(|upstream| upstream.to_string()),
            }
        });
        obj! { "entries" => entries.collect::<Vec<_>>(), "total" => valid.len() as i64, "size" => shared.zone.cache.size as i64 }
    }

    /// Loads `sources` in a thread of its own; questions keep the previous lists until it ends.
    pub fn load_lists(self: &Arc<Self>, sources: Vec<Source>) {
        let generation = self.generation.fetch_add(1, Ordering::SeqCst) + 1;
        let resolver = self.clone();
        let spawned = thread::Builder::new().name("dns-blocklists".into()).spawn(move || {
            let lists = Arc::new(Lists::load(&sources));
            if resolver.generation.load(Ordering::SeqCst) == generation {
                let mut shared = resolver.lock();
                shared.lists = lists;
                shared.list_hits.clear();
            }
        });
        if let Err(error) = spawned {
            eprintln!("Cannot load the DNS block lists: {error}");
        }
    }

    /// The questions that lists stopped since the last call.
    pub fn take_hits(&self) -> Vec<Hit> {
        self.lock().hits.drain(..).collect()
    }

    pub fn set_devices(&self, devices: Vec<Device>) {
        self.lock().devices = devices;
    }

    /// The services of the private network that the catalog found last.
    pub fn set_catalog(&self, mut services: Vec<Advertised>) {
        services.truncate(MAX_CATALOG);
        let mut shared = self.lock();
        shared.catalog_records = shared.zone.catalog_domain().map(|domain| catalog_records(&services, domain)).unwrap_or_default();
        shared.catalog = services;
    }

    pub fn handle(&self, raw: &[u8], client: IpAddr) -> Option<Vec<u8>> {
        let started = Instant::now();
        let Some(query) = parse_query(raw) else {
            self.count("formerr");
            return (raw.len() >= 12).then(|| [&raw[..2], &[0x80, FORMERR], &[0; 8]].concat());
        };
        self.count("queries");
        let reply = self.resolve(&query, client.to_canonical());
        self.micros.fetch_add(started.elapsed().as_micros() as i64, Ordering::Relaxed);
        Some(reply)
    }

    fn fail(&self, query: &Query, rcode: u8, authoritative: bool) -> Vec<u8> {
        self.count(match rcode {
            NXDOMAIN => "nxdomain",
            SERVFAIL => "servfail",
            REFUSED => "refused",
            _ => "formerr",
        });
        respond(query, rcode, &[], authoritative)
    }

    fn resolve(&self, query: &Query, client: IpAddr) -> Vec<u8> {
        if query.flags >> 11 & 0xf != 0 || query.class != 1 {
            return respond(query, NOTIMP, &[], false);
        }
        let name = &query.name;
        let mut shared = self.lock();
        let zone = &shared.zone;
        let device = shared.devices.iter().find(|device| device.addresses.contains(&client)).map(|device| device.name.as_str());
        let rule = zone.rule(name, device);
        let action = rule.map(|rule| rule.action);
        if action == Some(Action::Deny) {
            self.count("denied");
            return self.fail(query, NXDOMAIN, true);
        }
        // The name of a device that is asked for; `device` stays the one that asks.
        let asked = name.strip_suffix(&zone.suffix).and_then(|label| label.strip_suffix('.'));
        let asked = asked.filter(|_| zone.panel.as_ref() != Some(name)); // a device called like the panel never takes its name
        let is_device = asked.is_some_and(|label| shared.devices.iter().any(|device| device.name.eq_ignore_ascii_case(label)));
        // What the network announces over mDNS never replaces a name of the operator, the panel or a device.
        let is_owned = is_device || zone.records.iter().any(|record| record.name == *name);
        let catalog = shared.catalog_records.iter().filter(|_| !is_owned);
        let mut found: Vec<Record> = zone.records.iter().chain(catalog).filter(|record| record.name == *name && record.kind == query.kind).cloned().collect();
        if let Some(label) = asked {
            let addresses = shared.devices.iter().filter(|device| device.name.eq_ignore_ascii_case(label)).flat_map(|device| &device.addresses);
            found.extend(addresses.filter_map(|ip| {
                let (kind, data) = match ip {
                    IpAddr::V4(ip) => (1, ip.octets().to_vec()),
                    IpAddr::V6(ip) => (28, ip.octets().to_vec()),
                };
                (kind == query.kind).then(|| Record { name: name.clone(), kind, ttl: 60, data, priority: 0 })
            }));
        }
        if !found.is_empty() {
            self.count("local");
            return respond(query, NOERROR, &found, true);
        }
        if zone.is_local(name) || action == Some(Action::Local) {
            // The private zone never leaks to public resolvers. A name that exists without this kind of record is not missing.
            return if is_owned { respond(query, NOERROR, &[], true) } else { self.fail(query, NXDOMAIN, true) };
        }
        let own_upstream = rule.and_then(|rule| rule.upstream);
        let cacheable = action != Some(Action::NoCache);
        // A rule that allows the name is an exception to the lists.
        if action != Some(Action::Allow) {
            let device = device.map(String::from);
            if let Some(list) = shared.lists.clone().find(name, device.as_deref()) {
                self.count("blocklisted");
                *shared.list_hits.entry(list.id.clone()).or_default() += 1;
                // Only hits that raise an alert are queued, once per device and list, so one device cannot fill the queue.
                let queued = shared.hits.iter().any(|hit| hit.client == client && hit.list == list.id);
                if list.alert.is_some() && !queued && shared.hits.len() < MAX_HITS {
                    let hit = Hit { client, list: list.id.clone(), category: list.category.clone(), alert: list.alert, name: name.clone() };
                    shared.hits.push_back(hit);
                }
                drop(shared);
                return self.fail(query, NXDOMAIN, true);
            }
        }
        drop(shared);
        self.forward(query, own_upstream, cacheable)
    }

    fn forward(&self, query: &Query, own_upstream: Option<SocketAddr>, cacheable: bool) -> Vec<u8> {
        let key = (query.name.clone(), query.kind, own_upstream);
        let mut shared = self.lock();
        if let Some(kept) = shared.cache.get_mut(&key).filter(|kept| cacheable && kept.expires > Instant::now()) {
            self.count("cacheHits");
            kept.hits += 1;
            return [&query.raw[..2], &kept.reply[2..]].concat();
        }
        let upstreams = own_upstream.map_or_else(|| shared.zone.upstreams.clone(), |upstream| vec![upstream]);
        let (timeout, block_rebinding, suffix) = (shared.zone.timeout, shared.zone.block_rebinding, shared.zone.suffix.clone());
        let cache_policy = shared.zone.cache;
        let cacheable = cacheable && cache_policy.size > 0;
        drop(shared);
        for (index, upstream) in upstreams.iter().enumerate() {
            let reply = ask(*upstream, query, timeout);
            {
                let mut shared = self.lock();
                let state = shared.upstreams.entry(upstream.to_string()).or_default();
                *(if reply.is_ok() { &mut state.0 } else { &mut state.1 }) += 1;
            }
            let answer = match &reply {
                Ok(reply) => read_answer(reply),
                Err(error) => {
                    if matches!(error.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) {
                        self.count("timeouts");
                    }
                    None
                }
            };
            let Some((answer, reply)) = answer.zip(reply.ok()) else {
                if index + 1 < upstreams.len() {
                    self.count("failovers");
                }
                continue;
            };
            // A public resolver may never point clients into the private zone or at private addresses.
            if answer.targets.iter().any(|name| in_zone(name, &suffix)) || block_rebinding && answer.addresses.iter().any(|ip| is_private(*ip)) {
                self.count("rebindingBlocked");
                return self.fail(query, REFUSED, false);
            }
            self.count("upstream");
            if answer.rcode == NXDOMAIN {
                self.count("nxdomain");
            }
            let truncated = reply[2] & 0x02 != 0;
            if cacheable && !truncated && matches!(answer.rcode, NOERROR | NXDOMAIN) {
                let limit = if answer.rcode == NOERROR { cache_policy.max_ttl } else { cache_policy.negative_ttl };
                let ttl = answer.ttl.max(cache_policy.min_ttl).clamp(1, limit.max(1));
                let stored = Instant::now();
                self.lock().cache.insert(key, Kept { stored, expires: stored + Duration::from_secs(ttl.into()), reply: reply.clone(), hits: 0 });
            }
            return reply;
        }
        self.fail(query, SERVFAIL, false)
    }

    pub fn status(&self) -> Json {
        let shared = self.lock();
        let mut out = Json::object();
        for (name, counter) in COUNTERS.iter().zip(&self.counters) {
            out.set(name, counter.load(Ordering::Relaxed));
        }
        let queries = int(&out, "queries", 0).max(1);
        out.set("latencyMsAvg", (self.micros.load(Ordering::Relaxed) / queries) as f64 / 1000.0);
        out.set("cached", shared.cache.len() as i64);
        let policy = shared.zone.cache;
        out.set("cache", obj! {
            "size" => policy.size as i64, "minTtl" => i64::from(policy.min_ttl), "maxTtl" => i64::from(policy.max_ttl),
            "negativeTtl" => i64::from(policy.negative_ttl),
        });
        out.set("enforced", shared.zone.enforce);
        let mut lists = shared.lists.status();
        lists.set("hits", Json::Object(shared.list_hits.iter().map(|(id, count)| (id.clone(), Json::Int(*count))).collect()));
        out.set("blocklists", lists);
        out.set("records", (shared.zone.records.len() + shared.devices.iter().map(|device| device.addresses.len()).sum::<usize>()) as i64);
        out.set("suffix", shared.zone.suffix.as_str());
        out.set("panel", shared.zone.panel.as_deref().map_or(Json::Null, Json::from));
        out.set("zones", shared.zone.zones.iter().map(|zone| Json::from(zone.as_str())).collect::<Vec<_>>());
        let catalog = shared.catalog.iter().map(|service| {
            obj! {
                "instance" => service.instance.as_str(), "type" => service.kind.as_str(), "host" => host_label(&service.host), "port" => i64::from(service.port),
                "addresses" => service.addresses.iter().map(|ip| Json::from(ip.to_string())).collect::<Vec<_>>(),
            }
        });
        out.set("catalog", obj! { "enabled" => shared.zone.catalog, "domain" => shared.zone.zones.first().map_or("", String::as_str), "services" => catalog.collect::<Vec<_>>() });
        out.set("rules", shared.zone.rules.len() as i64);
        let upstreams = shared.zone.upstreams.iter().map(|upstream| {
            let (ok, failed) = shared.upstreams.get(&upstream.to_string()).copied().unwrap_or_default();
            (upstream.to_string(), obj! { "ok" => ok, "failed" => failed })
        });
        out.set("upstreams", Json::Object(upstreams.collect()));
        out
    }
}

/// One lookup with a fresh id and source port; the answer must echo the question.
fn ask(upstream: SocketAddr, query: &Query, timeout: Duration) -> std::io::Result<Vec<u8>> {
    let socket = UdpSocket::bind(if upstream.is_ipv4() { "0.0.0.0:0" } else { "[::]:0" })?;
    socket.connect(upstream)?;
    let id: [u8; 2] = crypto::random();
    socket.send(&[&id, &query.raw[2..]].concat())?;
    let deadline = Instant::now() + timeout;
    let mut buffer = vec![0u8; 65535];
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(std::io::ErrorKind::TimedOut.into());
        }
        socket.set_read_timeout(Some(left))?;
        let size = socket.recv(&mut buffer)?;
        let reply = &buffer[..size];
        let question = reply.get(12..12 + query.question.len());
        if size >= 12 && reply[..2] == id && reply[2] & 0x80 != 0 && question.is_some_and(|q| q.eq_ignore_ascii_case(query.question)) {
            return Ok([&query.raw[..2], &reply[2..]].concat());
        }
    }
}

/// The listeners and workers of a resolver; dropping it stops them.
pub struct Service {
    pub resolver: Arc<Resolver>,
    stopped: Arc<AtomicBool>,
}

impl Service {
    /// The sockets keep the network namespace of the calling thread.
    pub fn bind(addresses: &[IpAddr]) -> std::io::Result<Vec<UdpSocket>> {
        addresses.iter().map(|ip| UdpSocket::bind((*ip, 53))).collect()
    }

    /// Answers on `sockets`. Upstream servers are asked from the network of the calling thread.
    pub fn start(resolver: Arc<Resolver>, sockets: Vec<UdpSocket>) -> std::io::Result<Service> {
        let service = Service { resolver, stopped: Arc::default() };
        let (jobs, queue) = sync_channel::<Job>(256);
        let queue = Arc::new(Mutex::new(queue));
        for _ in 0..8 {
            let (queue, resolver) = (queue.clone(), service.resolver.clone());
            thread::Builder::new().name("dns-worker".into()).spawn(move || work(&queue, &resolver))?;
        }
        for socket in sockets.into_iter().map(Arc::new) {
            socket.set_read_timeout(Some(Duration::from_secs(1)))?;
            let (jobs, stopped) = (jobs.clone(), service.stopped.clone());
            thread::Builder::new().name("dns-listener".into()).spawn(move || {
                let mut buffer = [0u8; 4096];
                while !stopped.load(Ordering::Relaxed) {
                    let Ok((size, from)) = socket.recv_from(&mut buffer) else { continue };
                    // A full queue drops the query: the client retries.
                    if let Err(TrySendError::Disconnected(_)) = jobs.try_send((socket.clone(), buffer[..size].to_vec(), from)) {
                        return;
                    }
                }
            })?;
        }
        Ok(service)
    }
}

/// Where to answer, a query, and who asked.
type Job = (Arc<UdpSocket>, Vec<u8>, SocketAddr);

fn work(queue: &Mutex<Receiver<Job>>, resolver: &Resolver) {
    loop {
        let job = queue.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).recv();
        let Ok((socket, query, from)) = job else { return };
        if let Some(reply) = resolver.handle(&query, from.ip()) {
            let _ = socket.send_to(&reply, from);
        }
    }
}

impl Drop for Service {
    fn drop(&mut self) {
        self.stopped.store(true, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn question(name: &str, kind: u16, id: u16) -> Vec<u8> {
        [&id.to_be_bytes()[..], &[1, 0, 0, 1, 0, 0, 0, 0, 0, 0], &encode_name(name), &kind.to_be_bytes(), &[0, 1]].concat()
    }

    /// Loopback resolver answering every query with one record, or staying silent.
    struct Upstream {
        address: SocketAddr,
        seen: Arc<AtomicI64>,
    }

    fn upstream(answer: Option<(u16, u32, Vec<u8>)>) -> Upstream {
        let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        let (address, seen) = (socket.local_addr().unwrap(), Arc::new(AtomicI64::new(0)));
        let count = seen.clone();
        thread::spawn(move || {
            let mut buffer = [0u8; 4096];
            while let Ok((size, from)) = socket.recv_from(&mut buffer) {
                count.fetch_add(1, Ordering::SeqCst);
                let Some((kind, ttl, data)) = &answer else { continue };
                let query = parse_query(&buffer[..size]).unwrap();
                let record = Record { name: String::new(), kind: *kind, ttl: *ttl, data: data.clone(), priority: 0 };
                socket.send_to(&respond(&query, NOERROR, &[record], false), from).unwrap();
            }
        });
        Upstream { address, seen }
    }

    fn address(ip: [u8; 4]) -> Upstream {
        upstream(Some((1, 120, ip.to_vec())))
    }

    fn resolver(document: &str, devices: &[(&str, &[&str])]) -> Resolver {
        let resolver = Resolver::new(Zone::compile(&Json::parse(document).unwrap()).unwrap());
        let device = |(name, ips): &(&str, &[&str])| Device { name: name.to_string(), addresses: ips.iter().map(|ip| ip.parse().unwrap()).collect() };
        resolver.set_devices(devices.iter().map(device).collect());
        resolver
    }

    fn ask_as(resolver: &Resolver, client: &str, name: &str, kind: u16) -> Vec<u8> {
        resolver.handle(&question(name, kind, 7), client.parse().unwrap()).unwrap()
    }

    fn counter(resolver: &Resolver, name: &str) -> i64 {
        int(&resolver.status(), name, -1)
    }

    /// Kinds and data of the answers of a reply.
    fn answers(reply: &[u8]) -> Vec<(u16, Vec<u8>)> {
        let count = u16_at(reply, 6).unwrap();
        let (_, mut at) = read_name(reply, 12).unwrap();
        at += 4;
        let mut out = vec![];
        for _ in 0..count {
            let (_, after) = read_name(reply, at).unwrap();
            let kind = u16_at(reply, after).unwrap();
            let size = usize::from(u16_at(reply, after + 8).unwrap());
            out.push((kind, reply[after + 10..after + 10 + size].to_vec()));
            at = after + 10 + size;
        }
        out
    }

    #[test]
    fn the_panel_and_the_catalog_are_answered_by_the_server() {
        let silent = upstream(None);
        let document = format!(r#"{{"upstreams": ["{}"], "timeout": 0.2, "catalog": true}}"#, silent.address);
        let zone = Zone::compile(&Json::parse(&document).unwrap()).unwrap().with_server(&["10.77.0.1".parse().unwrap()], false);
        let dns = Resolver::new(zone);
        dns.set_devices(vec![Device { name: "panel".into(), addresses: vec!["10.77.0.9".parse().unwrap()] }]);
        let panel = answers(&ask_as(&dns, "10.77.0.2", "vpn.internal", 1));
        assert_eq!(panel, [(1, vec![10, 77, 0, 1])]);
        let https = answers(&ask_as(&dns, "10.77.0.2", "Vpn.Internal", HTTPS));
        assert_eq!(https[0].1, *b"\0\x01\0\0\x01\0\x03\x02h3\0\x02\0\0\0\x03\0\x02\x01\xbb", "only HTTP/3 is announced");
        let ipv6 = ask_as(&dns, "10.77.0.2", "vpn.internal", 28);
        assert_eq!((ipv6[3] & 0xf, answers(&ipv6).len()), (NOERROR, 0), "the name exists, without IPv6");
        assert_eq!(ask_as(&dns, "10.77.0.2", "other.vpn.internal", 1)[3] & 0xf, NXDOMAIN);
        let unknown = ask_as(&dns, "10.77.0.2", "nothing.home.arpa", 1);
        assert_eq!((unknown[3] & 0xf, silent.seen.load(Ordering::SeqCst)), (NXDOMAIN, 0), "home.arpa never leaves the server");

        let printer = Advertised {
            instance: "Office Printer".into(), kind: "_ipp._tcp".into(), host: "HP-Office.local.".into(), port: 631,
            addresses: vec!["192.168.1.40".parse().unwrap()], txt: vec![b"rp=ipp/print".to_vec()],
        };
        let impostor = Advertised {
            instance: "Panel".into(), kind: "_http._tcp".into(), host: "panel.local.".into(), port: 443,
            addresses: vec!["192.168.1.66".parse().unwrap(), "fd00::66".parse().unwrap()], txt: vec![],
        };
        dns.set_catalog(vec![printer, impostor]);
        let panel = (answers(&ask_as(&dns, "10.77.0.2", "vpn.internal", 1)), answers(&ask_as(&dns, "10.77.0.2", "vpn.internal", 28)));
        assert_eq!(panel, (vec![(1, vec![10, 77, 0, 1])], vec![]), "the network cannot take the name of the panel");
        let types = answers(&ask_as(&dns, "10.77.0.2", "_services._dns-sd._udp.home.arpa", 12));
        assert_eq!(read_name(&types[0].1, 0).unwrap().0, "_ipp._tcp.home.arpa");
        let instances = answers(&ask_as(&dns, "10.77.0.2", "_ipp._tcp.home.arpa", 12));
        assert_eq!(read_name(&instances[0].1, 0).unwrap().0, "office printer._ipp._tcp.home.arpa");
        let srv = answers(&ask_as(&dns, "10.77.0.2", "Office Printer._ipp._tcp.home.arpa", 33));
        assert_eq!((u16_at(&srv[0].1, 4), read_name(&srv[0].1, 6).unwrap().0), (Some(631), "hp-office.home.arpa".to_string()));
        assert_eq!(answers(&ask_as(&dns, "10.77.0.2", "hp-office.home.arpa", 1)), [(1, vec![192, 168, 1, 40])]);
        assert_eq!(items(&dns.status().get("catalog").unwrap().clone(), "services").len(), 2);

        let off = Zone::compile(&Json::parse(r#"{"panel": "", "catalog": false}"#).unwrap()).unwrap().with_server(&["10.77.0.1".parse().unwrap()], false);
        assert!(off.records.is_empty() && off.catalog_domain().is_none());
        for bad in [r#"{"panel": 5}"#, r#"{"zones": "home.arpa"}"#, r#"{"catalog": "yes"}"#] {
            assert!(Zone::compile(&Json::parse(bad).unwrap()).is_err(), "{bad}");
        }
    }

    #[test]
    fn the_private_zone_is_answered_here_and_never_leaks() {
        let public = address([93, 184, 216, 34]);
        let document = format!(r#"{{"upstreams": ["{}"], "records": [{{"name": "nas.vpn4hound.internal", "value": "10.77.0.50"}}]}}"#, public.address);
        let dns = resolver(&document, &[("Phone", &["10.77.0.2", "fd00:77::2"])]);
        let reply = ask_as(&dns, "10.77.0.3", "phone.vpn4hound.internal", 28);
        assert!(reply[3] & 0xf == 0 && reply[2] & 4 != 0);
        assert_eq!(read_answer(&reply).unwrap().addresses, ["fd00:77::2".parse::<IpAddr>().unwrap()]);
        assert_eq!(read_answer(&ask_as(&dns, "10.77.0.2", "NAS.vpn4hound.internal", 1)).unwrap().addresses[0].to_string(), "10.77.0.50");
        assert_eq!(ask_as(&dns, "10.77.0.2", "ghost.vpn4hound.internal", 1)[3] & 0xf, NXDOMAIN);
        dns.set_devices(vec![]);
        assert_eq!(ask_as(&dns, "10.77.0.2", "phone.vpn4hound.internal", 28)[3] & 0xf, NXDOMAIN);
        assert_eq!(public.seen.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn upstreams_fail_over_and_answers_are_cached() {
        let (dead, alive) = (upstream(None), upstream(Some((1, 1, vec![93, 184, 216, 34]))));
        let dns = resolver(&format!(r#"{{"upstreams": ["{}", "{}"], "timeout": 0.3}}"#, dead.address, alive.address), &[]);
        let reply = ask_as(&dns, "10.77.0.2", "example.com", 1);
        assert_eq!((&reply[..2], reply[3] & 0xf), (&[0, 7][..], 0));
        assert_eq!((counter(&dns, "failovers"), counter(&dns, "timeouts")), (1, 1));
        let again = dns.handle(&question("example.com", 1, 8), "10.77.0.2".parse().unwrap()).unwrap();
        assert_eq!((&again[..2], counter(&dns, "cacheHits"), alive.seen.load(Ordering::SeqCst)), (&[0, 8][..], 1, 1));
        thread::sleep(Duration::from_millis(1100)); // the TTL is one second
        ask_as(&dns, "10.77.0.2", "example.com", 1);
        assert_eq!(alive.seen.load(Ordering::SeqCst), 2);
        let down = resolver(&format!(r#"{{"upstreams": ["{}"], "timeout": 0.2}}"#, dead.address), &[]);
        assert_eq!(ask_as(&down, "10.77.0.2", "example.com", 1)[3] & 0xf, SERVFAIL);
    }

    #[test]
    fn rules_split_deny_and_block_rebinding() {
        let (corp, public, rebind) = (address([93, 184, 216, 77]), address([93, 184, 216, 34]), address([192, 168, 1, 1]));
        let dns = resolver(
            &format!(
                r#"{{"upstreams": ["{}"], "rules": [
                    {{"suffix": "corp.example", "action": "upstream", "upstream": "{}", "priority": 50}},
                    {{"suffix": "ads.example", "action": "deny", "device": "phone"}},
                    {{"suffix": "evil.example", "action": "upstream", "upstream": "{}"}}]}}"#,
                public.address, corp.address, rebind.address
            ),
            &[("phone", &["10.77.0.2"]), ("laptop", &["10.77.0.3"])],
        );
        assert_eq!(read_answer(&ask_as(&dns, "10.77.0.3", "git.corp.example", 1)).unwrap().addresses[0].to_string(), "93.184.216.77");
        assert_eq!(public.seen.load(Ordering::SeqCst), 0);
        assert_eq!(ask_as(&dns, "10.77.0.2", "x.ads.example", 1)[3] & 0xf, NXDOMAIN);
        assert_eq!(ask_as(&dns, "10.77.0.3", "x.ads.example", 1)[3] & 0xf, NOERROR); // only for phone
        assert_eq!(ask_as(&dns, "10.77.0.2", "notads.example", 1)[3] & 0xf, NOERROR);
        assert_eq!(ask_as(&dns, "10.77.0.2", "a.evil.example", 1)[3] & 0xf, REFUSED);
        let lure = upstream(Some((5, 60, encode_name("phone.vpn4hound.internal"))));
        let dns = resolver(&format!(r#"{{"upstreams": ["{}"]}}"#, lure.address), &[]);
        assert_eq!(ask_as(&dns, "10.77.0.2", "lure.example", 1)[3] & 0xf, REFUSED);
        assert!(is_private("::ffff:10.0.0.1".parse().unwrap()) && !is_private("1.1.1.1".parse().unwrap()));
    }

    #[test]
    fn block_lists_answer_nxdomain_with_exceptions_and_the_cache_can_be_flushed() {
        let sandbox = crate::testkit::Sandbox::new();
        let file = sandbox.root.join("malware.txt");
        std::fs::write(&file, "0.0.0.0 evil.example\n").unwrap();
        let kids = sandbox.root.join("kids.txt");
        std::fs::write(&kids, "games.example\n").unwrap();
        let public = address([93, 184, 216, 34]);
        let document = format!(
            r#"{{"upstreams": ["{}"], "rules": [{{"suffix": "good.evil.example", "action": "allow"}}], "cache": {{"size": 10, "max_ttl": 60}},
                "blocklists": [{{"id": "malware", "file": "{}", "category": "malware"}}, {{"id": "kids", "file": "{}", "devices": ["phone"]}}]}}"#,
            public.address,
            file.display(),
            kids.display()
        );
        let zone = Zone::compile(&Json::parse(&document).unwrap()).unwrap();
        assert_eq!((zone.cache.size, zone.cache.max_ttl, zone.enforce), (10, 60, false));
        let sources = zone.blocklists.clone();
        let dns = Arc::new(Resolver::new(zone));
        let device = |name: &str, ip: &str| Device { name: name.into(), addresses: vec![ip.parse().unwrap()] };
        dns.set_devices(vec![device("phone", "10.77.0.2"), device("tablet", "10.77.0.3")]);
        dns.load_lists(sources);
        let count = |id: &str| dns.status().get("blocklists").and_then(|lists| lists.get("domains")).map_or(0, |domains| int(domains, id, 0));
        let loaded = || count("malware").min(count("kids"));
        let end = Instant::now() + Duration::from_secs(5);
        while loaded() == 0 && Instant::now() < end {
            thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(ask_as(&dns, "10.77.0.2", "c2.evil.example", 1)[3] & 0xf, NXDOMAIN);
        assert_eq!(ask_as(&dns, "10.77.0.2", "good.evil.example", 1)[3] & 0xf, NOERROR, "an allow rule is an exception");
        let hits = dns.take_hits();
        assert_eq!((hits.len(), hits[0].list.as_str(), hits[0].name.as_str(), hits[0].alert), (1, "malware", "c2.evil.example", Some(Severity::High)));
        assert!(dns.take_hits().is_empty() && counter(&dns, "blocklisted") == 1);
        ask_as(&dns, "10.77.0.2", "good.evil.example", 1);
        assert_eq!((counter(&dns, "cacheHits"), public.seen.load(Ordering::SeqCst)), (1, 1));
        let shown = dns.cached(10);
        let entry = &items(&shown, "entries")[0];
        assert_eq!((text(entry, "name"), text(entry, "type"), int(entry, "hits", 0), int(&shown, "total", 0)), ("good.evil.example", "A", 1, 1));
        assert!(entry.get("answers").unwrap().dump().contains("93.184.216.") && (1..=3600).contains(&int(entry, "ttl", 0)), "{entry:?}");
        assert!(!dns.status().dump().contains("good.evil.example"), "the status never has names");
        assert!(dns.forget("bad name").is_err() && dns.forget("other.example") == Ok(0) && dns.forget("evil.example") == Ok(1));
        ask_as(&dns, "10.77.0.2", "good.evil.example", 1);
        assert_eq!(public.seen.load(Ordering::SeqCst), 2);
        assert_eq!(dns.flush(), 1);
        ask_as(&dns, "10.77.0.2", "good.evil.example", 1);
        assert_eq!(public.seen.load(Ordering::SeqCst), 3);
        assert_eq!(ask_as(&dns, "10.77.0.2", "games.example", 1)[3] & 0xf, NXDOMAIN, "a list of one device blocks it");
        assert_eq!(ask_as(&dns, "10.77.0.3", "games.example", 1)[3] & 0xf, NOERROR, "and no other");
        for bad in [r#"{"enforce": "yes"}"#, r#"{"cache": {"min_ttl": 100, "max_ttl": 50}}"#, r#"{"cache": {"size": -1}}"#, r#"{"cache": {"other": 1}}"#] {
            assert!(Zone::compile(&Json::parse(bad).unwrap()).is_err(), "{bad}");
        }
    }

    #[test]
    fn malformed_queries_are_answered_or_ignored() {
        let dns = resolver("{}", &[]);
        let client = "10.77.0.2".parse().unwrap();
        assert!(dns.handle(b"\0", client).is_none());
        assert_eq!(dns.handle(&[0, 1, 0x81, 0x80, 0, 0, 0, 0, 0, 0, 0, 0], client).unwrap()[3], FORMERR);
        let looped = [&[0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0][..], &[0xc0, 0x0c, 0, 1, 0, 1]].concat();
        assert_eq!(dns.handle(&looped, client).unwrap()[3], FORMERR);
        let mut status = question("example.com", 1, 1);
        status[2] = 0x10;
        assert_eq!(dns.handle(&status, client).unwrap()[3] & 0xf, NOTIMP);
    }

    #[test]
    fn invalid_documents_are_rejected() {
        for bad in [
            r#"{"upstreams": ["not-an-ip"]}"#, r#"{"timeout": 9}"#, r#"{"records": [{"name": "m.x", "type": "MX", "value": "mail"}]}"#,
            r#"{"rules": [{"suffix": "x", "action": "explode"}]}"#, r#"{"surprise": 1}"#, r#"{"records": [{"name": "a", "value": "fd00::1"}]}"#,
            r#"{"records": [{"name": "a", "value": "1.1.1.1", "ttl": 0}]}"#, r#"{"suffix": ""}"#, r#"{"rules": 5}"#,
        ] {
            assert!(Zone::compile(&Json::parse(bad).unwrap()).is_err(), "{bad}");
        }
        assert_eq!(encode_value("SRV", "1 2 443 web.example").unwrap()[..7], [0, 1, 0, 2, 1, 187, 3]);
        assert_eq!(parse_upstream("[2606:4700::1111]:5353").unwrap().port(), 5353);
    }
}

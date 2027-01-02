//! Access rules of each device, evaluated in the data path.
//!
//! `policy.json`:
//! ```json
//! {"default": "allow", "default_in": "allow", "strict": false, "groups": {"kids": ["phone"]},
//!  "rules": [{"id": "no-smb", "priority": 100, "action": "drop", "peers": ["@kids", "laptop"],
//!             "dst": ["10.0.0.0/8"], "proto": ["tcp", "udp", "icmp"], "ports": [[445, 445]],
//!             "state": "active", "terminate": false, "reason": "...", "author": "..."},
//!            {"id": "bedtime", "action": "reject", "peers": ["@kids"], "domain_regex": "(^|\\.)(video|play)[0-9]*\\.example$",
//!             "schedule": {"days": ["mon", "tue"], "from": "21:00", "to": "07:00"}, "alert": "low"},
//!            {"id": "slow", "action": "limit", "domains": ["cdn.example"], "limit": {"download_bytes_per_second": 500000}}]}
//! ```
//! The highest priority wins; ties go by rule id. `drop` discards, `reject` also tells the program of the device, and
//! `limit` and `watch` (an alert) do not decide: the rules after them still count. `dst` and `ports` are those of the far
//! side, or the ports of the device itself when `direction` is `in` (connections that others open to it).
//!
//! `domains`, `domain_regex`, `url_regex` and `methods` are read from the start of the connection (`names.rs`). While
//! that is not complete, its packets pass: the one that completes a refused name never does. The address of an HTTPS
//! page is only known to the inspection, which applies the same rules. A field the packet does not provide (the port of a
//! fragment) matches rules that block and never those that allow, so malformed packets cannot slip past a block. New
//! rules apply to new flows; flows already allowed go on unless the rule sets `terminate` or has a schedule. Deleted
//! rules stay as tombstones so their history can still be explained.

pub mod edit;
mod flows;
pub mod judge;
pub mod names;
mod replies;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::net::IpAddr;
use std::sync::Arc;

use vpn4hound_common::net::{is_internet, Cidr};
use wsbuilder::crypto::{hex, sha256};
use wsbuilder::regex::Regex;
use wsbuilder::{obj, Json};

use self::names::{Kind, Seen};
use crate::files::{int, items, only_fields, text, unix_now};
use crate::packet::{ICMP, ICMP6, TCP, UDP};
use crate::security::Severity;
use crate::Res;

pub use flows::{Enforcer, Found, Verdict};

const MAX_RULES: usize = 1000;
const MAX_PATTERNS: usize = 200;

fn protocol(name: &str) -> Option<u8> {
    Some(match name {
        "tcp" => TCP,
        "udp" => UDP,
        "icmp" => ICMP,
        "icmpv6" => ICMP6,
        _ => return None,
    })
}

/// Characters of a pattern, and steps per character of the text that it may cost.
const MAX_PATTERN: usize = 512;
const MAX_COST: usize = 600;
/// Bytes of the start of a connection that `payload_regex` sees.
const MAX_PAYLOAD: usize = 2048;
const DAYS: [&str; 7] = ["sun", "mon", "tue", "wed", "thu", "fri", "sat"];
/// Services that hide the names of the others, for `strict`: DNS over HTTPS, relays, and the outer name of encrypted hellos.
const HIDERS: [&str; 30] = [
    "dns.google", "dns.google.com", "dns64.dns.google", "cloudflare-dns.com", "one.one.one.one", "dns.cloudflare.com", "cloudflare-gateway.com", "dns.quad9.net",
    "dns9.quad9.net", "dns10.quad9.net", "dns11.quad9.net", "doh.opendns.com", "doh.umbrella.com", "doh.familyshield.opendns.com", "dns.nextdns.io",
    "doh.cleanbrowsing.org", "dns.adguard-dns.com", "dns.adguard.com", "unfiltered.adguard-dns.com", "doh.mullvad.net", "dns.mullvad.net", "dns.controld.com",
    "freedns.controld.com", "doh.dns.sb", "dns.alidns.com", "doh.pub", "cloudflare-ech.com", "use-application-dns.net", "mask.icloud.com", "mask-h2.icloud.com",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Allow,
    Drop,
    Reject,
    Limit,
    Watch,
}

impl Action {
    const ALL: [(&str, Action); 5] =
        [("allow", Action::Allow), ("drop", Action::Drop), ("reject", Action::Reject), ("limit", Action::Limit), ("watch", Action::Watch)];

    pub fn name(self) -> &'static str {
        Action::ALL[self as usize].0
    }

    fn blocks(self) -> bool {
        matches!(self, Action::Drop | Action::Reject)
    }
}

/// The hours of some days, in the time of the server. Hours that end before they start cross midnight.
struct Schedule {
    days: [bool; 7],
    from: u16,
    to: u16,
}

impl Schedule {
    fn holds(&self, day: usize, minute: u16) -> bool {
        if self.from < self.to {
            return self.days[day] && (self.from..self.to).contains(&minute);
        }
        self.days[day] && minute >= self.from || self.days[(day + 6) % 7] && minute < self.to
    }
}

/// Rates of a rule; 0 is no limit.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Limit {
    packets: f64,
    upload: f64,
    download: f64,
    flows: f64,
    burst: f64,
    /// One allowance for all the devices of the rule.
    shared: bool,
}

/// Whether a rule applies to what is known so far.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Match {
    No,
    Unknown,
    Yes,
}

struct Rule {
    id: Arc<str>,
    priority: i64,
    action: Action,
    inbound: bool,
    peers: Option<HashSet<String>>,
    dst: Option<Vec<Cidr>>,
    proto: Option<Vec<u8>>,
    ports: Option<Vec<(u16, u16)>>,
    domains: Vec<String>,
    domain: Option<Regex>,
    url: Option<Regex>,
    methods: Vec<String>,
    payload: Option<Regex>,
    schedule: Option<Schedule>,
    until: Option<f64>,
    limit: Limit,
    alert: Option<Severity>,
    terminate: bool,
    /// Whether its schedule and its end hold now.
    holds: bool,
}

/// What is known of a connection. `port` is that of the far side, or of the device when others open it.
#[derive(Clone, Copy)]
pub struct Facts<'a> {
    pub peer: &'a str,
    pub inbound: bool,
    pub proto: u8,
    pub ip: Option<IpAddr>,
    pub port: Option<u16>,
    /// `None` while its start is not complete.
    pub seen: Option<&'a Seen>,
    pub payload: &'a str,
    /// No more of `payload` will come.
    pub is_over: bool,
}

pub fn in_domain(name: &str, domain: &str) -> bool {
    name.strip_suffix(domain).is_some_and(|rest| rest.is_empty() || rest.ends_with('.'))
}

impl Rule {
    fn has_names(&self) -> bool {
        !self.domains.is_empty() || self.domain.is_some()
    }

    fn is_time(&self, now: f64, day: usize, minute: u16) -> bool {
        self.until.is_none_or(|until| now < until) && self.schedule.as_ref().is_none_or(|schedule| schedule.holds(day, minute))
    }

    fn has_requests(&self) -> bool {
        self.url.is_some() || !self.methods.is_empty()
    }

    fn matches(&self, facts: &Facts) -> Match {
        let fits = self.holds
            && self.inbound == facts.inbound
            && self.peers.as_ref().is_none_or(|peers| peers.contains(facts.peer))
            && self.proto.as_ref().is_none_or(|protocols| protocols.contains(&facts.proto))
            && self.dst.as_ref().is_none_or(|networks| facts.ip.is_some_and(|ip| networks.iter().any(|net| net.contains(ip))))
            && self.ports.as_ref().is_none_or(|ranges| match facts.port {
                None => self.action.blocks(), // unknown: fail closed
                Some(port) => ranges.iter().any(|(low, high)| (*low..=*high).contains(&port)),
            });
        if !fits {
            return Match::No;
        }
        if matches!(facts.proto, TCP | UDP) && facts.port.is_none() && (self.has_names() || self.has_requests() || self.payload.is_some()) {
            return if self.action.blocks() { Match::Yes } else { Match::No }; // a fragment could hide its name
        }
        let mut result = Match::Yes;
        if self.has_names() || self.has_requests() {
            result = match facts.seen {
                None => Match::Unknown,
                Some(seen) => {
                    let named = |name: &String| self.domains.iter().any(|domain| in_domain(name, domain)) || self.domain.as_ref().is_some_and(|regex| regex.is_match(name));
                    let is_http = seen.kind == Kind::Http;
                    let fits = (!self.has_names() || seen.name.as_ref().is_some_and(named))
                        && self.url.as_ref().is_none_or(|regex| is_http && regex.is_match(clip(&seen.url, MAX_PAYLOAD)))
                        && (self.methods.is_empty() || is_http && self.methods.contains(&seen.method));
                    // What is not clear never opens a way.
                    if fits && !(seen.unreadable && self.action == Action::Allow) { Match::Yes } else { Match::No }
                }
            };
        }
        match &self.payload {
            Some(regex) if result != Match::No && !regex.is_match(facts.payload) => if facts.is_over { Match::No } else { Match::Unknown },
            _ => result,
        }
    }
}

fn clip(text: &str, most: usize) -> &str {
    let mut end = text.len().min(most);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

/// Steps that a pattern may take for each character of the text: its length with the repetitions written out.
fn cost(pattern: &str) -> usize {
    let bytes = pattern.as_bytes();
    let (mut groups, mut last, mut at) = (vec![0usize], 0usize, 0);
    while at < bytes.len() {
        let mut size = 1;
        match bytes[at] {
            b'(' => {
                groups.push(0);
                at += 1;
                continue;
            }
            b')' if groups.len() > 1 => last = groups.pop().unwrap_or(0).max(1),
            b'\\' => (last, size) = (1, 2),
            b'[' => {
                // A `]` right after the start is part of the class.
                let mut end = at + 1 + usize::from(bytes.get(at + 1) == Some(&b'^'));
                end += usize::from(bytes.get(end) == Some(&b']'));
                while bytes.get(end).is_some_and(|byte| *byte != b']') {
                    end += 1 + usize::from(bytes[end] == b'\\');
                }
                (last, size) = (1, end + 1 - at);
            }
            b'{' => {
                let end = pattern[at..].find('}').map_or(bytes.len(), |end| at + end);
                let most = pattern.get(at + 1..end).unwrap_or("").split(',').filter_map(|number| number.trim().parse::<usize>().ok()).max().unwrap_or(1);
                // The atom was counted once already.
                let more = last.saturating_mul(most.saturating_sub(1));
                let group = groups.last_mut().expect("never empty");
                *group = group.saturating_add(more);
                (last, at) = (0, end + 1);
                continue;
            }
            b'*' | b'+' | b'?' | b'|' => last = 1,
            _ => last = 1,
        }
        let group = groups.last_mut().expect("never empty");
        *group = group.saturating_add(last);
        at += size;
    }
    groups.into_iter().fold(0, usize::saturating_add)
}

/// A regular expression without case. They run in linear time; the limits keep each one far from a slow packet.
pub fn regex(pattern: &str) -> Res<Regex> {
    if pattern.is_empty() || pattern.chars().count() > MAX_PATTERN {
        return Err(format!("a regular expression has 1-{MAX_PATTERN} characters"));
    }
    let compiled = Regex::case_insensitive(pattern).map_err(|error| format!("invalid regular expression: {error}"))?;
    if cost(pattern) > MAX_COST {
        return Err("the regular expression repeats too much: use smaller {n,m}".into());
    }
    Ok(compiled)
}

fn is_id(text: &str) -> bool {
    (1..=64).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-'))
}

/// A constrained field: `None` when absent, otherwise a non-empty list.
fn list<'a>(raw: &'a Json, key: &str) -> Res<Option<&'a [Json]>> {
    match raw.get(key) {
        None | Some(Json::Null) => Ok(None),
        Some(Json::Array(values)) if (1..=256).contains(&values.len()) => Ok(Some(values)),
        Some(_) => Err(format!("{key} must be a non-empty list (max 256)")),
    }
}

/// Every element converted, or the error.
fn each<T>(values: Option<&[Json]>, error: &str, convert: impl Fn(&Json) -> Option<T>) -> Res<Option<Vec<T>>> {
    values.map(|values| values.iter().map(convert).collect::<Option<Vec<T>>>().ok_or_else(|| error.to_string())).transpose()
}

fn clock(text: &str) -> Option<u16> {
    let (hour, minute) = text.split_once(':')?;
    let number = |text: &str, most: u16| (text.len() == 2).then(|| text.parse::<u16>().ok())?.filter(|value| *value <= most);
    let value = number(hour, 24)? * 60 + number(minute, 59)?;
    (value <= 24 * 60).then_some(value)
}

fn schedule(raw: &Json) -> Res<Schedule> {
    const ERROR: &str = "schedule is {\"days\": [\"mon\", ...], \"from\": \"21:00\", \"to\": \"07:00\"}";
    if !matches!(raw, Json::Object(_)) || !only_fields(raw, &["days", "from", "to"]) {
        return Err(ERROR.into());
    }
    let time = |name: &str, default: &str| clock(raw.get(name).map_or(Some(default), Json::as_str).unwrap_or("?")).ok_or(ERROR);
    let mut days = [raw.get("days").is_none(); 7];
    for name in list(raw, "days")?.unwrap_or(&[]) {
        days[DAYS.iter().position(|day| Some(*day) == name.as_str()).ok_or(ERROR)?] = true;
    }
    let (from, to) = (time("from", "00:00")?, time("to", "24:00")?);
    if from == to { Err("the schedule starts and ends at the same time".into()) } else { Ok(Schedule { days, from, to }) }
}

fn limit(raw: &Json) -> Res<Limit> {
    const FIELDS: [&str; 6] = ["packets_per_second", "upload_bytes_per_second", "download_bytes_per_second", "new_flows_per_second", "burst", "shared"];
    if !matches!(raw, Json::Object(_)) || !only_fields(raw, &FIELDS) {
        return Err(format!("limit accepts {}", FIELDS.join(", ")));
    }
    let number = |name: &str, default: f64, least: f64, most: f64| match raw.get(name) {
        None => Ok(default),
        Some(value) => value.as_f64().filter(|value| (least..=most).contains(value)).ok_or_else(|| format!("{name} must be a number between {least} and {most}")),
    };
    let rate = |name: &str| number(name, 0.0, 0.0, 1e12);
    let shared = raw.get("shared").map_or(Some(false), Json::as_bool).ok_or("shared must be true or false")?;
    let limit = Limit { packets: rate(FIELDS[0])?, upload: rate(FIELDS[1])?, download: rate(FIELDS[2])?, flows: rate(FIELDS[3])?, burst: number("burst", 2.0, 0.1, 60.0)?, shared };
    if [limit.packets, limit.upload, limit.download, limit.flows].iter().all(|rate| *rate == 0.0) {
        return Err("limit needs at least one rate above 0".into());
    }
    Ok(limit)
}

/// A domain that covers its subdomains. `*.example.com` and `example.com` are the same.
fn domain(value: &Json) -> Option<String> {
    let name = value.as_str()?.trim();
    let name = name.strip_prefix("*.").unwrap_or(name).trim_matches('.').to_ascii_lowercase();
    let label = |label: &str| (1..=63).contains(&label.len()) && label.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'));
    (name.len() <= 253 && name.split('.').all(label)).then_some(name)
}

fn compile_rule(raw: &Json, id: &str, groups: &BTreeMap<String, Vec<String>>) -> Res<Rule> {
    const FIELDS: [&str; 21] = [
        "id", "priority", "action", "direction", "peers", "dst", "proto", "ports", "domains", "domain_regex", "url_regex", "methods", "payload_regex",
        "schedule", "until", "limit", "alert", "state", "terminate", "reason", "author",
    ];
    if !only_fields(raw, &FIELDS) {
        return Err(format!("unknown field; it accepts {}", FIELDS.join(", ")));
    }
    let present = |name: &str| raw.get(name).filter(|value| !value.is_null());
    let priority = match raw.get("priority") {
        None => 0,
        Some(&Json::Int(value)) if value.abs() <= 1_000_000 => value,
        _ => return Err("priority must be an integer".into()),
    };
    let action = Action::ALL.iter().find(|(name, _)| *name == text(raw, "action")).ok_or("action must be allow, drop, reject, limit or watch")?.1;
    let inbound = match raw.get("direction").map_or(Some("out"), Json::as_str) {
        Some("out") => false,
        Some("in") => true,
        _ => return Err("direction must be out or in".into()),
    };
    let peers = match list(raw, "peers")? {
        None => None,
        Some(names) => {
            let mut expanded = HashSet::new();
            for name in names {
                let name = name.as_str().ok_or("peers are names or @group")?;
                match name.strip_prefix('@') {
                    Some(group) => expanded.extend(groups.get(group).ok_or_else(|| format!("unknown group {name}"))?.iter().cloned()),
                    None => _ = expanded.insert(name.to_string()),
                }
            }
            Some(expanded)
        }
    };
    let network = |value: &Json| Cidr::parse(value.as_str()?).filter(|net| net.network() == net.ip);
    let range = |value: &Json| {
        let port = |index| value.at(index).and_then(Json::as_i64).and_then(|port| u16::try_from(port).ok());
        let pair = (port(0)?, port(1)?);
        (value.as_array()?.len() == 2 && pair.0 <= pair.1).then_some(pair)
    };
    let pattern = |name: &str| present(name).map(|value| regex(value.as_str().unwrap_or("")).map_err(|error| format!("{name}: {error}"))).transpose();
    let rule = Rule {
        id: id.into(),
        priority,
        action,
        inbound,
        peers,
        dst: each(list(raw, "dst")?, "dst must be networks without host bits", network)?,
        proto: each(list(raw, "proto")?, "proto must be tcp, udp, icmp or icmpv6", |value| protocol(value.as_str()?))?,
        ports: each(list(raw, "ports")?, "ports are [low, high] pairs within 0-65535", range)?,
        domains: each(list(raw, "domains")?, "domains are names such as example.com", domain)?.unwrap_or_default(),
        domain: pattern("domain_regex")?,
        url: pattern("url_regex")?,
        methods: each(list(raw, "methods")?, "methods are HTTP methods such as POST", |value| {
            Some(value.as_str()?.to_ascii_uppercase()).filter(|name| crate::mitm::observe::METHODS.contains(&name.as_str()))
        })?
        .unwrap_or_default(),
        payload: pattern("payload_regex")?,
        schedule: present("schedule").map(schedule).transpose()?,
        until: present("until").map(|value| value.as_f64().filter(|time| *time > 0.0).ok_or("until is a time in seconds since 1970")).transpose()?,
        limit: present("limit").map(limit).transpose()?.unwrap_or_default(),
        alert: present("alert").map(|value| value.as_str().and_then(Severity::parse).ok_or("alert must be low, medium or high")).transpose()?,
        terminate: match raw.get("terminate") {
            None => present("schedule").is_some(), // the hour also counts for what was open
            Some(value) => value.as_bool().ok_or("terminate must be a boolean")?,
        },
        holds: true,
    };
    if (action == Action::Limit) != present("limit").is_some() {
        return Err("limit goes with the action limit".into());
    }
    if action == Action::Limit && rule.has_requests() {
        return Err("limits go by connection: url_regex and methods do not fit them".into());
    }
    if rule.payload.is_some() && action == Action::Allow {
        return Err("payload_regex cannot allow: the rest of the connection would pass before it is known".into());
    }
    if inbound && (rule.has_names() || rule.has_requests() || rule.payload.is_some()) {
        return Err("rules for incoming connections accept peers, dst, proto and ports, not names or contents".into());
    }
    Ok(rule)
}

pub struct Policy {
    pub version: String,
    allow_by_default: bool,
    allow_in_by_default: bool,
    /// Closes the ways around the rules by name.
    strict: bool,
    rules: Vec<Rule>,
    pub tombstones: Vec<String>,
    reads_names: bool,
    reads_payload: bool,
    guards_inbound: bool,
    has_limits: bool,
}

/// What the rules say of a connection.
#[derive(Clone, Debug, PartialEq)]
struct Outcome {
    allowed: bool,
    /// The rule that decided, or the default.
    rule: Option<usize>,
    /// Something could change when more of the connection is known.
    is_pending: bool,
    /// Rules that limit it and rules that only watch it.
    limits: Vec<usize>,
    watches: Vec<usize>,
}

impl Default for Policy {
    fn default() -> Self {
        Policy::compile(&Json::object()).map(|policy| Policy { version: "none".into(), ..policy }).expect("the defaults are valid")
    }
}

fn sorted(value: &Json) -> Json {
    match value {
        Json::Object(fields) => {
            let mut fields: Vec<_> = fields.iter().map(|(name, value)| (name.clone(), sorted(value))).collect();
            fields.sort_by(|a, b| a.0.cmp(&b.0));
            Json::Object(fields)
        }
        Json::Array(values) => Json::Array(values.iter().map(sorted).collect()),
        other => other.clone(),
    }
}

impl Policy {
    /// Full validation; the error names the offending rule.
    pub fn compile(document: &Json) -> Res<Policy> {
        if !only_fields(document, &["default", "default_in", "strict", "groups", "rules"]) {
            return Err("Policy accepts only default, default_in, strict, groups and rules.".into());
        }
        let default = |name: &str| match document.get(name).map(Json::as_str) {
            None | Some(Some("allow")) => Ok(true),
            Some(Some("drop")) => Ok(false),
            _ => Err(format!("{name} must be allow or drop.")),
        };
        let (allow_by_default, allow_in_by_default) = (default("default")?, default("default_in")?);
        let strict = document.get("strict").map_or(Some(false), Json::as_bool).ok_or("strict must be true or false.")?;
        let mut groups = BTreeMap::new();
        match document.get("groups") {
            None => {}
            Some(Json::Object(fields)) => {
                for (name, members) in fields {
                    let members: Option<Vec<String>> =
                        members.as_array().and_then(|list| list.iter().map(|m| m.as_str().map(String::from)).collect());
                    groups.insert(name.clone(), members.filter(|_| is_id(name)).ok_or("groups maps a name to a list of peer names.")?);
                }
            }
            Some(_) => return Err("groups maps a name to a list of peer names.".into()),
        }
        if document.get("rules").is_some_and(|rules| rules.as_array().is_none_or(|rules| rules.len() > MAX_RULES)) {
            return Err(format!("rules must be a list of at most {MAX_RULES}."));
        }
        let (mut seen, mut rules, mut tombstones) = (HashSet::new(), Vec::new(), Vec::new());
        for raw in items(document, "rules") {
            let id = text(raw, "id");
            let fail = |error: String| format!("Rule {id:?}: {error}");
            if !is_id(id) || !seen.insert(id.to_string()) {
                return Err(fail("id must be unique, 1-64 of [a-zA-Z0-9_.-]".into()));
            }
            match raw.get("state").map_or(Some("active"), Json::as_str) {
                Some("deleted") => tombstones.push(id.to_string()),
                Some("disabled") => drop(compile_rule(raw, id, &groups).map_err(fail)?),
                Some("active") => rules.push(compile_rule(raw, id, &groups).map_err(fail)?),
                _ => return Err(fail("state must be active, disabled or deleted".into())),
            }
        }
        rules.sort_by(|a, b| b.priority.cmp(&a.priority).then_with(|| a.id.cmp(&b.id)));
        if rules.iter().map(|rule| [&rule.domain, &rule.url, &rule.payload].into_iter().flatten().count()).sum::<usize>() > MAX_PATTERNS {
            return Err(format!("The active rules have more than {MAX_PATTERNS} regular expressions."));
        }
        let version = hex(&sha256(sorted(document).dump().as_bytes()))[..12].to_string();
        let mut policy = Policy {
            version,
            allow_by_default,
            allow_in_by_default,
            strict,
            reads_names: strict || rules.iter().any(|rule| rule.has_names() || rule.has_requests()),
            reads_payload: rules.iter().any(|rule| rule.payload.is_some()),
            guards_inbound: !allow_in_by_default || rules.iter().any(|rule| rule.inbound),
            has_limits: rules.iter().any(|rule| rule.action == Action::Limit),
            rules,
            tombstones,
        };
        policy.follow_clock(unix_now());
        Ok(policy)
    }

    /// Whether `follow_clock` would change something.
    fn changes_with_clock(&self, now: f64) -> bool {
        let (day, minute) = local_time(now);
        self.rules.iter().any(|rule| rule.holds != rule.is_time(now, day, minute))
    }

    /// Turns rules on and off by their schedule and their end; whether any changed.
    fn follow_clock(&mut self, now: f64) -> bool {
        let (day, minute) = local_time(now);
        let mut changed = false;
        for rule in &mut self.rules {
            let holds = rule.is_time(now, day, minute);
            changed |= std::mem::replace(&mut rule.holds, holds) != holds;
        }
        changed
    }

    fn evaluate(&self, facts: &Facts) -> Outcome {
        let allowed = if facts.inbound { self.allow_in_by_default } else { self.allow_by_default };
        let mut outcome = Outcome { allowed, rule: None, is_pending: false, limits: vec![], watches: vec![] };
        let mut may_allow = false;
        for (at, rule) in self.rules.iter().enumerate() {
            match (rule.matches(facts), rule.action) {
                (Match::No, _) => {}
                (Match::Unknown, action) => {
                    outcome.is_pending = true;
                    may_allow |= action == Action::Allow;
                }
                (Match::Yes, Action::Limit) => outcome.limits.push(at),
                (Match::Yes, Action::Watch) => outcome.watches.push(at),
                (Match::Yes, action) => {
                    (outcome.allowed, outcome.rule) = (action == Action::Allow, Some(at));
                    break;
                }
            }
        }
        // A rule above could still allow it. If those above only block, it is refused whatever its name is.
        if !outcome.allowed && outcome.is_pending {
            (outcome.allowed, outcome.is_pending) = (may_allow, may_allow);
        }
        outcome
    }

    /// Which way around the rules by name a connection is, in `strict`. `is_ours` is a server of the VPN.
    fn evasion(&self, facts: &Facts, rule: Option<usize>, is_ours: bool) -> Option<&'static str> {
        // A rule that allows this name, or this address, is an exception.
        let is_exception = rule.map(|at| &self.rules[at]).is_some_and(|rule| rule.has_names() || rule.dst.is_some());
        let is_question = facts.seen.is_some_and(|seen| seen.kind == Kind::Dns);
        if !self.strict || facts.inbound || is_ours && !is_question || is_exception {
            return None;
        }
        if facts.port == Some(853) && matches!(facts.proto, TCP | UDP) {
            return Some("strict:encrypted-dns");
        }
        let seen = facts.seen?;
        match &seen.name {
            Some(name) if HIDERS.iter().any(|hider| in_domain(name, hider)) => Some("strict:hides-names"),
            _ if seen.unreadable => Some("strict:unreadable"),
            None if matches!(seen.kind, Kind::Tls | Kind::Quic | Kind::Http) && facts.ip.is_some_and(is_internet) => Some("strict:no-name"),
            _ => None,
        }
    }

    /// The name of what decided, for people.
    fn reason(&self, rule: Option<usize>) -> Arc<str> {
        rule.map_or_else(|| "default".into(), |at| self.rules[at].id.clone())
    }

    /// What would happen to one connection, and why.
    pub fn explain(&self, facts: &Facts) -> Json {
        let outcome = self.evaluate(facts);
        let evasion = self.evasion(facts, outcome.rule, false).filter(|_| outcome.allowed);
        let ids = |rules: &[usize]| rules.iter().map(|at| Json::from(&*self.rules[*at].id)).collect::<Vec<_>>();
        obj! {
            "allowed" => outcome.allowed && evasion.is_none(), "rule" => evasion.map_or_else(|| self.reason(outcome.rule).to_string(), String::from),
            "action" => outcome.rule.map(|at| self.rules[at].action.name()), "limits" => ids(&outcome.limits), "watches" => ids(&outcome.watches),
        }
    }
}

/// The day of the week (0 is Sunday) and the minute of the day, in the time of this computer.
fn local_time(now: f64) -> (usize, u16) {
    let time = now as libc::time_t;
    // SAFETY: both pointers are valid for the call, and a zeroed `tm` is a valid one.
    let local = unsafe {
        let mut local: libc::tm = std::mem::zeroed();
        libc::localtime_r(&raw const time, &raw mut local);
        local
    };
    (local.tm_wday.clamp(0, 6) as usize, (local.tm_hour * 60 + local.tm_min).clamp(0, 1439) as u16)
}

/// Effect of a document on stored packets (`src_ip`, `dst_ip`, `dst_port`, `proto`), without applying it.
pub fn simulate(document: &Json, rows: &[Json], peer_by_ip: &HashMap<String, String>) -> Res<Json> {
    let policy = Policy::compile(document)?;
    let mut impact: BTreeMap<String, i64> = BTreeMap::new();
    for row in rows {
        let Some(peer) = peer_by_ip.get(text(row, "src_ip")) else { continue };
        let Some(proto) = protocol(&text(row, "proto").to_ascii_lowercase()) else { continue };
        let Ok(dst) = text(row, "dst_ip").parse() else { continue };
        let port = u16::try_from(int(row, "dst_port", -1)).ok().filter(|_| matches!(proto, TCP | UDP));
        // The capture keeps the name only in the packet that said it.
        let name = Some(text(row, "domain")).filter(|name| !name.is_empty()).map(str::to_ascii_lowercase);
        let (method, path) = (text(row, "http_method").to_string(), name.clone().unwrap_or_default());
        let seen = Seen { kind: if method.is_empty() { Kind::Tls } else { Kind::Http }, name, method, url: path, unreadable: false };
        let outcome = policy.evaluate(&Facts { peer, inbound: false, proto, ip: Some(dst), port, seen: Some(&seen), payload: "", is_over: true });
        *impact.entry(format!("{}:{}", if outcome.allowed { "allow" } else { "drop" }, policy.reason(outcome.rule))).or_default() += 1;
    }
    let evaluated: i64 = impact.values().sum();
    let impact = impact.into_iter().map(|(name, count)| (name, Json::Int(count))).collect();
    Ok(obj! { "version" => policy.version.as_str(), "impact" => Json::Object(impact), "evaluated" => evaluated })
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::flows::FLOW_TABLE;
    use super::names::tests::{hello, initial, record};
    use super::*;
    use crate::packet::tests::{build, build_udp};

    fn doc(text: &str) -> Json {
        Json::parse(text).unwrap()
    }

    const DOC: &str = r#"{"default": "allow", "groups": {"kids": ["phone"]}, "rules": [
        {"id": "no-smb", "priority": 100, "action": "drop", "peers": ["@kids"], "proto": ["tcp"], "ports": [[445, 445]]},
        {"id": "lan-ok", "priority": 100, "action": "allow", "peers": ["phone"], "dst": ["192.168.0.0/16"]},
        {"id": "old", "action": "drop", "state": "deleted"}]}"#;

    fn enforcer(text: &str) -> Enforcer {
        let mut enforcer = Enforcer::default();
        enforcer.swap(Policy::compile(&doc(text)).unwrap());
        enforcer
    }

    fn tcp(dst: &str, sport: u16, dport: u16) -> Vec<u8> {
        build("10.77.0.2", dst, TCP, sport, dport)
    }

    fn check(enforcer: &mut Enforcer, peer: &str, raw: &[u8], expected: (bool, &str)) {
        let (allowed, reason) = enforcer.decide(peer, raw);
        assert_eq!((allowed, reason.as_str()), expected);
    }

    #[test]
    fn invalid_documents_are_rejected() {
        for bad in [
            r#"{"rules": [{"id": "a", "action": "maybe"}]}"#,
            r#"{"rules": [{"id": "a", "action": "drop"}, {"id": "a", "action": "drop"}]}"#,
            r#"{"rules": [{"id": "a", "action": "drop", "dst": ["10.0.0.1/8"]}]}"#,
            r#"{"rules": [{"id": "a", "action": "drop", "peers": ["@nope"]}]}"#,
            r#"{"rules": [{"id": "a", "action": "drop", "ports": [[90, 80]]}]}"#,
            r#"{"rules": [{"id": "a", "action": "drop", "ports": []}]}"#,
            r#"{"rules": [{"id": "a", "action": "drop", "sql": "x"}]}"#,
            r#"{"rules": [{"id": "a", "action": "drop", "state": "gone"}]}"#,
            r#"{"default": "reject"}"#,
            r#"{"rules": {}}"#,
            r#"[]"#,
        ] {
            assert!(Policy::compile(&doc(bad)).is_err(), "{bad}");
        }
    }

    #[test]
    fn priority_ties_go_by_id_and_tombstones_are_kept() {
        let mut enforcer = enforcer(DOC);
        assert_eq!(enforcer.policy.tombstones, ["old"]);
        check(&mut enforcer, "phone", &tcp("192.168.1.5", 40000, 445), (true, "lan-ok"));
        check(&mut enforcer, "phone", &tcp("8.8.8.8", 40000, 445), (false, "no-smb"));
        check(&mut enforcer, "laptop", &tcp("8.8.8.8", 40000, 445), (true, "default"));
    }

    #[test]
    fn a_fragment_cannot_bypass_a_block() {
        let mut fragment = tcp("8.8.8.8", 40000, 445);
        fragment[7] = 100;
        check(&mut enforcer(DOC), "phone", &fragment, (false, "no-smb"));
        let mut only_web = enforcer(r#"{"default": "drop", "rules": [{"id": "web", "action": "allow", "ports": [[443, 443]]}]}"#);
        check(&mut only_web, "phone", &fragment, (false, "default"));
        check(&mut only_web, "phone", b"\x45junk", (false, "malformed"));
    }

    #[test]
    fn new_rules_spare_existing_flows_unless_they_terminate() {
        let mut enforcer = enforcer("{}");
        let flow = tcp("8.8.8.8", 40000, 22);
        check(&mut enforcer, "phone", &flow, (true, "default"));
        enforcer.swap(Policy::compile(&doc(r#"{"rules": [{"id": "no-ssh", "action": "drop", "ports": [[22, 22]]}]}"#)).unwrap());
        check(&mut enforcer, "phone", &flow, (true, "existing-flow"));
        check(&mut enforcer, "phone", &tcp("8.8.8.8", 40001, 22), (false, "no-ssh"));
        let terminate = r#"{"rules": [{"id": "no-ssh", "action": "drop", "ports": [[22, 22]], "terminate": true}]}"#;
        enforcer.swap(Policy::compile(&doc(terminate)).unwrap());
        check(&mut enforcer, "phone", &flow, (false, "no-ssh"));
    }

    #[test]
    fn the_flow_table_is_bounded_and_keeps_the_active_flows() {
        let mut enforcer = Enforcer::default();
        let active = tcp("8.8.8.8", 1, 443);
        for host in 0..3u8 {
            for port in 1000..41000 {
                enforcer.decide("phone", &tcp(&format!("8.8.4.{host}"), port, 443));
                if port % 1000 == 0 {
                    enforcer.decide("phone", &active);
                }
            }
        }
        assert_eq!(enforcer.sizes().0, FLOW_TABLE);
        assert!(enforcer.sizes().1 <= 4 * FLOW_TABLE);
        enforcer.swap(Policy::compile(&doc(r#"{"default": "drop"}"#)).unwrap());
        check(&mut enforcer, "phone", &active, (true, "existing-flow"));
    }

    #[test]
    fn simulation_previews_the_impact() {
        let rows: Vec<Json> = [("10.77.0.2", 445, "tcp"), ("10.77.0.2", 53, "UDP"), ("1.1.1.1", 445, "tcp")]
            .iter()
            .map(|(src, port, proto)| obj! { "src_ip" => *src, "dst_ip" => "8.8.8.8", "dst_port" => *port as i64, "proto" => *proto })
            .collect();
        let result = simulate(&doc(DOC), &rows, &HashMap::from([("10.77.0.2".into(), "phone".into())])).unwrap();
        assert_eq!(result.get("impact").unwrap().dump(), r#"{"allow:default":1,"drop:no-smb":1}"#);
        assert_eq!(int(&result, "evaluated", 0), 2);
    }

    const PHONE: &str = "10.77.0.2";

    /// A TCP segment of the device with flags, a sequence number and data.
    fn segment(dst: &str, sport: u16, dport: u16, flags: u8, sequence: u32, data: &[u8]) -> Vec<u8> {
        let mut raw = tcp(dst, sport, dport);
        raw.truncate(20);
        raw.extend([&sport.to_be_bytes()[..], &dport.to_be_bytes(), &sequence.to_be_bytes(), &7u32.to_be_bytes(), &[0x50, flags, 0, 0, 0, 0, 0, 0], data].concat());
        let size = (raw.len() as u16).to_be_bytes();
        raw[2..4].copy_from_slice(&size);
        raw
    }

    /// Opens a connection and says `data`; what happened to the packet that says it.
    fn say(enforcer: &mut Enforcer, dst: &str, sport: u16, dport: u16, data: &[u8]) -> (bool, String) {
        enforcer.decide("phone", &segment(dst, sport, dport, 2, 99, b""));
        enforcer.decide("phone", &segment(dst, sport, dport, 0x18, 100, data))
    }

    fn named(allowed: bool, reason: &str) -> (bool, String) {
        (allowed, reason.to_string())
    }

    fn ask(name: &str, kind: u8) -> Vec<u8> {
        let labels: Vec<u8> = name.split('.').flat_map(|label| [&[label.len() as u8][..], label.as_bytes()].concat()).collect();
        build_udp(PHONE, "9.9.9.9", 5000, 53, &[&b"\x12\x34\x01\0\0\x01\0\0\0\0\0\0"[..], &labels, &[0, 0, kind, 0, 1]].concat())
    }

    #[test]
    fn rules_by_name_see_every_protocol() {
        let mut enforcer = enforcer(r#"{"rules": [
            {"id": "video", "action": "reject", "domains": ["*.video.example"], "alert": "high"},
            {"id": "ads", "action": "drop", "domain_regex": "^(ads?|track)[0-9]*\\."}]}"#);
        for (name, expected) in [("www.video.example", named(false, "video")), ("video.example", named(false, "video")), ("novideo.example", named(true, "default")), ("ad7.x.example", named(false, "ads"))] {
            let port = 20_000 + name.len() as u16;
            assert_eq!(say(&mut enforcer, "1.1.1.1", port, 443, &record(name)), expected, "TLS {name}");
            assert_eq!(say(&mut enforcer, "1.1.1.1", port, 80, format!("GET / HTTP/1.1\r\nHost: {name}\r\n\r\n").as_bytes()), expected, "HTTP {name}");
            let quic = initial(&[8; 8], 0, &[wsbuilder::quic::frames::Frame::Crypto { offset: 0, data: hello(name) }]);
            assert_eq!(enforcer.decide("phone", &build_udp(PHONE, "1.1.1.1", port, 443, &quic)), expected, "QUIC {name}");
            assert_eq!(enforcer.decide("phone", &ask(name, 1)), expected, "DNS {name}");
        }
        let verdict = enforcer.outbound("phone", &ask("video.example", 1), Instant::now());
        assert!(verdict.to_device.is_some_and(|answer| answer[31] & 15 == 3) && verdict.found[0].severity == Severity::High);
        let again = enforcer.outbound("phone", &segment("1.1.1.1", 20_017, 443, 0x18, 700, b"more"), Instant::now());
        assert!(!again.allowed && again.to_device.is_some() && again.to_far.is_some() && again.found.is_empty(), "told once, refused always");
        let rows = enforcer.blocked();
        assert!(rows.dump().contains("www.video.example") && !rows.dump().contains("novideo"), "{}", rows.dump());
    }

    #[test]
    fn a_name_in_pieces_passes_until_the_last_one() {
        let mut enforcer = enforcer(r#"{"rules": [{"id": "video", "action": "drop", "domains": ["video.example"]}]}"#);
        let record = record("video.example");
        enforcer.decide("phone", &segment("1.1.1.1", 9, 443, 2, 99, b""));
        assert_eq!(enforcer.decide("phone", &segment("1.1.1.1", 9, 443, 0x18, 140, &record[40..])), named(true, "default"));
        assert_eq!(enforcer.decide("phone", &segment("1.1.1.1", 9, 443, 0x18, 100, &record[..40])), named(false, "video"));
        assert_eq!(enforcer.decide("phone", &segment("1.1.1.1", 9, 443, 0x10, 100, b"")), named(false, "video"));
        let mut fragment = segment("1.1.1.1", 9, 443, 0x18, 100, b"");
        fragment[7] = 100;
        assert_eq!(enforcer.decide("phone", &fragment), named(false, "video"), "a fragment could carry the name");
        assert_eq!(say(&mut enforcer, "1.1.1.1", 9, 443, &self::record("ok.example")), named(true, "default"), "a new connection in the same ports");
    }

    #[test]
    fn each_request_of_a_connection_is_judged() {
        let mut enforcer = enforcer(r#"{"rules": [{"id": "posts", "action": "drop", "methods": ["POST"], "url_regex": "^forum\\.example/(new|reply)"}]}"#);
        let request = |method: &str, path: &str| format!("{method} {path} HTTP/1.1\r\nHost: forum.example\r\n\r\n");
        let first = request("GET", "/new");
        assert_eq!(say(&mut enforcer, "1.1.1.1", 9, 80, first.as_bytes()), named(true, "default"));
        let next = 100 + first.len() as u32;
        assert_eq!(enforcer.decide("phone", &segment("1.1.1.1", 9, 80, 0x18, next, request("POST", "/new?x").as_bytes())), named(false, "posts"));
        let two = request("GET", "/") + &request("POST", "/reply");
        assert_eq!(say(&mut enforcer, "1.1.1.1", 10, 80, two.as_bytes()), named(false, "posts"), "both in a packet");
    }

    #[test]
    fn only_some_names_can_be_allowed() {
        let mut enforcer = enforcer(r#"{"default": "drop", "rules": [{"id": "work", "action": "allow", "domains": ["work.example"]}]}"#);
        assert_eq!(enforcer.decide("phone", &ask("mail.work.example", 1)), named(true, "work"));
        assert_eq!(enforcer.decide("phone", &ask("play.example", 1)), named(false, "default"));
        assert_eq!(say(&mut enforcer, "1.1.1.1", 9, 443, &record("work.example")), named(true, "work"));
        assert_eq!(say(&mut enforcer, "1.1.1.1", 10, 443, &record("play.example")), named(false, "default"));
        assert_eq!(say(&mut enforcer, "1.1.1.1", 11, 22, b"SSH-2.0-x\r\n"), named(false, "default"), "it has no name");
        assert_eq!(enforcer.decide("phone", &build(PHONE, "1.1.1.1", ICMP, 0, 0)), named(false, "default"));
        let smuggled = "GET http://work.example/ HTTP/1.1\r\nHost: play.example\r\n\r\n";
        assert_eq!(say(&mut enforcer, "1.1.1.1", 12, 80, smuggled.as_bytes()), named(false, "default"), "two names");
    }

    #[test]
    fn strict_closes_the_ways_around() {
        let mut enforcer = enforcer(r#"{"strict": true, "rules": [{"id": "my-doh", "action": "allow", "domains": ["dns.quad9.net"]}]}"#);
        enforcer.set_servers(vec!["10.77.0.1".parse().unwrap()], "vpn.internal".into());
        let strict = |why: &str| named(false, &format!("strict:{why}"));
        assert_eq!(enforcer.decide("phone", &ask("use-application-dns.net", 1)), strict("hides-names"));
        assert_eq!(say(&mut enforcer, "1.1.1.1", 9, 443, &record("cloudflare-dns.com")), strict("hides-names"));
        assert_eq!(say(&mut enforcer, "1.1.1.1", 10, 443, &record("dns.quad9.net")), named(true, "my-doh"));
        assert_eq!(say(&mut enforcer, "1.1.1.1", 11, 443, &record("")), strict("no-name"));
        assert_eq!(say(&mut enforcer, "192.168.1.9", 11, 443, &record("")), named(true, "default"), "devices of the network have none");
        assert_eq!(enforcer.decide("phone", &segment("1.1.1.1", 12, 853, 2, 99, b"")), strict("encrypted-dns"));
        assert_eq!(enforcer.decide("phone", &segment("10.77.0.1", 12, 853, 2, 99, b"")), named(true, "default"));
        let mut quic = initial(&[8; 8], 0, &[]);
        quic[4] = 2;
        assert_eq!(enforcer.decide("phone", &build_udp(PHONE, "1.1.1.1", 13, 443, &quic)), strict("unreadable"));
        let keys = enforcer.outbound("phone", &ask("a.example", 65), Instant::now());
        assert!(!keys.allowed && keys.is_quiet && keys.to_device.is_some_and(|answer| answer[31] & 15 == 0));
        assert!(enforcer.decide("phone", &ask("vpn.internal", 65)).0, "the panel needs its record");
    }

    #[test]
    fn contents_are_matched_also_across_packets() {
        let mut enforcer = enforcer(r#"{"rules": [{"id": "jndi", "action": "drop", "payload_regex": "\\$\\{jndi:"}, {"id": "irc", "action": "watch", "payload_regex": "^NICK ", "alert": "medium"}]}"#);
        enforcer.decide("phone", &segment("1.1.1.1", 9, 8080, 2, 99, b""));
        assert!(enforcer.decide("phone", &segment("1.1.1.1", 9, 8080, 0x18, 100, b"x=${jn")).0);
        assert_eq!(enforcer.decide("phone", &segment("1.1.1.1", 9, 8080, 0x18, 106, b"di:ldap")), named(false, "jndi"));
        enforcer.decide("phone", &segment("1.1.1.1", 9, 8080, 2, 99, b""));
        assert!(enforcer.decide("phone", &segment("1.1.1.1", 9, 8080, 0x18, 106, b"di:ldap")).0, "the end comes first");
        assert_eq!(enforcer.decide("phone", &segment("1.1.1.1", 9, 8080, 0x18, 100, b"x=${jn")), named(false, "jndi"));
        let verdict = enforcer.outbound("phone", &segment("1.1.1.1", 10, 6667, 0x18, 100, b"NICK x\r\n"), Instant::now());
        assert!(verdict.allowed && verdict.found.len() == 1 && verdict.found[0].severity == Severity::Medium);
        assert!(Policy::compile(&doc(r#"{"rules": [{"id": "a", "action": "allow", "payload_regex": "x"}]}"#)).is_err());
    }

    #[test]
    fn limits_slow_down_without_refusing() {
        let mut enforcer = enforcer(r#"{"rules": [{"id": "slow", "action": "limit", "domains": ["cdn.example"], "limit": {"upload_bytes_per_second": 1000, "download_bytes_per_second": 1000, "burst": 1}},
            {"id": "few", "action": "limit", "ports": [[25, 25]], "limit": {"new_flows_per_second": 1, "burst": 2}}]}"#);
        let now = Instant::now();
        let syn = segment("1.1.1.1", 9, 443, 2, 99, b"");
        assert!(enforcer.outbound("phone", &syn, now).allowed && enforcer.outbound("phone", &segment("1.1.1.1", 9, 443, 0x18, 100, &record("a.cdn.example")), now).allowed);
        let big = segment("1.1.1.1", 9, 443, 0x18, 900, &[0; 900]);
        let over = enforcer.outbound("phone", &big, now);
        assert_eq!((over.allowed, over.is_quiet, &*over.reason), (false, true, "slow:over-limit"));
        assert!(enforcer.outbound("phone", &big, now + Duration::from_secs(1)).allowed);
        let mut reply = build("1.1.1.1", PHONE, TCP, 443, 9);
        reply[33] = 0x10;
        let count = (0..100).filter(|_| enforcer.inbound("phone", &reply, now).allowed).count();
        assert!((20..=30).contains(&count), "{count} packets of 40 bytes in 1000");
        let opened = |enforcer: &mut Enforcer, port: u16| enforcer.outbound("phone", &segment("1.1.1.1", port, 25, 2, 9, b""), now).allowed;
        assert_eq!((1..=4).map(|port| opened(&mut enforcer, port)).collect::<Vec<_>>(), [true, true, false, false]);
        assert!(enforcer.outbound("phone", &segment("1.1.1.1", 1, 25, 0x10, 10, b""), now).allowed, "one that is open goes on");
    }

    #[test]
    fn a_rate_of_new_connections_counts_each_one_once() {
        let mut enforcer = enforcer(r#"{"strict": true, "rules": [{"id": "slow", "action": "limit", "ports": [[8000, 8000]], "limit": {"new_flows_per_second": 0.1, "burst": 20}}]}"#);
        let rules = std::mem::take(&mut enforcer.policy);
        enforcer.decide("phone", &segment("1.1.1.1", 9, 8000, 0x18, 100, b"before the rule"));
        enforcer.swap(rules);
        assert!(enforcer.decide("phone", &segment("1.1.1.1", 9, 8000, 0x10, 115, b"")).0);
        for (port, expected) in [(1, true), (2, true), (3, false)] {
            assert_eq!(enforcer.decide("phone", &segment("1.1.1.1", port, 8000, 2, 99, b"")).0, expected, "{port}");
            if expected {
                assert!(enforcer.decide("phone", &segment("1.1.1.1", port, 8000, 0x10, 100, b"")).0);
                assert!(enforcer.decide("phone", &segment("1.1.1.1", port, 8000, 0x18, 100, b"GET / HTTP/1.1\r\nHost: a.example\r\n\r\n")).0);
                assert!(enforcer.decide("phone", &segment("1.1.1.1", port, 8000, 0x11, 137, b"")).0);
            }
        }
    }

    #[test]
    fn others_open_connections_only_if_a_rule_lets_them() {
        let mut enforcer = enforcer(r#"{"default_in": "drop", "default": "drop", "rules": [{"id": "ssh", "action": "allow", "direction": "in", "peers": ["phone"], "dst": ["10.77.0.3/32"], "ports": [[22, 22]]},
            {"id": "no-ping", "action": "reject", "direction": "in", "proto": ["udp"]}, {"id": "web", "action": "allow", "ports": [[443, 443]]}]}"#);
        let now = Instant::now();
        let knock = |from: &str, sport: u16, dport: u16, flags: u8| {
            let mut raw = build(from, PHONE, TCP, sport, dport);
            (raw[32], raw[33]) = (0x50, flags);
            raw
        };
        assert!(enforcer.inbound("phone", &knock("10.77.0.3", 5000, 22, 2), now).allowed);
        assert_eq!(&*enforcer.outbound("phone", &segment("10.77.0.3", 22, 5000, 0x12, 1, b""), now).reason, "reply");
        assert!(!enforcer.inbound("phone", &knock("10.77.0.4", 5000, 22, 2), now).allowed);
        assert!(!enforcer.inbound("phone", &knock("10.77.0.3", 5000, 80, 2), now).allowed);
        assert!(enforcer.inbound("phone", &knock("1.1.1.1", 443, 9, 0x12), now).allowed, "an answer");
        let call = enforcer.inbound("phone", &build_udp("1.1.1.1", PHONE, 9, 9, b"hi"), now);
        assert!(!call.allowed && call.to_far.is_some() && call.to_device.is_none());
        assert!(enforcer.outbound("phone", &build_udp(PHONE, "1.1.1.1", 9, 443, b"hi"), now).allowed);
        assert!(enforcer.inbound("phone", &build_udp("1.1.1.1", PHONE, 443, 9, b"hi"), now).allowed, "of a known connection");
        let mut tiny = knock("10.77.0.4", 5000, 22, 2);
        tiny.truncate(28);
        (tiny[3], tiny[6]) = (28, 0x20);
        assert!(!enforcer.inbound("phone", &tiny, now).allowed, "its flags come later");
        // Rules that end what is open also end what others opened.
        enforcer.swap(Policy::compile(&doc(r#"{"default_in": "drop"}"#)).unwrap());
        let answer = segment("10.77.0.3", 22, 5000, 0x10, 2, b"");
        assert!(enforcer.outbound("phone", &answer, now).allowed);
        enforcer.swap(Policy::compile(&doc(r#"{"rules": [{"id": "shut", "action": "drop", "direction": "in", "terminate": true}]}"#)).unwrap());
        assert!(!enforcer.outbound("phone", &answer, now).allowed && !enforcer.outbound("phone", &answer, now).allowed);
    }

    #[test]
    fn answers_of_the_dns_are_not_incoming_connections() {
        for rules in [r#"{"default_in": "drop"}"#, r#"{"default_in": "drop", "strict": true}"#] {
            let (mut enforcer, now) = (enforcer(rules), Instant::now());
            let answer = build_udp("9.9.9.9", PHONE, 53, 5000, b"an answer");
            assert!(!enforcer.inbound("phone", &answer, now).allowed, "nobody asked");
            assert!(enforcer.outbound("phone", &ask("a.example", 1), now).allowed);
            assert!(enforcer.inbound("phone", &answer, now).allowed, "{rules}");
        }
    }

    #[test]
    fn a_start_with_contents_does_not_hide_a_name() {
        let rules = r#"{"rules": [{"id": "x", "action": "drop", "domains": ["x.example"]}]}"#;
        let blocked = names::tests::record("x.example");
        for early in [&blocked[..], b"junk"] {
            let (mut enforcer, now) = (enforcer(rules), Instant::now());
            assert!(!enforcer.outbound("phone", &segment("1.1.1.1", 9, 443, 2, 99, early), now).allowed);
            // The system tries again without them.
            assert_eq!(say(&mut enforcer, "1.1.1.1", 9, 443, &blocked), named(false, "x"));
            assert!(say(&mut enforcer, "1.1.1.1", 10, 443, &names::tests::record("a.example")).0);
        }
        let mut enforcer = enforcer(r#"{"rules": [{"id": "ssh", "action": "drop", "ports": [[22, 22]]}]}"#);
        assert!(enforcer.outbound("phone", &segment("1.1.1.1", 9, 443, 2, 99, b"junk"), Instant::now()).allowed, "nothing to read");
    }

    #[test]
    fn a_lost_packet_does_not_stop_an_upload() {
        let (mut enforcer, now) = (enforcer(r#"{"rules": [{"id": "x", "action": "drop", "domains": ["x.example"]}]}"#), Instant::now());
        let head = b"PUT / HTTP/1.1\r\nHost: a.example\r\nContent-Length: 200000\r\n\r\n";
        let first = 100 + head.len() as u32;
        // Many uploads at once, each with a lost packet: none is refused and others can still start.
        for port in 1..40 {
            assert!(say(&mut enforcer, "1.1.1.1", port, 80, head).0);
            let mut passed = 0;
            for index in 1..140 {
                passed += i32::from(enforcer.outbound("phone", &segment("1.1.1.1", port, 80, 0x10, first + index * 1400, &[b'\n'; 1400]), now).allowed);
            }
            assert!(passed >= if port == 1 { 139 } else { 10 }, "{port}: {passed}");
        }
        assert!(say(&mut enforcer, "1.1.1.1", 99, 443, &names::tests::record("b.example")).0);
        // What comes after the lost one is read once it arrives.
        let hidden = b"GET / HTTP/1.1\r\nHost: x.example\r\n\r\n";
        assert!(say(&mut enforcer, "2.2.2.2", 1, 80, b"GET / HTTP/1.1\r\nHost: a.example\r\n\r\n").0);
        let after = 100 + hidden.len() as u32;
        assert!(enforcer.decide("phone", &segment("2.2.2.2", 1, 80, 0x18, after + 10, &hidden[10..])).0);
        assert_eq!(enforcer.decide("phone", &segment("2.2.2.2", 1, 80, 0x18, after, &hidden[..10])), named(false, "x"));
    }

    #[test]
    fn unfinished_starts_have_a_limit() {
        let mut enforcer = enforcer(r#"{"rules": [{"id": "x", "action": "drop", "domains": ["x.example"]}]}"#);
        let part = [&[22, 3, 1, 0x3f, 0xff, 1, 0, 0x3f, 0xfb][..], &[0; 1300]].concat();
        let mut refused = 0;
        for port in 1..4000 {
            refused += i32::from(!say(&mut enforcer, "1.1.1.1", port, 443, &part).0);
        }
        assert!((1000..3900).contains(&refused), "{refused}");
        assert!(enforcer.decide("tv", &segment("1.1.1.1", 9, 443, 0x18, 1, &part)).0, "each device has its own");
    }

    #[test]
    fn rules_follow_the_clock() {
        let schedule = |text: &str| schedule(&doc(text)).unwrap();
        let night = schedule(r#"{"days": ["fri"], "from": "22:00", "to": "07:00"}"#);
        assert_eq!([(5, 1320), (6, 419), (6, 420), (5, 419), (6, 1320)].map(|(day, minute)| night.holds(day, minute)), [true, true, false, false, false]);
        let work = schedule(r#"{"from": "09:00", "to": "17:30"}"#);
        assert!(work.holds(0, 540) && !work.holds(0, 1050));
        let now = unix_now();
        let mut enforcer = enforcer(&format!(r#"{{"rules": [{{"id": "ban", "action": "drop", "until": {}}}]}}"#, now + 60.0));
        assert!(!enforcer.decide("phone", &tcp("1.1.1.1", 9, 443)).0);
        enforcer.tick(now + 61.0);
        assert!(enforcer.decide("phone", &tcp("1.1.1.1", 9, 443)).0);
        for bad in [r#"{"from": "25:00"}"#, r#"{"days": ["lun"]}"#, r#"{"from": "10:00", "to": "10:00"}"#, r#"{"from": "9:00"}"#, "[]"] {
            assert!(super::schedule(&doc(bad)).is_err(), "{bad}");
        }
    }

    #[test]
    fn regular_expressions_cannot_be_heavy() {
        for good in [r"(^|\.)x[0-9]{1,3}\.example$", r"[]a]+", r"^(?:[a-z0-9-]+\.){0,5}example\.com$", r"\d{4}"] {
            assert!(regex(good).is_ok(), "{good}: {:?}", regex(good).err());
        }
        for bad in ["", "(", "(a{500}){2}", "((a{30}){30})", &"a".repeat(MAX_PATTERN + 1)] {
            assert!(regex(bad).is_err(), "{bad}");
        }
        let text = "a".repeat(MAX_PAYLOAD);
        let started = Instant::now();
        assert!(!regex("(a|aa|a*){20,40}b").unwrap().is_match(&text));
        assert!(started.elapsed() < Duration::from_millis(500), "{:?}", started.elapsed());
    }

    #[test]
    fn open_connections_survive_rules_by_name() {
        let mut enforcer = enforcer("{}");
        say(&mut enforcer, "1.1.1.1", 9, 443, &record("video.example"));
        enforcer.swap(Policy::compile(&doc(r#"{"default": "drop", "rules": [{"id": "work", "action": "allow", "domains": ["work.example"]}]}"#)).unwrap());
        for sequence in [5000, 5001, 5002] {
            assert!(enforcer.decide("phone", &segment("1.1.1.1", 9, 443, 0x18, sequence, b"\x17\x03\x03data")).0);
        }
        assert_eq!(say(&mut enforcer, "1.1.1.1", 9, 443, &record("video.example")), named(false, "default"), "but not a new one");
        enforcer.swap(Policy::compile(&doc(r#"{"rules": [{"id": "all", "action": "drop", "terminate": true}]}"#)).unwrap());
        assert!(!enforcer.decide("phone", &segment("1.1.1.1", 9, 443, 0x18, 5003, b"x")).0);
    }
}

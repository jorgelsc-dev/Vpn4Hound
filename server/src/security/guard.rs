//! The security engine of the packet loop. Each packet costs a few map lookups and counters; anything heavier
//! (horizontal scans, volume spikes, expiries, files) waits for the round of the server every 3 s.

use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::hash::{Hash, Hasher};
use std::net::IpAddr;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use wsbuilder::timeutil::iso_utc;
use wsbuilder::{obj, Json};

use super::{alerts_path, Config, Kind, Response, Severity};
use crate::bounded::Bounded;
use crate::events::{append, emit, Level};
use crate::files::{int, num, read_object, run_dir, text, token, unix_now, write_json};
use crate::packet::{Packet, ICMP, ICMP6, TCP, UDP};
use crate::tunnel::dns::{read_name, Hit};
use crate::Res;

/// How long an address where a device authenticated stays safe from bans.
const TRUSTED_FOR: f64 = 86_400.0;
const MAX_ALERTS: usize = 200;
const SHOWN_ALERTS: usize = 25;
const MAX_ATTEMPTS: usize = 8192;
const MAX_BEACONS: usize = 512;
const MAX_SOURCES: usize = 4096;
const MAX_BASES: usize = 1024;
const MAX_COOLDOWNS: usize = 4096;
const MB: f64 = 1_000_000.0;

fn state_path() -> PathBuf {
    run_dir().join("security-state.json")
}

/// A token bucket; a rate of 0 is no limit.
#[derive(Default)]
pub struct Bucket {
    tokens: f64,
    last: Option<Instant>,
}

impl Bucket {
    pub fn take(&mut self, amount: f64, rate: f64, burst: f64, now: Instant) -> bool {
        if rate <= 0.0 {
            return true;
        }
        let capacity = (rate * burst).max(amount); // a single large packet must always be able to pass
        let tokens = self.last.map_or(capacity, |last| (self.tokens + (now - last).as_secs_f64() * rate).min(capacity));
        self.last = Some(now);
        let allowed = tokens >= amount;
        self.tokens = if allowed { tokens - amount } else { tokens };
        allowed
    }
}

/// A count over fixed windows, with whether the current one already raised its alert.
#[derive(Default)]
struct Counter {
    start: Option<Instant>,
    count: u64,
    alerted: bool,
}

impl Counter {
    /// Adds `amount`; returns the total of the window and the total of the one that just ended, if any.
    fn add(&mut self, amount: u64, window: Duration, now: Instant) -> (u64, Option<u64>) {
        let mut finished = None;
        if self.start.is_none_or(|start| now - start >= window) {
            finished = self.start.map(|_| self.count);
            (self.start, self.count, self.alerted) = (Some(now), 0, false);
        }
        self.count += amount;
        (self.count, finished)
    }

    /// True once per window, when `total` first passes `limit`.
    fn passes(&mut self, total: u64, limit: f64) -> bool {
        let passes = total as f64 > limit && !self.alerted;
        self.alerted |= passes;
        passes
    }
}

/// Connection attempts in the current window: whether each target answered.
#[derive(Default)]
struct Scan {
    start: Option<Instant>,
    attempts: HashMap<(IpAddr, u16), bool>,
    ports: HashMap<IpAddr, u32>,
    vertical_alerted: bool,
}

#[derive(Default)]
struct Dns {
    start: Option<Instant>,
    long: u64,
    names: HashMap<String, HashSet<u64>>,
    alerted: bool,
}

#[derive(Default)]
struct Volume {
    counter: Counter,
    average: f64,
    windows: u32,
}

/// What the engine knows of one device.
#[derive(Default)]
struct Watch {
    /// Rate limit chosen for the configuration version that is cached.
    limit: Option<(String, Option<usize>)>,
    packets: Bucket,
    upload: Bucket,
    download: Bucket,
    flows: Bucket,
    throttle: Bucket,
    limited: u64,
    reported: u64,
    scan: Scan,
    flood: Counter,
    volume: Volume,
    dns: Dns,
    nxdomain: Counter,
    drops: Counter,
    bypass: Counter,
    beacons: Option<Bounded<(IpAddr, u16), VecDeque<Instant>>>,
}

impl Watch {
    fn rule(&mut self, config: &Config, peer: &str) -> Option<usize> {
        if self.limit.as_ref().is_none_or(|(version, _)| *version != config.version) {
            self.limit = Some((config.version.clone(), config.limit_for(peer)));
        }
        self.limit.as_ref().and_then(|(_, rule)| *rule)
    }
}

/// A quarantine or throttle of a device.
#[derive(Clone)]
struct Hold {
    action: Response,
    until: f64,
    since: f64,
    reason: String,
    by: String,
}

/// An alert waiting to be raised once the device is no longer borrowed.
type Pending = (Kind, Json);

pub struct Guard {
    pub config: Config,
    pub error: Option<String>,
    watches: HashMap<String, Watch>,
    holds: HashMap<String, Hold>,
    bans: HashMap<IpAddr, f64>,
    handshakes: HashMap<IpAddr, Counter>,
    /// When each alert was last raised, and how severe it was.
    cooldowns: HashMap<(String, Kind), (Instant, Severity)>,
    /// Addresses from which a device authenticated in the last day: never banned, as a source address can be forged.
    trusted: HashMap<IpAddr, f64>,
    alerts: VecDeque<Json>,
    counts: BTreeMap<&'static str, i64>,
    dropped: BTreeMap<&'static str, i64>,
    suppressed: i64,
    /// Addresses of this computer and of the server in the VPN: their SSH is never cut.
    own: HashSet<IpAddr>,
    /// Addresses of the server in the VPN: their DNS is never cut.
    servers: Vec<IpAddr>,
}

impl Default for Guard {
    fn default() -> Self {
        Guard::new()
    }
}

/// The registrable part of a name, roughly: two labels, or three under a short second level (`co.uk`).
fn base(name: &str) -> &str {
    let labels: Vec<&str> = name.rsplitn(4, '.').collect();
    let keep = if labels.len() >= 3 && labels[0].len() == 2 && labels[1].len() <= 3 { 3 } else { 2 };
    if labels.len() <= keep {
        return name;
    }
    let cut: usize = labels[..keep].iter().map(|label| label.len() + 1).sum::<usize>() - 1;
    &name[name.len() - cut..]
}

fn digest(text: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    hasher.finish()
}

fn describe(kind: Kind) -> &'static str {
    match kind {
        Kind::PortScan => "possible port scan",
        Kind::Flood => "flood of new connections",
        Kind::Volume => "unusual upload volume (exfiltration?)",
        Kind::DnsTunnel => "possible DNS tunnel",
        Kind::DnsFailures => "many names that do not exist (DGA malware?)",
        Kind::Beaconing => "connections at a regular interval (beaconing)",
        Kind::HandshakeFailures => "many failed handshakes on the VPN port",
        Kind::PolicyDrops => "many connections refused by the policy",
        Kind::Blocklist => "asked for a domain of a block list",
        Kind::DnsBypass => "tried a DNS server other than the one of the VPN",
        Kind::RateLimit => "over its rate limit",
        Kind::Signature => "sent a known attack string",
        Kind::Honeypot => "connected to a decoy of the honeypot (probing the server)",
        Kind::Rule => "a rule of the policy matched",
    }
}

impl Guard {
    pub fn new() -> Guard {
        let mut guard = Guard {
            config: Config::default(),
            error: None,
            watches: HashMap::new(),
            holds: HashMap::new(),
            bans: HashMap::new(),
            handshakes: HashMap::new(),
            cooldowns: HashMap::new(),
            trusted: HashMap::new(),
            alerts: VecDeque::new(),
            counts: BTreeMap::new(),
            dropped: BTreeMap::new(),
            suppressed: 0,
            own: HashSet::new(),
            servers: Vec::new(),
        };
        guard.restore();
        guard
    }

    pub fn configure(&mut self, config: Config) {
        self.config = config;
        self.error = None;
    }

    pub fn set_addresses(&mut self, own: HashSet<IpAddr>, servers: Vec<IpAddr>) {
        self.own = own.into_iter().chain(servers.iter().copied()).collect();
        self.servers = servers;
    }

    /// An address of this computer (or of the server in the VPN).
    pub fn is_own(&self, ip: IpAddr) -> bool {
        self.own.contains(&ip.to_canonical())
    }

    /// Destinations that no automatic measure cuts; `port` is that of the far side.
    fn is_protected(&self, proto: u8, ip: IpAddr, port: Option<u16>) -> bool {
        let is_server = self.servers.contains(&ip);
        (proto == TCP && port == Some(22) && self.own.contains(&ip))
            || (matches!(proto, UDP | TCP) && port == Some(53) && is_server)
            || (matches!(proto, ICMP | ICMP6) && is_server)
            || self.config.is_protected(proto, ip, port)
    }

    fn hold_of(&self, peer: &str) -> Option<Response> {
        if self.holds.is_empty() { None } else { self.holds.get(peer).map(|hold| hold.action) }
    }

    fn watch(&mut self, peer: &str) -> &mut Watch {
        if !self.watches.contains_key(peer) {
            self.watches.insert(peer.to_string(), Watch::default());
        }
        self.watches.get_mut(peer).expect("just inserted")
    }

    fn drop_count(&mut self, reason: &'static str) -> Option<&'static str> {
        *self.dropped.entry(reason).or_default() += 1;
        Some(reason)
    }

    /// A packet from a device. `Some(reason)` drops it.
    pub fn outbound(&mut self, peer: &str, data: &[u8], info: &Packet, ports: Option<(u16, u16)>, now: Instant) -> Option<&'static str> {
        let protected = self.is_protected(info.protocol, info.dst, ports.map(|ports| ports.1));
        let hold = self.hold_of(peer);
        if hold == Some(Response::Quarantine) && !protected {
            return self.drop_count("quarantined");
        }
        let detection = self.config.detection;
        let (config, throttle_pps) = (&self.config, self.config.response.throttle_pps);
        let watch = {
            if !self.watches.contains_key(peer) {
                self.watches.insert(peer.to_string(), Watch::default());
            }
            self.watches.get_mut(peer).expect("just inserted")
        };
        let attempt = attempt_of(data, info, ports);
        let is_new = match attempt {
            Some((_, true)) => true,
            Some((target, false)) => !watch.scan.attempts.contains_key(&target),
            None => false,
        };
        let mut pending: Vec<Pending> = Vec::new();
        let mut verdict = None;
        if !protected {
            if let Some(rule) = watch.rule(config, peer).map(|at| &config.limits[at]) {
                let size = data.len() as f64;
                let fits = watch.packets.take(1.0, rule.packets, rule.burst, now)
                    && watch.upload.take(size, rule.upload, rule.burst, now)
                    && (!is_new || watch.flows.take(1.0, rule.flows, rule.burst, now));
                if !fits {
                    watch.limited += 1;
                    if !rule.alert_only {
                        verdict = Some("rate-limit");
                    }
                }
            }
            if verdict.is_none() && hold == Some(Response::Throttle) && !watch.throttle.take(1.0, throttle_pps, 2.0, now) {
                verdict = Some("throttled");
            }
        }
        if detection {
            observe_outbound(config, watch, data, info, ports, attempt, is_new, now, &mut pending);
        }
        for (kind, details) in pending {
            self.raise(peer, kind, None, details, now);
        }
        verdict.and_then(|reason| self.drop_count(reason))
    }

    /// A packet for a device; false drops it.
    pub fn inbound(&mut self, peer: &str, data: &[u8], info: &Packet, ports: Option<(u16, u16)>, now: Instant) -> bool {
        let protected = self.is_protected(info.protocol, info.src, ports.map(|ports| ports.0));
        let hold = self.hold_of(peer);
        if hold == Some(Response::Quarantine) && !protected {
            self.drop_count("quarantined");
            return false;
        }
        let (config, throttle_pps) = (&self.config, self.config.response.throttle_pps);
        let watch = {
            if !self.watches.contains_key(peer) {
                self.watches.insert(peer.to_string(), Watch::default());
            }
            self.watches.get_mut(peer).expect("just inserted")
        };
        let mut verdict = None;
        if !protected {
            if let Some(rule) = watch.rule(config, peer).map(|at| &config.limits[at]) {
                if !watch.download.take(data.len() as f64, rule.download, rule.burst, now) {
                    watch.limited += 1;
                    if !rule.alert_only {
                        verdict = Some("rate-limit");
                    }
                }
            }
            if verdict.is_none() && hold == Some(Response::Throttle) && !watch.throttle.take(1.0, throttle_pps, 2.0, now) {
                verdict = Some("throttled");
            }
        }
        let mut pending = Vec::new();
        if config.detection {
            observe_inbound(config, watch, data, info, ports, now, &mut pending);
        }
        for (kind, details) in pending {
            self.raise(peer, kind, None, details, now);
        }
        match verdict {
            Some(reason) => {
                self.drop_count(reason);
                false
            }
            None => true,
        }
    }

    /// The policy (ACL) refused a packet of this device.
    pub fn policy_dropped(&mut self, peer: &str, now: Instant) {
        let Some(_) = self.config.severity(Kind::PolicyDrops) else { return };
        let window = Duration::from_secs_f64(self.config.value(Kind::PolicyDrops, "window"));
        let limit = self.config.value(Kind::PolicyDrops, "count");
        let watch = self.watch(peer);
        let (total, _) = watch.drops.add(1, window, now);
        if watch.drops.passes(total, limit) {
            self.raise(peer, Kind::PolicyDrops, None, obj! { "drops" => total as i64, "window" => window.as_secs() as i64 }, now);
        }
    }

    /// The device asked a resolver other than the server, which `dns.json` forbids.
    pub fn dns_bypass(&mut self, peer: &str, target: IpAddr, port: u16, now: Instant) {
        if self.config.severity(Kind::DnsBypass).is_none() {
            return;
        }
        let cooldown = self.config.cooldown;
        let watch = self.watch(peer);
        let (total, _) = watch.bypass.add(1, cooldown, now);
        if watch.bypass.passes(total, 0.0) {
            self.raise(peer, Kind::DnsBypass, None, obj! { "resolver" => target.to_string(), "port" => i64::from(port) }, now);
        }
    }

    /// A list of the DNS of the server stopped a question of this device.
    pub fn blocklisted(&mut self, peer: &str, hit: &Hit, now: Instant) {
        let Some(severity) = self.config.severity(Kind::Blocklist).and(hit.alert) else { return };
        let mut details = obj! { "list" => hit.list.as_str(), "category" => hit.category.as_str() };
        if self.config.record_names {
            details.set("name", hit.name.as_str());
        }
        self.raise(peer, Kind::Blocklist, Some(severity), details, now);
    }

    /// A handshake from `ip` was refused. `known` addresses belong to connected devices and are never banned.
    pub fn handshake_failed(&mut self, ip: IpAddr, known: bool, now: Instant) {
        if known || self.config.severity(Kind::HandshakeFailures).is_none() {
            return;
        }
        if self.handshakes.len() >= MAX_SOURCES && !self.handshakes.contains_key(&ip) {
            self.handshakes.retain(|_, counter| counter.start.is_some_and(|start| now - start < Duration::from_secs(60)));
            if self.handshakes.len() >= MAX_SOURCES {
                return;
            }
        }
        let limit = self.config.value(Kind::HandshakeFailures, "per_minute");
        let counter = self.handshakes.entry(ip).or_default();
        let (total, _) = counter.add(1, Duration::from_secs(60), now);
        if !counter.passes(total, limit) {
            return;
        }
        let response = &self.config.response;
        let banned = response.enabled && response.ban_handshakes && !self.trusted.contains_key(&ip);
        if banned {
            self.bans.insert(ip, unix_now() + response.seconds as f64);
            self.save();
        }
        let details = obj! { "source" => ip.to_string(), "failures" => total as i64, "banned" => banned };
        self.raise("", Kind::HandshakeFailures, None, details, now);
    }

    /// A device completed a handshake from `ip`: forged failures from this address never ban it.
    pub fn authenticated(&mut self, ip: IpAddr) {
        let now = unix_now();
        if self.trusted.len() >= MAX_SOURCES && !self.trusted.contains_key(&ip) {
            self.trusted.retain(|_, since| now - *since < TRUSTED_FOR);
        }
        if self.trusted.len() < MAX_SOURCES {
            let was_new = self.trusted.insert(ip, now).is_none();
            if self.bans.remove(&ip).is_some() || was_new {
                self.save();
            }
        }
    }

    /// Handshakes from this address are ignored for a while.
    pub fn is_banned(&self, ip: IpAddr) -> bool {
        !self.bans.is_empty() && self.bans.get(&ip).is_some_and(|until| *until > unix_now())
    }

    fn respond(&mut self, peer: &str, kind: Kind, severity: Severity) -> &'static str {
        let response = self.config.response.clone();
        if !response.enabled || peer.is_empty() || severity < response.min_severity || matches!(kind, Kind::RateLimit | Kind::DnsBypass) {
            return "none";
        }
        if response.exempt.contains(peer) {
            return "exempt";
        }
        if self.holds.contains_key(peer) {
            return "already";
        }
        // A wrong rule must never lock everyone out.
        if self.holds.len() >= response.max_peers {
            return "limit_reached";
        }
        self.hold(peer, response.action, response.seconds, kind.name(), "automatic");
        response.action.name()
    }

    fn raise(&mut self, peer: &str, kind: Kind, severity: Option<Severity>, details: Json, now: Instant) {
        let Some(severity) = severity.or_else(|| self.config.severity(kind)) else { return };
        // Each rule asks for its own alert.
        let about = if kind == Kind::Rule { format!("{peer}\n{}", text(&details, "rule")) } else { peer.to_string() };
        let key = (about, kind);
        // A more severe alert of the same kind is never held back.
        if self.cooldowns.get(&key).is_some_and(|(last, before)| now - *last < self.config.cooldown && severity <= *before) {
            self.suppressed += 1;
            return;
        }
        if self.cooldowns.len() >= MAX_COOLDOWNS {
            let cooldown = self.config.cooldown;
            self.cooldowns.retain(|_, (last, _)| now - *last < cooldown);
        }
        self.cooldowns.insert(key, (now, severity));
        let action = self.respond(peer, kind, severity);
        let time = unix_now();
        let who = if peer.is_empty() { "the VPN port".to_string() } else { peer.to_string() };
        let alert = obj! {
            "id" => token(6), "time" => time, "at" => iso_utc(time), "peer" => peer, "kind" => kind.name(), "severity" => severity.name(),
            "message" => format!("{who}: {}", describe(kind)), "action" => action, "details" => details,
        };
        *self.counts.entry(kind.name()).or_default() += 1;
        // The details (addresses, names) stay in alerts.ndjson, which needs the traffic permission; logs do not.
        eprintln!("ALERT {} {}: {} (response: {action})", severity.name(), text(&alert, "message"), alert.get("id").map(Json::dump).unwrap_or_default());
        if let Err(error) = append(&alerts_path(), &alert.dump()) {
            eprintln!("Cannot record the alert: {error}");
        }
        let level = if severity == Severity::Low { Level::Info } else { Level::Warning };
        emit("security", level, "alert", obj! { "kind" => kind.name(), "severity" => severity.name(), "peer" => peer, "action" => action });
        self.alerts.push_front(alert);
        self.alerts.truncate(MAX_ALERTS);
    }

    /// Quarantines (or throttles) a device until it is released or `seconds` pass.
    pub fn hold(&mut self, peer: &str, action: Response, seconds: u64, reason: &str, by: &str) {
        let now = unix_now();
        let hold = Hold { action, until: now + seconds as f64, since: now, reason: reason.into(), by: by.into() };
        self.holds.insert(peer.to_string(), hold);
        println!("{peer} is in {} for {seconds} s ({reason}); it still reaches the protected destinations.", action.name());
        emit("security", Level::Warning, "hold", obj! { "peer" => peer, "action" => action.name(), "seconds" => seconds as i64, "by" => by });
        self.save();
    }

    pub fn release(&mut self, peer: &str) -> bool {
        let released = self.holds.remove(peer).is_some();
        if released {
            emit("security", Level::Info, "released", obj! { "peer" => peer });
            println!("{peer} was released.");
            self.save();
        }
        released
    }

    /// A request of the panel or the command line.
    pub fn command(&mut self, command: &Json, is_peer: impl Fn(&str) -> bool) -> Res<String> {
        let peer = text(command, "peer");
        match text(command, "action") {
            "release" => Ok(if self.release(peer) { format!("{peer} released.") } else { format!("{peer} was not held.") }),
            action @ ("quarantine" | "throttle") => {
                if !is_peer(peer) {
                    return Err(format!("There is no device {peer:?}."));
                }
                let seconds = int(command, "seconds", 600).clamp(30, 7 * 86400) as u64;
                let response = if action == "quarantine" { Response::Quarantine } else { Response::Throttle };
                let reason: String = text(command, "reason").chars().take(100).collect();
                self.hold(peer, response, seconds, if reason.is_empty() { "operator" } else { &reason }, "operator");
                Ok(format!("{peer} in {action} for {seconds} s."))
            }
            "unban" => {
                let ip: IpAddr = text(command, "ip").parse().map_err(|_| "Give the IP address to unban.".to_string())?;
                let removed = self.bans.remove(&ip).is_some();
                self.save();
                Ok(if removed { format!("{ip} may try handshakes again.") } else { format!("{ip} was not banned.") })
            }
            other => Err(format!("Unknown request {other:?}.")),
        }
    }

    /// What the sniffer or the honeypot saw a device do; a detector turned off in `security.json` stays quiet.
    pub fn found(&mut self, peer: &str, kind: Kind, severity: Option<Severity>, details: Json, now: Instant) {
        if self.config.detection && self.config.severity(kind).is_some() {
            self.raise(peer, kind, severity, details, now);
        }
    }

    /// The round of the server: ends windows, holds and bans.
    pub fn tick(&mut self, now: Instant, peers: &[String]) {
        let time = unix_now();
        let expired: Vec<String> = self.holds.iter().filter(|(_, hold)| hold.until <= time).map(|(peer, _)| peer.clone()).collect();
        for peer in expired {
            self.release(&peer);
        }
        let bans = self.bans.len();
        self.bans.retain(|_, until| *until > time);
        if bans != self.bans.len() {
            self.save();
        }
        self.watches.retain(|name, _| peers.contains(name));
        let config = &self.config;
        let mut pending: Vec<(String, Kind, Json)> = Vec::new();
        for (peer, watch) in &mut self.watches {
            if watch.limited > watch.reported {
                let rule = watch.limit.as_ref().and_then(|(_, rule)| *rule).and_then(|at| config.limits.get(at)).map_or("", |rule| rule.id.as_str());
                let details = obj! { "rule" => rule, "packets" => (watch.limited - watch.reported) as i64 };
                watch.reported = watch.limited;
                pending.push((peer.clone(), Kind::RateLimit, details));
            }
            if config.detection {
                let window = Duration::from_secs_f64(config.value(Kind::PortScan, "window"));
                if watch.scan.start.is_some_and(|start| now - start >= window) {
                    if let Some(details) = finish_scan(config, &mut watch.scan) {
                        pending.push((peer.clone(), Kind::PortScan, details));
                    }
                }
            }
        }
        for (peer, kind, details) in pending {
            self.raise(&peer, kind, None, details, now);
        }
    }

    fn save(&self) {
        let holds = self.holds.iter().map(|(peer, hold)| {
            let saved = obj! { "action" => hold.action.name(), "until" => hold.until, "since" => hold.since, "reason" => hold.reason.as_str(), "by" => hold.by.as_str() };
            (peer.clone(), saved)
        });
        let bans = self.bans.iter().map(|(ip, until)| (ip.to_string(), Json::from(*until)));
        let trusted = self.trusted.iter().map(|(ip, since)| (ip.to_string(), Json::from(*since)));
        let state = obj! { "holds" => Json::Object(holds.collect()), "bans" => Json::Object(bans.collect()), "trusted" => Json::Object(trusted.collect()) };
        if let Err(error) = write_json(&state_path(), &state) {
            eprintln!("Cannot keep the quarantines: {error}");
        }
    }

    /// Holds and bans outlive a restart of the server, never a reboot (they are in /run).
    fn restore(&mut self) {
        let state = read_object(&state_path());
        let now = unix_now();
        if let Some(Json::Object(holds)) = state.get("holds") {
            for (peer, saved) in holds {
                let action = if text(saved, "action") == "throttle" { Response::Throttle } else { Response::Quarantine };
                let hold = Hold { action, until: num(saved, "until"), since: num(saved, "since"), reason: text(saved, "reason").into(), by: text(saved, "by").into() };
                if hold.until > now {
                    self.holds.insert(peer.clone(), hold);
                }
            }
        }
        if let Some(Json::Object(trusted)) = state.get("trusted") {
            for (ip, since) in trusted {
                if let (Ok(ip), Some(since)) = (ip.parse::<IpAddr>(), since.as_f64()) {
                    if now - since < TRUSTED_FOR {
                        self.trusted.insert(ip, since);
                    }
                }
            }
        }
        if let Some(Json::Object(bans)) = state.get("bans") {
            for (ip, until) in bans {
                if let (Ok(ip), Some(until)) = (ip.parse(), until.as_f64().filter(|until| *until > now)) {
                    self.bans.insert(ip, until);
                }
            }
        }
    }

    pub fn status(&self) -> Json {
        let now = unix_now();
        let mut holds: Vec<Json> = self
            .holds
            .iter()
            .map(|(peer, hold)| {
                obj! {
                    "peer" => peer.as_str(), "action" => hold.action.name(), "reason" => hold.reason.as_str(), "by" => hold.by.as_str(),
                    "since" => hold.since, "until" => hold.until, "secondsLeft" => (hold.until - now).max(0.0).round() as i64,
                }
            })
            .collect();
        holds.sort_by(|a, b| text(a, "peer").cmp(text(b, "peer")));
        let bans: Vec<Json> = self.bans.iter().map(|(ip, until)| obj! { "ip" => ip.to_string(), "secondsLeft" => (until - now).max(0.0).round() as i64 }).collect();
        let limited = self.watches.iter().filter(|(_, watch)| watch.limited > 0).map(|(peer, watch)| (peer.clone(), Json::Int(watch.limited as i64)));
        let response = &self.config.response;
        obj! {
            "version" => self.config.version.as_str(), "error" => self.error.clone(), "detection" => self.config.detection,
            "response" => obj! {
                "enabled" => response.enabled, "action" => response.action.name(), "minSeverity" => response.min_severity.name(),
                "seconds" => response.seconds as i64, "maxPeers" => response.max_peers as i64,
            },
            "rateLimits" => self.config.limits.len() as i64,
            "alerts" => self.alerts.iter().take(SHOWN_ALERTS).cloned().collect::<Vec<_>>(),
            "counts" => Json::Object(self.counts.iter().map(|(kind, count)| (kind.to_string(), Json::Int(*count))).collect()),
            "suppressed" => self.suppressed,
            "dropped" => Json::Object(self.dropped.iter().map(|(reason, count)| (reason.to_string(), Json::Int(*count))).collect()),
            "holds" => holds, "bans" => bans, "limited" => Json::Object(limited.collect()),
        }
    }
}

/// The target of a connection attempt, and whether the packet opens a new connection by itself (TCP SYN, ping).
fn attempt_of(data: &[u8], info: &Packet, ports: Option<(u16, u16)>) -> Option<((IpAddr, u16), bool)> {
    let at = info.transport?;
    match (info.protocol, ports) {
        (TCP, Some((_, port))) => data.get(at + 13).filter(|flags| *flags & 0x12 == 0x02).map(|_| ((info.dst, port), true)),
        (UDP, Some((_, port))) => Some(((info.dst, port), false)),
        (ICMP, _) if data.get(at) == Some(&8) => Some(((info.dst, 0), true)),
        (ICMP6, _) if data.get(at) == Some(&128) => Some(((info.dst, 0), true)),
        _ => None,
    }
}

/// Ends a window of connection attempts: many targets that never answered on one port is a horizontal scan.
fn finish_scan(config: &Config, scan: &mut Scan) -> Option<Json> {
    let mut silent: HashMap<u16, u32> = HashMap::new();
    for ((_, port), answered) in &scan.attempts {
        if !answered {
            *silent.entry(*port).or_default() += 1;
        }
    }
    *scan = Scan::default();
    let limit = config.value(Kind::PortScan, "hosts");
    let (port, hosts) = silent.into_iter().max_by_key(|(_, hosts)| *hosts)?;
    (f64::from(hosts) > limit).then(|| obj! { "type" => "horizontal", "port" => i64::from(port), "unansweredHosts" => i64::from(hosts) })
}

#[allow(clippy::too_many_arguments)]
fn observe_outbound(
    config: &Config, watch: &mut Watch, data: &[u8], info: &Packet, ports: Option<(u16, u16)>, attempt: Option<((IpAddr, u16), bool)>, is_new: bool,
    now: Instant, pending: &mut Vec<Pending>,
) {
    let seconds = |kind, name| Duration::from_secs_f64(config.value(kind, name));
    if config.severity(Kind::Volume).is_some() {
        let window = seconds(Kind::Volume, "window");
        let volume = &mut watch.volume;
        let (total, finished) = volume.counter.add(data.len() as u64, window, now);
        if let Some(finished) = finished {
            let spike = config.value(Kind::Volume, "spike");
            if spike > 0.0 && volume.windows >= 5 && finished as f64 > spike * volume.average.max(1.0) && finished as f64 > 50.0 * MB {
                let details = obj! { "type" => "spike", "bytes" => finished as i64, "usualBytes" => volume.average.round() as i64 };
                pending.push((Kind::Volume, details));
            }
            volume.average = if volume.windows == 0 { finished as f64 } else { 0.8 * volume.average + 0.2 * finished as f64 };
            volume.windows = volume.windows.saturating_add(1);
        }
        if volume.counter.passes(total, config.value(Kind::Volume, "upload_mb") * MB) {
            pending.push((Kind::Volume, obj! { "type" => "upload", "bytes" => total as i64, "window" => window.as_secs() as i64 }));
        }
    }
    if let Some((target, opens)) = attempt {
        if config.severity(Kind::PortScan).is_some() {
            let window = seconds(Kind::PortScan, "window");
            if watch.scan.start.is_some_and(|start| now - start >= window) {
                if let Some(details) = finish_scan(config, &mut watch.scan) {
                    pending.push((Kind::PortScan, details));
                }
            }
            let scan = &mut watch.scan;
            scan.start.get_or_insert(now);
            if scan.attempts.len() < MAX_ATTEMPTS && !scan.attempts.contains_key(&target) {
                scan.attempts.insert(target, false);
                let ports = scan.ports.entry(target.0).or_default();
                *ports += 1;
                if f64::from(*ports) > config.value(Kind::PortScan, "ports") && !scan.vertical_alerted {
                    scan.vertical_alerted = true;
                    pending.push((Kind::PortScan, obj! { "type" => "vertical", "target" => target.0.to_string(), "ports" => i64::from(*ports) }));
                }
            }
        }
        if is_new && config.severity(Kind::Flood).is_some() {
            let (total, _) = watch.flood.add(1, seconds(Kind::Flood, "window"), now);
            if watch.flood.passes(total, config.value(Kind::Flood, "new_flows")) {
                pending.push((Kind::Flood, obj! { "newConnections" => total as i64, "window" => seconds(Kind::Flood, "window").as_secs() as i64 }));
            }
        }
        if opens && info.protocol == TCP && config.severity(Kind::Beaconing).is_some() {
            beacon(config, watch, target, now, pending);
        }
    }
    if info.protocol == UDP && ports.is_some_and(|(_, port)| port == 53) && config.severity(Kind::DnsTunnel).is_some() {
        if let Some(name) = info.transport.and_then(|at| data.get(at + 8..info.end)).filter(|dns| dns.len() > 12 && dns[2] & 0x80 == 0).and_then(|dns| read_name(dns, 12)) {
            dns_question(config, watch, &name.0, now, pending);
        }
    }
}

fn beacon(config: &Config, watch: &mut Watch, target: (IpAddr, u16), now: Instant, pending: &mut Vec<Pending>) {
    let events = config.value(Kind::Beaconing, "events") as usize;
    let beacons = watch.beacons.get_or_insert_with(|| Bounded::new(MAX_BEACONS));
    let times = beacons.entry(target);
    times.push_back(now);
    while times.len() > events {
        times.pop_front();
    }
    if times.len() < events {
        return;
    }
    let gaps: Vec<f64> = times.iter().zip(times.iter().skip(1)).map(|(a, b)| (*b - *a).as_secs_f64()).collect();
    let mean = gaps.iter().sum::<f64>() / gaps.len() as f64;
    let spread = (gaps.iter().map(|gap| (gap - mean).powi(2)).sum::<f64>() / gaps.len() as f64).sqrt();
    let (least, most) = (config.value(Kind::Beaconing, "min_interval"), config.value(Kind::Beaconing, "max_interval"));
    if (least..=most).contains(&mean) && spread <= config.value(Kind::Beaconing, "jitter") * mean {
        times.clear();
        let details = obj! { "target" => target.0.to_string(), "port" => i64::from(target.1), "intervalSeconds" => mean.round() as i64, "connections" => events as i64 };
        pending.push((Kind::Beaconing, details));
    }
}

fn dns_question(config: &Config, watch: &mut Watch, name: &str, now: Instant, pending: &mut Vec<Pending>) {
    let window = Duration::from_secs_f64(config.value(Kind::DnsTunnel, "window"));
    let dns = &mut watch.dns;
    if dns.start.is_none_or(|start| now - start >= window) {
        *dns = Dns { start: Some(now), ..Dns::default() };
    }
    if dns.alerted {
        return;
    }
    let base = base(name);
    let longest = name.split('.').map(str::len).max().unwrap_or(0);
    if longest as f64 >= config.value(Kind::DnsTunnel, "label_length") {
        dns.long += 1;
    }
    let subdomains = config.value(Kind::DnsTunnel, "subdomains");
    let mut many = None;
    if name != base && (dns.names.len() < MAX_BASES || dns.names.contains_key(base)) {
        let names = dns.names.entry(base.to_string()).or_default();
        if (names.len() as f64) <= subdomains {
            names.insert(digest(name));
        }
        if names.len() as f64 > subdomains {
            many = Some(names.len());
        }
    }
    let long = dns.long as f64 >= config.value(Kind::DnsTunnel, "long_queries");
    if long || many.is_some() {
        dns.alerted = true;
        let mut details = obj! { "longQueries" => dns.long as i64, "distinctNames" => many.unwrap_or(0) as i64, "window" => window.as_secs() as i64 };
        if config.record_names {
            details.set("domain", base);
        }
        pending.push((Kind::DnsTunnel, details));
    }
}

fn observe_inbound(config: &Config, watch: &mut Watch, data: &[u8], info: &Packet, ports: Option<(u16, u16)>, now: Instant, pending: &mut Vec<Pending>) {
    let Some(at) = info.transport else { return };
    let answered = match (info.protocol, ports) {
        (TCP, Some((port, _))) => data.get(at + 13).filter(|flags| *flags & 0x12 == 0x12).map(|_| (info.src, port)),
        (UDP, Some((port, _))) => Some((info.src, port)),
        (ICMP, _) if data.get(at) == Some(&0) => Some((info.src, 0)),
        (ICMP6, _) if data.get(at) == Some(&129) => Some((info.src, 0)),
        _ => None,
    };
    if let Some(target) = answered {
        if let Some(seen) = watch.scan.attempts.get_mut(&target) {
            *seen = true;
        }
    }
    if info.protocol == UDP && ports.is_some_and(|(port, _)| port == 53) && config.severity(Kind::DnsFailures).is_some() {
        let is_nxdomain = data.get(at + 8..info.end).is_some_and(|dns| dns.len() >= 12 && dns[2] & 0x80 != 0 && dns[3] & 0x0f == 3);
        if is_nxdomain {
            let window = Duration::from_secs_f64(config.value(Kind::DnsFailures, "window"));
            let (total, _) = watch.nxdomain.add(1, window, now);
            if watch.nxdomain.passes(total, config.value(Kind::DnsFailures, "nxdomain")) {
                pending.push((Kind::DnsFailures, obj! { "nxdomain" => total as i64, "window" => window.as_secs() as i64 }));
            }
        }
    }
}

/// The latest alerts on disk, newest first.
pub fn recent_alerts(limit: usize) -> Vec<Json> {
    let path = alerts_path();
    let mut rows = Vec::new();
    for path in [PathBuf::from(format!("{}.1", path.display())), path] {
        let Ok(content) = crate::events::tail(&path, 1 << 20) else { continue };
        rows.extend(content.lines().filter_map(|line| Json::parse(line).ok()).filter(|row| !text(row, "kind").is_empty()));
    }
    rows.reverse();
    rows.truncate(limit);
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::packet::tests::build;
    use crate::packet;
    use crate::testkit::Sandbox;

    fn config(text: &str) -> Config {
        Config::compile(&Json::parse(text).unwrap()).unwrap()
    }

    fn guard(text: &str) -> Guard {
        let mut guard = Guard::new();
        guard.configure(config(text));
        guard.set_addresses(HashSet::from(["192.168.1.5".parse().unwrap()]), vec!["10.77.0.1".parse().unwrap()]);
        guard
    }

    fn send(guard: &mut Guard, peer: &str, raw: &[u8], now: Instant) -> Option<&'static str> {
        let info = packet::parse(raw).unwrap();
        guard.outbound(peer, raw, &info, packet::ports(raw, &info), now)
    }

    fn receive(guard: &mut Guard, peer: &str, raw: &[u8], now: Instant) -> bool {
        let info = packet::parse(raw).unwrap();
        guard.inbound(peer, raw, &info, packet::ports(raw, &info), now)
    }

    fn syn(src: &str, dst: &str, sport: u16, dport: u16) -> Vec<u8> {
        let mut packet = build(src, dst, TCP, sport, dport);
        packet[33] = 0x02;
        packet
    }

    fn kinds(guard: &Guard) -> Vec<String> {
        guard.alerts.iter().map(|alert| text(alert, "kind").to_string()).collect()
    }

    #[test]
    fn rate_limits_drop_over_the_rate_and_recover() {
        let _sandbox = Sandbox::new();
        let mut guard = guard(r#"{"rate_limits": [{"id": "slow", "peers": ["phone"], "packets_per_second": 10, "burst": 1}]}"#);
        let now = Instant::now();
        let packet = build("10.77.0.2", "8.8.8.8", UDP, 4000, 443);
        assert_eq!((0..30).filter(|_| send(&mut guard, "phone", &packet, now).is_none()).count(), 10);
        assert!(send(&mut guard, "laptop", &packet, now).is_none(), "another device has no limit");
        assert!(send(&mut guard, "phone", &packet, now + Duration::from_secs(1)).is_none());
        // SSH and DNS of the server are never limited.
        assert!(send(&mut guard, "phone", &build("10.77.0.2", "192.168.1.5", TCP, 4000, 22), now).is_none());
        assert!(send(&mut guard, "phone", &build("10.77.0.2", "10.77.0.1", UDP, 4000, 53), now).is_none());
        guard.tick(now, &["phone".into()]);
        assert_eq!(kinds(&guard), ["rate_limit"]);
        assert_eq!(guard.dropped.get("rate-limit"), Some(&20));
    }

    #[test]
    fn quarantine_keeps_only_protected_destinations_and_ends() {
        let _sandbox = Sandbox::new();
        let mut guard = guard(r#"{"protected": [{"dst": ["192.168.1.0/24"], "proto": ["tcp"], "ports": [[8443, 8443]]}]}"#);
        let now = Instant::now();
        guard.hold("phone", Response::Quarantine, 60, "test", "operator");
        assert_eq!(send(&mut guard, "phone", &build("10.77.0.2", "8.8.8.8", TCP, 4000, 443), now), Some("quarantined"));
        for (dst, proto, port) in [("192.168.1.5", TCP, 22), ("10.77.0.1", UDP, 53), ("192.168.1.9", TCP, 8443)] {
            assert!(send(&mut guard, "phone", &build("10.77.0.2", dst, proto, 4000, port), now).is_none(), "{dst}:{port}");
        }
        assert!(receive(&mut guard, "phone", &build("10.77.0.1", "10.77.0.2", UDP, 53, 4000), now));
        assert!(!receive(&mut guard, "phone", &build("8.8.8.8", "10.77.0.2", TCP, 443, 4000), now));
        assert!(send(&mut guard, "laptop", &build("10.77.0.3", "8.8.8.8", TCP, 4000, 443), now).is_none());
        // A restart keeps it; releasing ends it.
        let mut again = Guard::new();
        assert_eq!(again.hold_of("phone"), Some(Response::Quarantine));
        assert!(again.release("phone") && !Guard::new().holds.contains_key("phone"));
    }

    #[test]
    fn scans_are_detected_and_answered_connections_are_not_a_horizontal_scan() {
        let _sandbox = Sandbox::new();
        let mut guard = guard(r#"{"detection": {"port_scan": {"ports": 20, "hosts": 10, "window": 60}}}"#);
        let now = Instant::now();
        for port in 1..=30 {
            send(&mut guard, "phone", &syn("10.77.0.2", "192.168.1.20", 40000, port), now);
        }
        assert_eq!(kinds(&guard), ["port_scan"]);
        // Many web sites that answer are browsing; many silent hosts on one port are a sweep.
        let mut browsing = self::guard("{}");
        for host in 0..40u8 {
            let target = format!("93.184.{host}.1");
            send(&mut browsing, "laptop", &syn("10.77.0.3", &target, 40000 + u16::from(host), 443), now);
            let mut answer = build(&target, "10.77.0.3", TCP, 443, 40000 + u16::from(host));
            answer[33] = 0x12; // SYN + ACK
            receive(&mut browsing, "laptop", &answer, now);
        }
        browsing.tick(now + Duration::from_secs(61), &["laptop".into()]);
        assert!(kinds(&browsing).is_empty());
        for host in 0..40u8 {
            send(&mut browsing, "laptop", &syn("10.77.0.3", &format!("198.51.{host}.7"), 40000, 445), now + Duration::from_secs(62));
        }
        browsing.tick(now + Duration::from_secs(130), &["laptop".into()]);
        assert_eq!(kinds(&browsing), ["port_scan"]);
        assert_eq!(text(browsing.alerts[0].get("details").unwrap(), "type"), "horizontal");
    }

    #[test]
    fn automatic_responses_respect_exemptions_and_the_peer_limit() {
        let _sandbox = Sandbox::new();
        let rules = r#"{"detection": {"port_scan": {"ports": 5}},
            "response": {"enabled": true, "max_peers": 1, "exempt_peers": ["admin"], "seconds": 60}}"#;
        let mut guard = guard(rules);
        let now = Instant::now();
        let scan = |guard: &mut Guard, peer: &str| {
            for port in 1..=10 {
                send(guard, peer, &syn("10.77.0.2", "192.168.1.20", 40000, port), now);
            }
        };
        scan(&mut guard, "admin");
        scan(&mut guard, "phone");
        scan(&mut guard, "tablet");
        let actions: Vec<&str> = guard.alerts.iter().rev().map(|alert| text(alert, "action")).collect();
        assert_eq!(actions, ["exempt", "quarantine", "limit_reached"]);
        assert_eq!(guard.holds.keys().collect::<Vec<_>>(), ["phone"]);
        // The cooldown keeps one alert per device and kind.
        scan(&mut guard, "tablet");
        assert_eq!((guard.alerts.len(), guard.suppressed), (3, 0));
    }

    #[test]
    fn dns_tunnels_failed_names_and_beacons_are_noticed() {
        let _sandbox = Sandbox::new();
        let mut guard = guard(r#"{"detection": {"dns_tunnel": {"subdomains": 10}, "dns_failures": {"nxdomain": 5},
            "beaconing": {"events": 5, "min_interval": 10}}, "record_names": true}"#);
        let now = Instant::now();
        let query = |name: &str| {
            let message = [&[0u8, 1, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0][..], &crate::tunnel::dns::encode_name(name), &[0, 16, 0, 1]].concat();
            crate::packet::tests::build_udp("10.77.0.2", "1.1.1.1", 5000, 53, &message)
        };
        for n in 0..20 {
            send(&mut guard, "phone", &query(&format!("c{n}x9.exfil.example")), now);
        }
        assert_eq!(text(guard.alerts[0].get("details").unwrap(), "domain"), "exfil.example");
        let nxdomain = crate::packet::tests::build_udp("1.1.1.1", "10.77.0.2", 53, 5000, &[0, 1, 0x81, 0x83, 0, 1, 0, 0, 0, 0, 0, 0]);
        for _ in 0..6 {
            receive(&mut guard, "phone", &nxdomain, now);
        }
        for n in 0..5u64 {
            send(&mut guard, "phone", &syn("10.77.0.2", "203.0.113.9", 40000 + n as u16, 8443), now + Duration::from_secs(60 * n));
        }
        assert_eq!(kinds(&guard), ["beaconing", "dns_failures", "dns_tunnel"]);
        assert_eq!(base("a.b.example.co.uk"), "example.co.uk");
        assert_eq!(base("x.y.example.com"), "example.com");
        assert_eq!(base("example.com"), "example.com");
    }

    #[test]
    fn failed_handshakes_ban_unknown_sources_only() {
        let _sandbox = Sandbox::new();
        let rules = r#"{"detection": {"handshake_failures": {"per_minute": 5}}, "response": {"enabled": true, "ban_handshakes": true}}"#;
        let mut guard = guard(rules);
        let now = Instant::now();
        let (stranger, device, roamed): (IpAddr, IpAddr, IpAddr) =
            ("203.0.113.1".parse().unwrap(), "198.51.100.1".parse().unwrap(), "198.51.100.2".parse().unwrap());
        guard.authenticated(roamed); // a device was there earlier today: forged failures must not lock it out
        for _ in 0..10 {
            guard.handshake_failed(stranger, false, now);
            guard.handshake_failed(device, true, now);
            guard.handshake_failed(roamed, false, now);
        }
        assert!(guard.is_banned(stranger) && !guard.is_banned(device) && !guard.is_banned(roamed));
        let mut off = self::guard(r#"{"detection": {"handshake_failures": {"per_minute": 5}}, "response": {"enabled": true}}"#);
        let other: IpAddr = "203.0.113.2".parse().unwrap();
        (0..10).for_each(|_| off.handshake_failed(other, false, now));
        assert!(!off.is_banned(other), "bans are off by default");
        assert_eq!(kinds(&guard), ["handshake_failures"]);
        guard.command(&obj! { "action" => "unban", "ip" => "203.0.113.1" }, |_| true).unwrap();
        assert!(!guard.is_banned(stranger));
        assert!(guard.command(&obj! { "action" => "quarantine", "peer" => "ghost" }, |_| false).is_err());
    }
}

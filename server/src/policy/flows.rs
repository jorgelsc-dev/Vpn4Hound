//! Applies the policy to the packets: remembers each connection, reads its start when a rule needs it, and keeps the
//! limits, the counters and the latest blocks.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::net::IpAddr;
use std::sync::Arc;
use std::time::Instant;

use wsbuilder::{obj, Json};

use super::names::{self, Kind, Pieces, Reader, Seen};
use super::{replies, Action, Facts, Outcome, Policy, Rule, MAX_PAYLOAD};
use crate::files::{flag, int, text, unix_now};
use crate::packet::{self, Packet, ICMP, ICMP6, TCP, UDP};
use crate::security::{Bucket, Severity};

pub(super) const FLOW_TABLE: usize = 65536;
/// Bytes that one device may keep the server reading, in connections whose name is not complete yet.
const MAX_READING: usize = 4 << 20;
/// Bytes of one connection that are read after a lost packet, while it is sent again.
const AHEAD: usize = 256 << 10;
const MAX_BUCKETS: usize = 20_000;
/// Latest blocks that are kept to show them.
const RECENT: usize = 200;
/// DNS records that carry keys to hide names (SVCB and HTTPS).
const SERVICE_RECORDS: [u16; 2] = [64, 65];
const NXDOMAIN: u8 = 3;

/// A rule that asked for an alert.
#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    pub rule: Arc<str>,
    pub severity: Severity,
    pub details: Json,
}

/// What to do with a packet.
#[derive(Debug, Clone, PartialEq)]
pub struct Verdict {
    pub allowed: bool,
    /// The rule that decided, `default`, `existing-flow` or why it was not clear.
    pub reason: Arc<str>,
    /// Not a refusal that says something of the device: over the rate of a rule, or a question answered without records.
    pub is_quiet: bool,
    /// Answers of a refusal: for the device and for the far side.
    pub to_device: Option<Vec<u8>>,
    pub to_far: Option<Vec<u8>>,
    pub found: Vec<Found>,
}

impl Verdict {
    fn new(allowed: bool, reason: Arc<str>) -> Verdict {
        Verdict { allowed, reason, is_quiet: false, to_device: None, to_far: None, found: vec![] }
    }
}

/// A connection: the device, the protocol, the far side and the ports of the device and of the far side.
type Key = (Arc<str>, u8, IpAddr, Option<(u16, u16)>);

struct Flow {
    /// The policy that decided it.
    generation: u64,
    allowed: bool,
    /// Nothing else has to be known to decide it.
    is_settled: bool,
    /// It was open before the rules that would refuse it.
    is_spared: bool,
    /// Others opened it to the device.
    is_inbound: bool,
    /// Allowed by a rule that ends connections when it stops applying.
    must_end: bool,
    reason: Arc<str>,
    is_rejected: bool,
    limits: Vec<usize>,
    /// Rules that were already told about it.
    told: Vec<Arc<str>>,
    reader: Option<Box<Reader>>,
    seen: Option<Seen>,
    /// The first bytes, for `payload_regex`.
    payload: Option<Box<Pieces>>,
    /// The sequence number of the first byte of the device, over TCP.
    first: Option<u32>,
    stamp: u64,
}

impl Flow {
    fn new() -> Flow {
        Flow {
            generation: 0, allowed: false, is_settled: false, is_spared: false, is_inbound: false, must_end: false, reason: "default".into(), is_rejected: false, limits: vec![],
            told: vec![], reader: None, seen: None, payload: None, first: None, stamp: 0,
        }
    }

    fn held(&self) -> usize {
        self.reader.as_ref().map_or(0, |reader| reader.held()) + self.payload.as_ref().map_or(0, |payload| payload.held())
    }
}

#[derive(Default)]
struct Buckets {
    packets: Bucket,
    upload: Bucket,
    download: Bucket,
    flows: Bucket,
}

struct Blocked {
    time: f64,
    peer: Arc<str>,
    rule: Arc<str>,
    is_inbound: bool,
    protocol: u8,
    far: IpAddr,
    port: Option<u16>,
    name: String,
    count: u64,
}

/// What a packet of the transport says, without trusting its lengths.
fn segment<'a>(raw: &'a [u8], info: &Packet) -> Option<(&'a [u8], &'a [u8])> {
    let header = raw.get(info.transport?..info.end)?;
    let size = if info.protocol == TCP { usize::from(header.get(12)? >> 4) * 4 } else { 8 };
    Some((header, header.get(size..).unwrap_or(&[])))
}

fn sequence_of(header: &[u8]) -> u32 {
    header.get(4..8).map_or(0, |bytes| u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

fn protocol_name(protocol: u8) -> String {
    [(TCP, "tcp"), (UDP, "udp"), (ICMP, "icmp"), (ICMP6, "icmpv6")].iter().find(|(number, _)| *number == protocol).map_or_else(|| protocol.to_string(), |(_, name)| (*name).into())
}

/// Holds the active policy, its counters and the connections.
#[derive(Default)]
pub struct Enforcer {
    pub policy: Policy,
    pub error: Option<String>,
    /// Packets that each rule decided, and when the last one was.
    counters: BTreeMap<Arc<str>, (i64, f64)>,
    flows: HashMap<Key, Flow>,
    /// The order of use, for eviction.
    recent: VecDeque<(Key, u64)>,
    clock: u64,
    generation: u64,
    /// By the place of the rule and the device, empty if all share it.
    buckets: HashMap<(usize, Arc<str>), Buckets>,
    /// Bytes that the connections of each device hold.
    reading: HashMap<Arc<str>, usize>,
    blocked: VecDeque<Blocked>,
    names: HashMap<String, Arc<str>>,
    /// Addresses of the server in the VPN and the name of its panel.
    servers: Vec<IpAddr>,
    panel: String,
    time: f64,
}

impl Enforcer {
    #[cfg(test)]
    pub fn decide(&mut self, peer: &str, raw: &[u8]) -> (bool, String) {
        let verdict = self.outbound(peer, raw, Instant::now());
        (verdict.allowed, verdict.reason.to_string())
    }

    #[cfg(test)]
    pub fn sizes(&self) -> (usize, usize) {
        (self.flows.len(), self.recent.len())
    }

    pub fn swap(&mut self, policy: Policy) {
        self.policy = policy;
        self.error = None;
        self.generation += 1;
        self.counters.clear();
        self.buckets.clear();
    }

    pub fn set_servers(&mut self, servers: Vec<IpAddr>, panel: String) {
        (self.servers, self.panel) = (servers, panel);
    }

    /// The round of the server: schedules and ends of rules.
    pub fn tick(&mut self, now: f64) {
        self.time = now;
        if self.policy.follow_clock(now) {
            self.generation += 1;
        }
        if self.buckets.len() > MAX_BUCKETS {
            self.buckets.clear();
        }
    }

    fn peer(&mut self, name: &str) -> Arc<str> {
        if let Some(found) = self.names.get(name) {
            return found.clone();
        }
        if self.names.len() > 4096 {
            self.names.clear();
        }
        let shared: Arc<str> = name.into();
        self.names.insert(name.into(), shared.clone());
        shared
    }

    fn count(&mut self, reason: &Arc<str>) {
        let entry = self.counters.entry(reason.clone()).or_default();
        *entry = (entry.0 + 1, self.time);
    }

    /// Takes a connection out of the table.
    fn take(&mut self, key: &Key) -> Option<Flow> {
        let flow = self.flows.remove(key)?;
        self.release(&key.0, flow.held());
        Some(flow)
    }

    fn release(&mut self, peer: &Arc<str>, held: usize) {
        if let Some(total) = self.reading.get_mut(peer).filter(|_| held > 0) {
            *total = total.saturating_sub(held);
        }
    }

    fn keep(&mut self, key: Key, mut flow: Flow) {
        self.clock += 1;
        flow.stamp = self.clock;
        let held = flow.held();
        if held > 0 {
            *self.reading.entry(key.0.clone()).or_default() += held;
        }
        self.recent.push_back((key.clone(), self.clock));
        self.flows.insert(key, flow);
        // Entries whose stamp is no longer current were used again later (or forgotten): skip them.
        while self.flows.len() > FLOW_TABLE || self.recent.len() > 4 * FLOW_TABLE {
            let Some((old, stamp)) = self.recent.pop_front() else { break };
            if self.flows.get(&old).is_some_and(|flow| flow.stamp == stamp) {
                self.take(&old);
            }
        }
    }

    /// Whether the rates of `limits` let a packet of `size` bytes go on.
    fn has_room(&mut self, peer: &Arc<str>, limits: &[usize], size: usize, is_upload: bool, now: Instant) -> Result<(), usize> {
        for &at in limits {
            let Some(limit) = self.policy.rules.get(at).map(|rule| rule.limit) else { continue };
            let owner = if limit.shared { "".into() } else { peer.clone() };
            let buckets = self.buckets.entry((at, owner)).or_default();
            let (bytes, rate) = if is_upload { (&mut buckets.upload, limit.upload) } else { (&mut buckets.download, limit.download) };
            if !bytes.take(size as f64, rate, limit.burst, now) || !buckets.packets.take(1.0, limit.packets, limit.burst, now) {
                return Err(at);
            }
        }
        Ok(())
    }

    fn limited(&mut self, at: usize) -> Verdict {
        let reason: Arc<str> = format!("{}:over-limit", self.policy.rules[at].id).into();
        self.count(&reason);
        Verdict { is_quiet: true, ..Verdict::new(false, reason) }
    }

    /// Remembers a block and prepares the alerts of the rules, once for each connection.
    fn tell(&mut self, told: &mut Vec<Arc<str>>, facts: &Facts, outcome: &Outcome, blocked_by: Option<&Arc<str>>) -> Vec<Found> {
        let (Some(far), peer) = (facts.ip, self.peer(facts.peer)) else { return vec![] };
        let shown = facts.seen.map_or("", |seen| if seen.url.is_empty() { seen.name.as_deref().unwrap_or("") } else { &seen.url });
        let shown: String = shown.chars().filter(|c| !c.is_control()).take(300).collect();
        if let Some(rule) = blocked_by.filter(|rule| !told.contains(rule)) {
            let (time, is_inbound, protocol, port) = (self.time, facts.inbound, facts.proto, facts.port);
            self.remember(Blocked { time, peer, rule: rule.clone(), is_inbound, protocol, far, port, name: shown.clone(), count: 1 });
        }
        let mut found = Vec::new();
        let decided = outcome.rule.filter(|_| blocked_by.is_none_or(|rule| outcome.rule.is_some_and(|at| self.policy.rules[at].id == *rule)));
        for &at in outcome.watches.iter().chain(&outcome.limits).chain(&decided) {
            let rule = &self.policy.rules[at];
            let severity = rule.alert.or((rule.action == Action::Watch).then_some(Severity::Low));
            let Some(severity) = severity.filter(|_| !told.contains(&rule.id)) else { continue };
            told.push(rule.id.clone());
            let details = obj! {
                "rule" => &*rule.id, "action" => rule.action.name(), "direction" => if facts.inbound { "in" } else { "out" }, "protocol" => protocol_name(facts.proto),
                "address" => far.to_string(), "port" => facts.port.map_or(Json::Null, |port| Json::Int(port.into())), "name" => shown.as_str(),
            };
            found.push(Found { rule: rule.id.clone(), severity, details });
        }
        if let Some(rule) = blocked_by.filter(|rule| !told.contains(rule)) {
            told.push(rule.clone());
        }
        found
    }

    /// Judges a DNS question by its name. It is not a connection: each one counts.
    fn question(&mut self, raw: &[u8], info: &Packet, ports: (u16, u16), facts: Facts, now: Instant) -> Option<Verdict> {
        let (_, message) = segment(raw, info)?;
        let parsed = names::question(message);
        let kind = parsed.as_ref().map_or(0, |(_, kind)| *kind);
        let seen = parsed.map_or_else(|| Seen { unreadable: true, ..Seen::default() }, |(name, _)| names::of_question(name));
        let facts = Facts { seen: Some(&seen), is_over: true, ..facts };
        let outcome = self.policy.evaluate(&facts);
        let evasion = self.policy.evasion(&facts, outcome.rule, false).filter(|_| outcome.allowed);
        let allowed = outcome.allowed && evasion.is_none();
        let reason = evasion.map_or_else(|| self.policy.reason(outcome.rule), Arc::from);
        self.count(&reason);
        let mut verdict = Verdict::new(allowed, reason.clone());
        verdict.found = self.tell(&mut vec![], &facts, &outcome, (!allowed).then_some(&reason));
        if !allowed {
            verdict.to_device = replies::dns(raw, info, ports, NXDOMAIN);
        } else if self.policy.strict && SERVICE_RECORDS.contains(&kind) && seen.name.as_deref() != Some(self.panel.as_str()) {
            // No records: the browser asks for the addresses and says the name in the clear.
            verdict = Verdict { to_device: replies::dns(raw, info, ports, 0), ..Verdict::new(false, "strict:service-records".into()) };
            verdict.is_quiet = true;
        } else {
            let peer = self.peer(facts.peer);
            if let Err(at) = self.has_room(&peer, &outcome.limits, raw.len(), true, now) {
                return Some(Verdict { found: verdict.found, ..self.limited(at) });
            }
            // So that its answer is not taken for something that others start.
            let key: Key = (peer, UDP, info.dst, Some(ports));
            self.take(&key);
            let flow = Flow { generation: self.generation, allowed: true, is_settled: true, reason, limits: outcome.limits, ..Flow::new() };
            self.keep(key, flow);
        }
        Some(verdict)
    }

    /// Reads a packet of the device into its connection. Returns the HTTP requests in it, and whether something new is
    /// known; `None` if it has to be sent again.
    fn read(&mut self, flow: &mut Flow, header: &[u8], data: &[u8], protocol: u8, port: u16, held: usize) -> Option<(Vec<Seen>, bool)> {
        let sequence = sequence_of(header);
        // Half of what a device may hold stays for the starts of connections. Each byte takes two.
        let ahead = ((MAX_READING / 2).saturating_sub(held) / 4).min(AHEAD);
        let (mut requests, mut is_new) = (vec![], false);
        if data.is_empty() {
            return Some((requests, is_new));
        }
        if self.policy.reads_payload {
            let payload = flow.payload.get_or_insert_with(|| Box::new(Pieces::new(MAX_PAYLOAD)));
            if !payload.is_full() {
                // In their place, or a pattern sent out of order would not be seen.
                let at = if protocol == TCP { sequence.wrapping_sub(*flow.first.get_or_insert(sequence)) as usize } else { payload.start().len() };
                if at < MAX_PAYLOAD {
                    payload.add(at, data);
                    is_new = true;
                }
            }
        }
        if !self.policy.reads_names {
            return Some((requests, is_new));
        }
        // Another QUIC connection may start between the same ports.
        if protocol == UDP && flow.seen.is_some() && data.len() >= 1200 && data[0] & 0xf0 == 0xc0 {
            let mut reader = Reader::default();
            let seen = reader.udp(data, port);
            if reader.has_keys() {
                (flow.reader, flow.seen, flow.is_settled) = (Some(Box::new(reader)), seen, false);
                return Some((requests, true));
            }
        }
        match &flow.seen {
            None => {
                let reader = flow.reader.get_or_insert_default();
                let seen = if protocol == TCP { reader.tcp(sequence, data, port) } else { reader.udp(data, port) };
                if let Some(seen) = seen {
                    match seen.kind {
                        Kind::Http => requests = reader.next_requests(sequence, &[], ahead)?,
                        Kind::Dns => requests = reader.next_questions(sequence, &[], ahead)?,
                        _ => flow.reader = None,
                    }
                    is_new = true;
                    flow.seen = Some(seen.clone());
                    requests.insert(0, seen);
                }
            }
            Some(seen) if matches!(seen.kind, Kind::Http | Kind::Dns) => {
                if let Some(reader) = &mut flow.reader {
                    requests = if seen.kind == Kind::Http { reader.next_requests(sequence, data, ahead)? } else { reader.next_questions(sequence, data, ahead)? };
                    is_new |= !requests.is_empty();
                }
            }
            Some(_) => {}
        }
        Some((requests, is_new))
    }

    /// A packet from a device.
    pub fn outbound(&mut self, peer: &str, raw: &[u8], now: Instant) -> Verdict {
        let Some(info) = packet::parse(raw) else {
            let reason: Arc<str> = "malformed".into();
            self.count(&reason);
            let allowed = self.policy.allow_by_default && !self.policy.rules.iter().any(|rule| rule.action.blocks());
            return Verdict::new(allowed, reason);
        };
        let ports = packet::ports(raw, &info);
        let port = ports.map(|ports| ports.1);
        let facts = Facts { peer, inbound: false, proto: info.protocol, ip: Some(info.dst), port, seen: None, payload: "", is_over: false };
        if let Some(ports) = ports.filter(|ports| self.policy.reads_names && info.protocol == UDP && ports.1 == 53) {
            if let Some(verdict) = self.question(raw, &info, ports, facts, now) {
                return verdict;
            }
        }
        let peer_id = self.peer(peer);
        let key: Key = (peer_id.clone(), info.protocol, info.dst, ports);
        let (header, data) = segment(raw, &info).unwrap_or((&[], &[]));
        let is_opening = info.protocol == TCP && header.get(13).is_some_and(|flags| flags & 0x12 == 0x02);
        // A server may take the contents of a start or wait for others, so there is no telling which ones it reads. Systems
        // try again without them.
        if is_opening && !data.is_empty() && (self.policy.reads_names || self.policy.reads_payload) {
            let reason: Arc<str> = "start-with-contents".into();
            self.count(&reason);
            return Verdict { is_quiet: true, ..Verdict::new(false, reason) };
        }
        let old = self.take(&key).filter(|_| !is_opening);
        let is_old = old.is_some();
        let mut flow = old.unwrap_or_else(Flow::new);
        if is_opening {
            let sequence = sequence_of(header);
            flow.first = Some(sequence.wrapping_add(1));
            flow.reader = self.policy.reads_names.then(|| Box::new(Reader::from_syn(sequence)));
        }
        if flow.is_inbound && flow.allowed {
            if flow.generation != self.generation {
                flow.generation = self.generation;
                let none = Seen::default();
                let outcome = self.policy.evaluate(&Facts { inbound: true, port: ports.map(|ports| ports.0), seen: Some(&none), is_over: true, ..facts });
                let ends = |at: usize| self.policy.rules[at].terminate;
                if !outcome.allowed && (flow.must_end || outcome.rule.is_some_and(ends)) {
                    (flow.allowed, flow.is_inbound, flow.reason) = (false, false, self.policy.reason(outcome.rule));
                    let reason = flow.reason.clone();
                    self.count(&reason);
                    self.keep(key, flow);
                    return Verdict::new(false, reason);
                }
            }
            let reason: Arc<str> = "reply".into();
            self.count(&reason);
            self.keep(key, flow);
            return Verdict::new(true, reason);
        }
        // Refused ones are not worth more work.
        let is_refused = is_old && !flow.allowed && flow.is_settled && flow.generation == self.generation;
        let is_reading = port.is_some() && !(is_refused && info.protocol == TCP) && (self.policy.reads_names || self.policy.reads_payload);
        let held = self.reading.get(&peer_id).copied().unwrap_or(0);
        let (requests, is_new) = match if is_reading { self.read(&mut flow, header, data, info.protocol, port.unwrap_or(0), held) } else { Some((vec![], false)) } {
            Some(found) => found,
            None => {
                self.keep(key, flow);
                return Verdict { is_quiet: true, ..Verdict::new(false, "out-of-order".into()) };
            }
        };
        if held + flow.held() > MAX_READING && flow.held() > 0 {
            // It stays refused: forgotten, its next part would pass for a start.
            let reason: Arc<str> = "too-much-unread".into();
            self.count(&reason);
            (flow.allowed, flow.is_settled, flow.generation, flow.reason) = (false, true, self.generation, reason.clone());
            (flow.reader, flow.payload) = (None, None);
            self.keep(key, flow);
            return Verdict::new(false, reason);
        }
        let mut found = Vec::new();
        if !is_old || is_new || flow.generation != self.generation {
            found = self.judge(&mut flow, &requests, facts, is_new);
            if flow.allowed {
                let new: Vec<usize> = flow.limits.iter().copied().filter(|at| self.policy.rules[*at].limit.flows > 0.0).collect();
                // The connection counts once, when the rule first applies to it.
                let over = new.into_iter().find(|&at| {
                    let (limit, id) = (self.policy.rules[at].limit, self.policy.rules[at].id.clone());
                    let mark: Arc<str> = format!("{id}#").into();
                    if flow.told.contains(&mark) {
                        return false;
                    }
                    let owner = if limit.shared { "".into() } else { peer_id.clone() };
                    // One that was open before the rule is not new.
                    let is_known = is_old && !is_new;
                    let has_room = is_known || self.buckets.entry((at, owner)).or_default().flows.take(1.0, limit.flows, limit.burst, now);
                    if has_room {
                        flow.told.push(mark);
                    }
                    !has_room
                });
                if let Some(at) = over {
                    // Forgotten, so the next try counts as new.
                    return Verdict { found, ..self.limited(at) };
                }
            }
        }
        let (allowed, reason) = (flow.allowed, flow.reason.clone());
        if allowed && !flow.limits.is_empty() {
            if let Err(at) = self.has_room(&peer_id, &flow.limits, raw.len(), true, now) {
                self.keep(key, flow);
                return Verdict { found, ..self.limited(at) };
            }
        }
        self.count(&reason);
        let mut verdict = Verdict { found, ..Verdict::new(allowed, reason) };
        if !allowed && flow.is_rejected {
            (verdict.to_device, verdict.to_far) = replies::refuse(raw, &info, ports);
        }
        self.keep(key, flow);
        verdict
    }

    /// Decides a connection with what is known of it.
    fn judge(&mut self, flow: &mut Flow, requests: &[Seen], facts: Facts, is_new: bool) -> Vec<Found> {
        let payload = flow.payload.as_ref().map(|payload| String::from_utf8_lossy(payload.start()).into_owned()).unwrap_or_default();
        let is_over = flow.payload.as_ref().is_some_and(|payload| payload.is_full()) || !matches!(facts.proto, TCP | UDP);
        let none = Seen::default();
        // Only connections with ports have a name to wait for.
        let known = if matches!(facts.proto, TCP | UDP) { flow.seen.clone() } else { Some(none) };
        let all: Vec<Option<&Seen>> = if requests.is_empty() { vec![known.as_ref()] } else { requests.iter().map(Some).collect() };
        let is_ours = facts.ip.is_some_and(|ip| self.servers.contains(&ip));
        let mut found = Vec::new();
        flow.is_spared |= flow.allowed && flow.is_settled && flow.generation != self.generation;
        for seen in all {
            let facts = Facts { seen, payload: &payload, is_over, ..facts };
            let outcome = self.policy.evaluate(&facts);
            let evasion = self.policy.evasion(&facts, outcome.rule, is_ours).filter(|_| outcome.allowed);
            let mut allowed = outcome.allowed && evasion.is_none();
            let mut reason = evasion.map_or_else(|| self.policy.reason(outcome.rule), Arc::from);
            let rule: Option<&Rule> = outcome.rule.map(|at| &self.policy.rules[at]);
            let is_rejected = evasion.is_some() || rule.is_some_and(|rule| rule.action == Action::Reject);
            let ends = rule.is_some_and(|rule| rule.terminate);
            // New rules are for new connections and new requests, unless they say otherwise.
            let is_new = is_new && facts.seen.is_some_and(|seen| seen.name.is_some());
            if !allowed && flow.is_spared && !is_new && !ends && !flow.must_end && evasion.is_none() {
                (allowed, reason) = (true, "existing-flow".into());
            } else {
                flow.must_end = allowed && ends;
            }
            let blocked = reason.clone();
            found.extend(self.tell(&mut flow.told, &facts, &outcome, (!allowed).then_some(&blocked)));
            let is_waiting = allowed && (outcome.is_pending || self.policy.strict && facts.seen.is_none());
            (flow.allowed, flow.reason, flow.is_rejected, flow.limits) = (allowed, reason, is_rejected, outcome.limits);
            flow.is_settled = !is_waiting;
            if !allowed {
                break;
            }
        }
        flow.generation = self.generation;
        found
    }

    /// A packet for a device. Only what others start is judged; the rest is a reply.
    pub fn inbound(&mut self, peer: &str, raw: &[u8], now: Instant) -> Verdict {
        let pass = || Verdict::new(true, "reply".into());
        if !self.policy.guards_inbound && !self.policy.has_limits {
            return pass();
        }
        let Some(info) = packet::parse(raw) else { return pass() };
        // Of the device and of the far side, as in the other direction.
        let ports = packet::ports(raw, &info).map(|(far, own)| (own, far));
        let peer_id = self.peer(peer);
        let key: Key = (peer_id.clone(), info.protocol, info.src, ports);
        let header = segment(raw, &info).map_or(&[][..], |(header, _)| header);
        let known = self.flows.get(&key).filter(|flow| flow.allowed).map(|flow| flow.limits.clone());
        let is_opening = match info.protocol {
            // The rest of a packet in fragments is worth nothing without its first part, which is judged.
            TCP | UDP if ports.is_none() && info.transport.is_none() => false,
            // A first part without flags hides what it does.
            TCP => header.get(13).is_none_or(|flags| flags & 0x12 == 0x02),
            UDP => known.is_none(),
            ICMP => header.first() == Some(&8),
            ICMP6 => header.first() == Some(&128),
            _ => known.is_none(),
        };
        if !is_opening || !self.policy.guards_inbound {
            let limits = known.unwrap_or_default();
            if let Err(at) = self.has_room(&peer_id, &limits, raw.len(), false, now) {
                return self.limited(at);
            }
            return pass();
        }
        let none = Seen::default();
        let facts = Facts { peer, inbound: true, proto: info.protocol, ip: Some(info.src), port: ports.map(|ports| ports.0), seen: Some(&none), payload: "", is_over: true };
        let outcome = self.policy.evaluate(&facts);
        let reason = self.policy.reason(outcome.rule);
        self.count(&reason);
        let mut told = vec![];
        let found = self.tell(&mut told, &facts, &outcome, (!outcome.allowed).then_some(&reason));
        let mut verdict = Verdict { found, ..Verdict::new(outcome.allowed, reason.clone()) };
        if outcome.allowed {
            if matches!(info.protocol, TCP | UDP) {
                self.take(&key);
                let flow = Flow { generation: self.generation, allowed: true, is_settled: true, is_inbound: true, must_end: outcome.rule.is_some_and(|at| self.policy.rules[at].terminate), reason, limits: outcome.limits, told, ..Flow::new() };
                self.keep(key, flow);
            }
        } else if outcome.rule.is_some_and(|at| self.policy.rules[at].action == Action::Reject) {
            // Here the far side is the one that asked.
            (verdict.to_far, verdict.to_device) = replies::refuse(raw, &info, packet::ports(raw, &info));
        }
        verdict
    }

    /// A match of the HTTPS inspection: counts it and returns the alert that its rule asks for.
    pub fn note(&mut self, row: &Json) -> Option<Found> {
        let (peer, id): (_, Arc<str>) = (self.peer(text(row, "peer")), text(row, "rule").into());
        let (far, port): (IpAddr, _) = (text(row, "address").parse().ok()?, u16::try_from(int(row, "port", 0)).ok());
        let (name, is_block) = (text(row, "name"), flag(row, "blocked"));
        self.count(&id);
        if is_block {
            self.remember(Blocked { time: self.time, peer, rule: id.clone(), is_inbound: false, protocol: TCP, far, port, name: name.into(), count: 1 });
        }
        let rule = self.policy.rules.iter().find(|rule| rule.id == id)?;
        let severity = rule.alert.or((rule.action == Action::Watch).then_some(Severity::Low))?;
        let details = obj! { "rule" => &*id, "action" => rule.action.name(), "direction" => "out", "protocol" => "tcp", "address" => far.to_string(), "port" => port.map(i64::from), "name" => name };
        Some(Found { rule: id, severity, details })
    }

    fn remember(&mut self, new: Blocked) {
        let same = |old: &&mut Blocked| (&old.peer, &old.rule, old.far, old.port, old.protocol, &old.name, old.is_inbound) == (&new.peer, &new.rule, new.far, new.port, new.protocol, &new.name, new.is_inbound);
        if let Some(old) = self.blocked.iter_mut().rev().take(20).find(same) {
            (old.count, old.time) = (old.count + 1, new.time);
            return;
        }
        if self.blocked.len() >= RECENT {
            self.blocked.pop_front();
        }
        self.blocked.push_back(new);
    }

    /// The latest blocks, newest first. They have names that devices visit: only who may see traffic gets them.
    pub fn blocked(&self) -> Json {
        let rows = self.blocked.iter().rev().map(|row| {
            obj! {
                "time" => row.time, "peer" => &*row.peer, "rule" => &*row.rule, "direction" => if row.is_inbound { "in" } else { "out" },
                "protocol" => protocol_name(row.protocol), "address" => row.far.to_string(), "port" => row.port.map_or(Json::Null, |port| Json::Int(port.into())),
                "name" => row.name.as_str(), "count" => row.count as i64,
            }
        });
        obj! { "at" => unix_now(), "rows" => rows.collect::<Vec<_>>() }
    }

    pub fn status(&self) -> Json {
        let default = |allow: bool| if allow { "allow" } else { "drop" };
        let decisions = self.counters.iter().map(|(name, (count, _))| (name.to_string(), Json::Int(*count))).collect();
        let last = self.counters.iter().map(|(name, (_, time))| (name.to_string(), Json::Float(*time))).collect();
        let off: Vec<Json> = self.policy.rules.iter().filter(|rule| !rule.holds).map(|rule| Json::from(&*rule.id)).collect();
        obj! {
            "version" => self.policy.version.as_str(), "default" => default(self.policy.allow_by_default), "defaultIn" => default(self.policy.allow_in_by_default),
            "strict" => self.policy.strict, "rules" => self.policy.rules.len() as i64, "tombstones" => self.policy.tombstones.len() as i64,
            "decisions" => Json::Object(decisions), "last" => Json::Object(last), "outOfHours" => off, "flows" => self.flows.len() as i64,
            "error" => self.error.clone().map_or(Json::Null, Json::from),
        }
    }
}

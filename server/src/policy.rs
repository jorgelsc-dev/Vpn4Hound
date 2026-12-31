//! Per-device security policy, evaluated in the data path (peer to network).
//!
//! `policy.json`:
//! ```json
//! {"default": "allow", "groups": {"kids": ["phone"]},
//!  "rules": [{"id": "no-smb", "priority": 100, "action": "drop", "peers": ["@kids", "laptop"],
//!             "dst": ["10.0.0.0/8"], "proto": ["tcp", "udp", "icmp"], "ports": [[445, 445]],
//!             "state": "active", "terminate": false, "reason": "...", "author": "..."}]}
//! ```
//! The highest priority wins; ties go by rule id. A field the packet does not provide (the port of a fragment)
//! matches drop rules and never matches allow rules, so malformed packets cannot slip past a block. New rules
//! apply to new flows; flows already allowed go on unless the rule sets `terminate`. Deleted rules stay as
//! tombstones so their history can still be explained.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::net::IpAddr;

use vpn4hound_common::net::Cidr;
use wsbuilder::crypto::{hex, sha256};
use wsbuilder::{obj, Json};

use crate::files::{int, items, only_fields, text};
use crate::packet::{self, ICMP, ICMP6, TCP, UDP};
use crate::Res;

const MAX_RULES: usize = 1000;
const FLOW_TABLE: usize = 65536;

fn protocol(name: &str) -> Option<u8> {
    Some(match name {
        "tcp" => TCP,
        "udp" => UDP,
        "icmp" => ICMP,
        "icmpv6" => ICMP6,
        _ => return None,
    })
}

struct Rule {
    id: String,
    priority: i64,
    drop: bool,
    peers: Option<HashSet<String>>,
    dst: Option<Vec<Cidr>>,
    proto: Option<Vec<u8>>,
    ports: Option<Vec<(u16, u16)>>,
    terminate: bool,
}

impl Rule {
    fn matches(&self, peer: &str, proto: u8, dst: IpAddr, port: Option<u16>) -> bool {
        self.peers.as_ref().is_none_or(|peers| peers.contains(peer))
            && self.proto.as_ref().is_none_or(|protocols| protocols.contains(&proto))
            && self.dst.as_ref().is_none_or(|networks| networks.iter().any(|net| net.contains(dst)))
            && self.ports.as_ref().is_none_or(|ranges| match port {
                None => self.drop, // unknown: fail closed
                Some(port) => ranges.iter().any(|(low, high)| (*low..=*high).contains(&port)),
            })
    }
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

fn compile_rule(raw: &Json, id: &str, groups: &BTreeMap<String, Vec<String>>) -> Res<Rule> {
    const FIELDS: [&str; 11] =
        ["id", "priority", "action", "peers", "dst", "proto", "ports", "state", "terminate", "reason", "author"];
    if !only_fields(raw, &FIELDS) {
        return Err("unknown field".into());
    }
    let priority = match raw.get("priority") {
        None => 0,
        Some(&Json::Int(value)) if value.abs() <= 1_000_000 => value,
        _ => return Err("priority must be an integer".into()),
    };
    let drop = match text(raw, "action") {
        "allow" => false,
        "drop" => true,
        _ => return Err("action must be allow or drop".into()),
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
    Ok(Rule {
        id: id.to_string(),
        priority,
        drop,
        peers,
        dst: each(list(raw, "dst")?, "dst must be networks without host bits", network)?,
        proto: each(list(raw, "proto")?, "proto must be tcp, udp, icmp or icmpv6", |value| protocol(value.as_str()?))?,
        ports: each(list(raw, "ports")?, "ports are [low, high] pairs within 0-65535", range)?,
        terminate: match raw.get("terminate") {
            None => false,
            Some(value) => value.as_bool().ok_or("terminate must be a boolean")?,
        },
    })
}

pub struct Policy {
    pub version: String,
    allow_by_default: bool,
    rules: Vec<Rule>,
    pub tombstones: Vec<String>,
}

impl Default for Policy {
    fn default() -> Self {
        Policy { version: "none".into(), allow_by_default: true, rules: Vec::new(), tombstones: Vec::new() }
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
        if !only_fields(document, &["default", "groups", "rules"]) {
            return Err("Policy accepts only default, groups and rules.".into());
        }
        let allow_by_default = match document.get("default").map(Json::as_str) {
            None | Some(Some("allow")) => true,
            Some(Some("drop")) => false,
            _ => return Err("default must be allow or drop.".into()),
        };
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
        let version = hex(&sha256(sorted(document).dump().as_bytes()))[..12].to_string();
        Ok(Policy { version, allow_by_default, rules, tombstones })
    }

    /// `(allowed, rule id or "default", terminate)`.
    fn evaluate(&self, peer: &str, proto: u8, dst: IpAddr, port: Option<u16>) -> (bool, &str, bool) {
        match self.rules.iter().find(|rule| rule.matches(peer, proto, dst, port)) {
            Some(rule) => (!rule.drop, &rule.id, rule.terminate),
            None => (self.allow_by_default, "default", false),
        }
    }
}

type Flow = (String, u8, IpAddr, Option<(u16, u16)>);

/// Holds the active policy, its counters and the recently allowed flows.
#[derive(Default)]
pub struct Enforcer {
    pub policy: Policy,
    pub error: Option<String>,
    counters: BTreeMap<String, i64>,
    /// Flow to the stamp of its last use; `recent` keeps the order for eviction.
    flows: HashMap<Flow, u64>,
    recent: VecDeque<(Flow, u64)>,
    clock: u64,
}

impl Enforcer {
    pub fn swap(&mut self, policy: Policy) {
        self.policy = policy;
        self.error = None;
        self.counters.clear();
    }

    fn remember(&mut self, flow: Flow) {
        self.clock += 1;
        self.recent.push_back((flow.clone(), self.clock));
        self.flows.insert(flow, self.clock);
        // Entries whose stamp is no longer current were used again later (or forgotten): skip them.
        while self.flows.len() > FLOW_TABLE || self.recent.len() > 4 * FLOW_TABLE {
            let Some((old, stamp)) = self.recent.pop_front() else { break };
            if self.flows.get(&old) == Some(&stamp) {
                self.flows.remove(&old);
            }
        }
    }

    /// `(allowed, reason)`.
    pub fn decide(&mut self, peer: &str, raw: &[u8]) -> (bool, String) {
        let Some(info) = packet::parse(raw) else {
            *self.counters.entry("malformed".into()).or_default() += 1;
            return (self.policy.allow_by_default && !self.policy.rules.iter().any(|rule| rule.drop), "malformed".into());
        };
        let ports = packet::ports(raw, &info);
        let (allowed, id, terminate) = self.policy.evaluate(peer, info.protocol, info.dst, ports.map(|ports| ports.1));
        let id = id.to_string();
        let flow = (peer.to_string(), info.protocol, info.dst, ports);
        let survives = !allowed && !terminate && self.flows.contains_key(&flow);
        let reason = if survives { "existing-flow".to_string() } else { id };
        *self.counters.entry(reason.clone()).or_default() += 1;
        if allowed || survives {
            self.remember(flow);
        } else {
            self.flows.remove(&flow);
        }
        (allowed || survives, reason)
    }

    pub fn status(&self) -> Json {
        let decisions = self.counters.iter().map(|(name, count)| (name.clone(), Json::Int(*count))).collect();
        obj! {
            "version" => self.policy.version.as_str(), "default" => if self.policy.allow_by_default { "allow" } else { "drop" },
            "rules" => self.policy.rules.len() as i64, "tombstones" => self.policy.tombstones.len() as i64,
            "decisions" => Json::Object(decisions), "error" => self.error.clone().map_or(Json::Null, Json::from),
        }
    }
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
        let (allowed, id, _) = policy.evaluate(peer, proto, dst, port);
        *impact.entry(format!("{}:{id}", if allowed { "allow" } else { "drop" })).or_default() += 1;
    }
    let evaluated: i64 = impact.values().sum();
    let impact = impact.into_iter().map(|(name, count)| (name, Json::Int(count))).collect();
    Ok(obj! { "version" => policy.version, "impact" => Json::Object(impact), "evaluated" => evaluated })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::packet::tests::build;

    fn doc(text: &str) -> Json {
        Json::parse(text).unwrap()
    }

    const DOC: &str = r#"{"default": "allow", "groups": {"kids": ["phone"]}, "rules": [
        {"id": "no-smb", "priority": 100, "action": "drop", "peers": ["@kids"], "proto": ["tcp"], "ports": [[445, 445]]},
        {"id": "lan-ok", "priority": 100, "action": "allow", "peers": ["phone"], "dst": ["192.168.0.0/16"]},
        {"id": "old", "action": "drop", "state": "deleted"}]}"#;

    fn enforcer(text: &str) -> Enforcer {
        Enforcer { policy: Policy::compile(&doc(text)).unwrap(), ..Default::default() }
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
        assert_eq!(enforcer.flows.len(), FLOW_TABLE);
        assert!(enforcer.recent.len() <= 4 * FLOW_TABLE);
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
}

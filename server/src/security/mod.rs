//! `security.json`: rate limits, anomaly detection and automatic responses for the devices of the VPN.
//!
//! ```json
//! {"groups": {"kids": ["phone"]},
//!  "rate_limits": [{"id": "all", "peers": ["*"], "packets_per_second": 5000, "upload_bytes_per_second": 0,
//!                   "download_bytes_per_second": 0, "new_flows_per_second": 200, "burst": 2, "action": "drop"}],
//!  "detection": {"enabled": true, "port_scan": {"ports": 50, "hosts": 30, "window": 60, "severity": "high"}},
//!  "response": {"enabled": false, "min_severity": "high", "action": "quarantine", "seconds": 600, "max_peers": 2,
//!               "exempt_peers": ["admin"], "ban_handshakes": true},
//!  "protected": [{"dst": ["192.168.1.10/32"], "proto": ["tcp"], "ports": [[2222, 2222]]}],
//!  "cooldown": 300, "record_names": false}
//! ```
//!
//! Everything is applied by the packet loop of the server, inside its private network: the routes, firewall and
//! services of the host never change, and the control panel (on the loopback of the host) is out of reach of
//! every rule here. Automatic responses never cut what is protected: SSH and DNS of this server always, and the
//! `protected` destinations. The ACL of each device stays in `policy.json`.

pub mod commands;
mod guard;

use std::collections::{BTreeMap, HashSet};
use std::net::IpAddr;
use std::path::PathBuf;
use std::time::Duration;

use vpn4hound_common::net::Cidr;
use wsbuilder::crypto::{hex, sha256};
use wsbuilder::Json;

use crate::files::{home, items, only_fields, text};
use crate::packet::{ICMP, ICMP6, TCP, UDP};
use crate::Res;

pub use guard::{recent_alerts, Bucket, Guard};

pub fn path() -> PathBuf {
    home().join("security.json")
}

pub fn alerts_path() -> PathBuf {
    crate::files::data_dir().join("security").join("alerts.ndjson")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    Low,
    Medium,
    High,
}

impl Severity {
    pub fn parse(name: &str) -> Option<Severity> {
        [Severity::Low, Severity::Medium, Severity::High].into_iter().find(|severity| severity.name() == name)
    }

    pub fn name(self) -> &'static str {
        ["low", "medium", "high"][self as usize]
    }
}

/// What the detectors look for. The order is that of `DETECTORS`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {
    PortScan,
    Flood,
    Volume,
    DnsTunnel,
    DnsFailures,
    Beaconing,
    HandshakeFailures,
    PolicyDrops,
    Blocklist,
    DnsBypass,
    RateLimit,
    /// An attack string in the traffic of the device (the sniffer).
    Signature,
    /// The device connected to a decoy of the honeypot.
    Honeypot,
    /// A rule of the policy that asks for an alert.
    Rule,
}

impl Kind {
    #[cfg(test)]
    const ALL: [Kind; 14] = [
        Kind::PortScan, Kind::Flood, Kind::Volume, Kind::DnsTunnel, Kind::DnsFailures, Kind::Beaconing, Kind::HandshakeFailures,
        Kind::PolicyDrops, Kind::Blocklist, Kind::DnsBypass, Kind::RateLimit, Kind::Signature, Kind::Honeypot, Kind::Rule,
    ];

    pub fn name(self) -> &'static str {
        DETECTORS[self as usize].0
    }
}

type Setting = (&'static str, f64, f64, f64);

/// Name, default severity and settings (name, default, least, most) of each detector.
const DETECTORS: [(&str, Severity, &[Setting]); 14] = [
    ("port_scan", Severity::High, &[("ports", 50.0, 5.0, 65535.0), ("hosts", 30.0, 5.0, 100_000.0), ("window", 60.0, 5.0, 3600.0)]),
    ("flood", Severity::High, &[("new_flows", 2000.0, 10.0, 10_000_000.0), ("window", 10.0, 1.0, 600.0)]),
    ("volume", Severity::Medium, &[("upload_mb", 2000.0, 1.0, 1_000_000.0), ("spike", 0.0, 0.0, 1000.0), ("window", 60.0, 10.0, 3600.0)]),
    (
        "dns_tunnel",
        Severity::High,
        &[("label_length", 52.0, 20.0, 63.0), ("long_queries", 30.0, 1.0, 1_000_000.0), ("subdomains", 300.0, 10.0, 1_000_000.0), ("window", 60.0, 10.0, 3600.0)],
    ),
    ("dns_failures", Severity::Medium, &[("nxdomain", 150.0, 5.0, 1_000_000.0), ("window", 60.0, 10.0, 3600.0)]),
    (
        "beaconing",
        Severity::Medium,
        &[("events", 8.0, 4.0, 16.0), ("jitter", 0.1, 0.01, 0.5), ("min_interval", 10.0, 1.0, 86400.0), ("max_interval", 3600.0, 1.0, 86400.0)],
    ),
    ("handshake_failures", Severity::Medium, &[("per_minute", 60.0, 5.0, 1_000_000.0)]),
    ("policy_drops", Severity::Low, &[("count", 300.0, 10.0, 10_000_000.0), ("window", 60.0, 10.0, 3600.0)]),
    ("blocklist", Severity::High, &[]),
    ("dns_bypass", Severity::Low, &[]),
    ("rate_limit", Severity::Low, &[]),
    ("signature", Severity::High, &[]),
    ("honeypot", Severity::High, &[]),
    ("rule", Severity::Medium, &[]),
];

/// A detector as configured: `None` when it is off.
#[derive(Clone, Debug, PartialEq)]
struct Detector {
    severity: Option<Severity>,
    values: Vec<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Target {
    dst: Option<Vec<Cidr>>,
    proto: Option<Vec<u8>>,
    ports: Option<Vec<(u16, u16)>>,
}

impl Target {
    fn matches(&self, proto: u8, ip: IpAddr, port: Option<u16>) -> bool {
        self.proto.as_ref().is_none_or(|protocols| protocols.contains(&proto))
            && self.dst.as_ref().is_none_or(|networks| networks.iter().any(|net| net.contains(ip)))
            && self.ports.as_ref().is_none_or(|ranges| port.is_some_and(|port| ranges.iter().any(|(low, high)| (*low..=*high).contains(&port))))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct LimitRule {
    pub id: String,
    peers: Option<HashSet<String>>,
    pub packets: f64,
    pub upload: f64,
    pub download: f64,
    pub flows: f64,
    pub burst: f64,
    /// Only counts and alerts, never drops.
    pub alert_only: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Response {
    Quarantine,
    Throttle,
}

impl Response {
    pub fn name(self) -> &'static str {
        if self == Response::Quarantine { "quarantine" } else { "throttle" }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Responses {
    pub enabled: bool,
    pub min_severity: Severity,
    pub action: Response,
    pub seconds: u64,
    pub throttle_pps: f64,
    pub max_peers: usize,
    pub exempt: HashSet<String>,
    pub ban_handshakes: bool,
}

impl Default for Responses {
    fn default() -> Self {
        Responses {
            enabled: false,
            min_severity: Severity::High,
            action: Response::Quarantine,
            seconds: 600,
            throttle_pps: 50.0,
            max_peers: 2,
            exempt: HashSet::new(),
            ban_handshakes: false,
        }
    }
}

/// A validated `security.json`.
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub version: String,
    pub limits: Vec<LimitRule>,
    detectors: Vec<Detector>,
    pub detection: bool,
    pub response: Responses,
    protected: Vec<Target>,
    pub cooldown: Duration,
    pub record_names: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config::compile(&Json::object()).expect("the defaults are valid")
    }
}

fn is_id(text: &str) -> bool {
    (1..=64).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-'))
}

fn protocol(name: &str) -> Option<u8> {
    Some(match name {
        "tcp" => TCP,
        "udp" => UDP,
        "icmp" => ICMP,
        "icmpv6" => ICMP6,
        _ => return None,
    })
}

fn list<'a>(raw: &'a Json, key: &str) -> Res<Option<&'a [Json]>> {
    match raw.get(key) {
        None | Some(Json::Null) => Ok(None),
        Some(Json::Array(values)) if (1..=256).contains(&values.len()) => Ok(Some(values)),
        Some(_) => Err(format!("{key} must be a non-empty list (max 256)")),
    }
}

fn each<T>(values: Option<&[Json]>, error: &str, convert: impl Fn(&Json) -> Option<T>) -> Res<Option<Vec<T>>> {
    values.map(|values| values.iter().map(convert).collect::<Option<Vec<T>>>().ok_or_else(|| error.to_string())).transpose()
}

fn number(raw: &Json, name: &str, default: f64, least: f64, most: f64) -> Res<f64> {
    match raw.get(name) {
        None => Ok(default),
        Some(value) => value.as_f64().filter(|value| (least..=most).contains(value)).ok_or_else(|| format!("{name} must be a number between {least} and {most}")),
    }
}

fn boolean(raw: &Json, name: &str, default: bool) -> Res<bool> {
    match raw.get(name) {
        None => Ok(default),
        Some(value) => value.as_bool().ok_or_else(|| format!("{name} must be true or false")),
    }
}

fn severity(raw: &Json, default: Severity) -> Res<Severity> {
    match raw.get("severity") {
        None => Ok(default),
        Some(value) => value.as_str().and_then(Severity::parse).ok_or_else(|| "severity must be low, medium or high".into()),
    }
}

fn groups(document: &Json) -> Res<BTreeMap<String, Vec<String>>> {
    let mut groups = BTreeMap::new();
    match document.get("groups") {
        None => {}
        Some(Json::Object(fields)) => {
            for (name, members) in fields {
                let members: Option<Vec<String>> = members.as_array().and_then(|list| list.iter().map(|m| m.as_str().map(String::from)).collect());
                groups.insert(name.clone(), members.filter(|_| is_id(name)).ok_or("groups maps a name to a list of device names.")?);
            }
        }
        Some(_) => return Err("groups maps a name to a list of device names.".into()),
    }
    Ok(groups)
}

/// `None` is every device.
fn peers(raw: &Json, groups: &BTreeMap<String, Vec<String>>) -> Res<Option<HashSet<String>>> {
    let Some(names) = list(raw, "peers")? else { return Ok(None) };
    let mut expanded = HashSet::new();
    for name in names {
        let name = name.as_str().ok_or("peers are names, @group or *")?;
        match name.strip_prefix('@') {
            _ if name == "*" => return Ok(None),
            Some(group) => expanded.extend(groups.get(group).ok_or_else(|| format!("unknown group {name}"))?.iter().cloned()),
            None => _ = expanded.insert(name.to_string()),
        }
    }
    Ok(Some(expanded))
}

fn limit_rule(raw: &Json, groups: &BTreeMap<String, Vec<String>>) -> Res<LimitRule> {
    const FIELDS: [&str; 10] = [
        "id", "peers", "packets_per_second", "upload_bytes_per_second", "download_bytes_per_second", "new_flows_per_second", "burst", "action",
        "state", "reason",
    ];
    if !only_fields(raw, &FIELDS) {
        return Err(format!("accepts {}", FIELDS.join(", ")));
    }
    let rate = |name| number(raw, name, 0.0, 0.0, 1e12);
    let rule = LimitRule {
        id: text(raw, "id").into(),
        peers: peers(raw, groups)?,
        packets: rate("packets_per_second")?,
        upload: rate("upload_bytes_per_second")?,
        download: rate("download_bytes_per_second")?,
        flows: rate("new_flows_per_second")?,
        burst: number(raw, "burst", 2.0, 0.1, 60.0)?,
        alert_only: match raw.get("action").map_or(Some("drop"), Json::as_str) {
            Some("drop") => false,
            Some("alert") => true,
            _ => return Err("action must be drop or alert".into()),
        },
    };
    if [rule.packets, rule.upload, rule.download, rule.flows].iter().all(|rate| *rate == 0.0) {
        return Err("set at least one rate above 0 (0 means no limit)".into());
    }
    Ok(rule)
}

fn target(raw: &Json) -> Res<Target> {
    if !only_fields(raw, &["dst", "proto", "ports", "reason"]) {
        return Err("protected destinations accept dst, proto, ports and reason.".into());
    }
    let network = |value: &Json| Cidr::parse(value.as_str()?).filter(|net| net.network() == net.ip);
    let range = |value: &Json| {
        let port = |index| value.at(index).and_then(Json::as_i64).and_then(|port| u16::try_from(port).ok());
        let pair = (port(0)?, port(1)?);
        (value.as_array()?.len() == 2 && pair.0 <= pair.1).then_some(pair)
    };
    let target = Target {
        dst: each(list(raw, "dst")?, "dst must be networks without host bits", network)?,
        proto: each(list(raw, "proto")?, "proto must be tcp, udp, icmp or icmpv6", |value| protocol(value.as_str()?))?,
        ports: each(list(raw, "ports")?, "ports are [low, high] pairs within 0-65535", range)?,
    };
    if target.dst.is_none() {
        return Err("Each protected destination needs dst: protecting everything would turn the responses off.".into());
    }
    Ok(target)
}

fn responses(raw: Option<&Json>) -> Res<Responses> {
    let Some(raw) = raw else { return Ok(Responses::default()) };
    const FIELDS: [&str; 8] = ["enabled", "min_severity", "action", "seconds", "throttle_packets_per_second", "max_peers", "exempt_peers", "ban_handshakes"];
    if !only_fields(raw, &FIELDS) {
        return Err(format!("response accepts {}.", FIELDS.join(", ")));
    }
    let fail = |error: String| format!("response: {error}.");
    let default = Responses::default();
    Ok(Responses {
        enabled: boolean(raw, "enabled", false).map_err(fail)?,
        min_severity: match raw.get("min_severity") {
            None => default.min_severity,
            Some(value) => value.as_str().and_then(Severity::parse).ok_or("response: min_severity must be low, medium or high.")?,
        },
        action: match raw.get("action").map_or(Some("quarantine"), Json::as_str) {
            Some("quarantine") => Response::Quarantine,
            Some("throttle") => Response::Throttle,
            _ => return Err("response: action must be quarantine or throttle.".into()),
        },
        seconds: number(raw, "seconds", 600.0, 30.0, 7.0 * 86400.0).map_err(fail)? as u64,
        throttle_pps: number(raw, "throttle_packets_per_second", 50.0, 1.0, 1e6).map_err(fail)?,
        max_peers: number(raw, "max_peers", 2.0, 1.0, 1000.0).map_err(fail)? as usize,
        exempt: items(raw, "exempt_peers").iter().map(|name| name.as_str().map(String::from)).collect::<Option<_>>().ok_or("response: exempt_peers are device names.")?,
        ban_handshakes: boolean(raw, "ban_handshakes", false).map_err(fail)?,
    })
}

fn detectors(raw: Option<&Json>) -> Res<(bool, Vec<Detector>)> {
    let empty = Json::object();
    let raw = raw.unwrap_or(&empty);
    let mut known: Vec<&str> = DETECTORS.iter().map(|detector| detector.0).collect();
    known.push("enabled");
    if !only_fields(raw, &known) {
        return Err(format!("detection accepts {}.", known.join(", ")));
    }
    let mut found = Vec::new();
    for (name, default_severity, settings) in DETECTORS {
        let own = raw.get(name).cloned().unwrap_or_else(Json::object);
        let fail = |error: String| format!("detection.{name}: {error}.");
        let mut fields: Vec<&str> = settings.iter().map(|setting| setting.0).collect();
        fields.extend(["enabled", "severity"]);
        if !only_fields(&own, &fields) {
            return Err(fail(format!("accepts {}", fields.join(", "))));
        }
        let values = settings.iter().map(|(field, default, least, most)| number(&own, field, *default, *least, *most)).collect::<Res<Vec<_>>>().map_err(fail)?;
        let enabled = boolean(&own, "enabled", true).map_err(fail)?;
        found.push(Detector { severity: enabled.then(|| severity(&own, default_severity)).transpose().map_err(fail)?, values });
    }
    Ok((boolean(raw, "enabled", true).map_err(|error| format!("detection: {error}."))?, found))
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

impl Config {
    /// Full validation; the error names what is wrong.
    pub fn compile(document: &Json) -> Res<Config> {
        const FIELDS: [&str; 7] = ["groups", "rate_limits", "detection", "response", "protected", "cooldown", "record_names"];
        if !matches!(document, Json::Object(_)) || !only_fields(document, &FIELDS) {
            return Err(format!("security.json is an object with {}.", FIELDS.join(", ")));
        }
        let groups = groups(document)?;
        let mut limits = Vec::new();
        let mut seen = HashSet::new();
        if document.get("rate_limits").is_some_and(|rules| rules.as_array().is_none_or(|rules| rules.len() > 256)) {
            return Err("rate_limits must be a list of at most 256.".into());
        }
        for raw in items(document, "rate_limits") {
            let id = text(raw, "id");
            let fail = |error: String| format!("Rate limit {id:?}: {error}.");
            if !is_id(id) || !seen.insert(id.to_string()) {
                return Err(fail("id must be unique, 1-64 of [a-zA-Z0-9_.-]".into()));
            }
            match raw.get("state").map_or(Some("active"), Json::as_str) {
                Some("active") => limits.push(limit_rule(raw, &groups).map_err(fail)?),
                Some("disabled") => drop(limit_rule(raw, &groups).map_err(fail)?),
                _ => return Err(fail("state must be active or disabled".into())),
            }
        }
        let (detection, detectors) = detectors(document.get("detection"))?;
        if document.get("protected").is_some_and(|targets| targets.as_array().is_none_or(|targets| targets.len() > 64)) {
            return Err("protected must be a list of at most 64.".into());
        }
        Ok(Config {
            version: hex(&sha256(sorted(document).dump().as_bytes()))[..12].to_string(),
            limits,
            detectors,
            detection,
            response: responses(document.get("response"))?,
            protected: items(document, "protected").iter().map(target).collect::<Res<_>>()?,
            cooldown: Duration::from_secs_f64(number(document, "cooldown", 300.0, 10.0, 86400.0).map_err(|error| format!("{error}."))?),
            record_names: boolean(document, "record_names", false).map_err(|error| format!("{error}."))?,
        })
    }

    /// The severity of the alerts of a detector, or `None` when it is off.
    pub fn severity(&self, kind: Kind) -> Option<Severity> {
        self.detectors[kind as usize].severity.filter(|_| self.detection)
    }

    /// A setting of a detector, as validated.
    pub fn value(&self, kind: Kind, name: &str) -> f64 {
        let settings = DETECTORS[kind as usize].2;
        settings.iter().position(|setting| setting.0 == name).map_or(0.0, |at| self.detectors[kind as usize].values[at])
    }

    /// The first rate limit that names this device, or one for every device.
    pub fn limit_for(&self, peer: &str) -> Option<usize> {
        self.limits.iter().position(|rule| rule.peers.as_ref().is_none_or(|peers| peers.contains(peer)))
    }

    fn is_protected(&self, proto: u8, ip: IpAddr, port: Option<u16>) -> bool {
        self.protected.iter().any(|target| target.matches(proto, ip, port))
    }
}

/// The saved document, or an empty one.
pub fn document() -> Json {
    if path().exists() { crate::files::read_object(&path()) } else { Json::object() }
}

/// An example with every section, for the panel.
pub fn example() -> Json {
    Json::parse(
        r#"{"groups": {"guests": ["guest-phone"]},
 "rate_limits": [
  {"id": "guests", "peers": ["@guests"], "packets_per_second": 500, "download_bytes_per_second": 2000000, "new_flows_per_second": 30, "action": "drop"},
  {"id": "everyone", "peers": ["*"], "packets_per_second": 20000, "new_flows_per_second": 500, "burst": 2, "action": "drop"}],
 "detection": {"enabled": true, "port_scan": {"ports": 50, "hosts": 30, "window": 60}, "beaconing": {"severity": "low"},
               "volume": {"upload_mb": 2000, "spike": 20}},
 "response": {"enabled": true, "min_severity": "high", "action": "quarantine", "seconds": 900, "max_peers": 2, "exempt_peers": [],
              "ban_handshakes": true},
 "protected": [{"dst": ["192.168.1.10/32"], "proto": ["tcp"], "ports": [[2222, 2222]], "reason": "SSH of the router"}],
 "cooldown": 300, "record_names": false}"#,
    )
    .expect("valid example")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(text: &str) -> Json {
        Json::parse(text).unwrap()
    }

    #[test]
    fn the_example_and_the_defaults_are_valid() {
        let example = Config::compile(&example()).unwrap();
        assert_eq!((example.limits.len(), example.response.enabled, example.severity(Kind::Beaconing)), (2, true, Some(Severity::Low)));
        assert_eq!(example.limit_for("guest-phone"), Some(0));
        assert_eq!(example.limit_for("laptop"), Some(1));
        let defaults = Config::default();
        assert!(defaults.limits.is_empty() && !defaults.response.enabled && defaults.detection);
        assert_eq!((defaults.value(Kind::PortScan, "ports"), defaults.severity(Kind::PortScan)), (50.0, Some(Severity::High)));
    }

    #[test]
    fn invalid_documents_are_rejected() {
        for bad in [
            r#"[]"#,
            r#"{"nonsense": 1}"#,
            r#"{"rate_limits": [{"id": "a"}]}"#,
            r#"{"rate_limits": [{"id": "a", "packets_per_second": -1}]}"#,
            r#"{"rate_limits": [{"id": "a", "packets_per_second": 5}, {"id": "a", "packets_per_second": 5}]}"#,
            r#"{"rate_limits": [{"id": "a", "packets_per_second": 5, "peers": ["@nope"]}]}"#,
            r#"{"rate_limits": [{"id": "a", "packets_per_second": 5, "action": "maybe"}]}"#,
            r#"{"detection": {"port_scan": {"ports": 1}}}"#,
            r#"{"detection": {"port_scan": {"severity": "extreme"}}}"#,
            r#"{"detection": {"unknown": {}}}"#,
            r#"{"response": {"action": "nuke"}}"#,
            r#"{"response": {"seconds": 1}}"#,
            r#"{"protected": [{"ports": [[22, 22]]}]}"#,
            r#"{"protected": [{"dst": ["10.0.0.1/8"]}]}"#,
            r#"{"cooldown": 1}"#,
        ] {
            assert!(Config::compile(&doc(bad)).is_err(), "{bad}");
        }
    }

    #[test]
    fn detectors_can_be_turned_off_one_by_one_or_all() {
        let config = Config::compile(&doc(r#"{"detection": {"beaconing": {"enabled": false}}}"#)).unwrap();
        assert_eq!((config.severity(Kind::Beaconing), config.severity(Kind::PortScan)), (None, Some(Severity::High)));
        let off = Config::compile(&doc(r#"{"detection": {"enabled": false}}"#)).unwrap();
        assert!(Kind::ALL.iter().all(|kind| off.severity(*kind).is_none()));
    }
}

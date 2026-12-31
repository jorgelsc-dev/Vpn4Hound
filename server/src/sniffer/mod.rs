//! Sniff4Hound inside the server: what the copy of the tunnel traffic says beyond its headers, and decoys that
//! answer devices of the VPN that probe the server.
//!
//! - Decoders name the application protocol of packets the dissector left as plain TCP or UDP.
//! - Signatures look for known attack strings (exploits, web shells, scanners) in the payload of the copy.
//! - The honeypot listens on unused ports of the address of the server in the tunnel; whoever connects is probing.
//!
//! Everything works on the copy of the traffic or on its own sockets: the packet loop never waits for it. Findings go
//! to a bounded queue that the security guard of the server turns into alerts, with its cooldowns and responses.
//! `sniffer.json` turns each part on or off; the server reads it again when it changes.

pub mod ahocorasick;
pub mod appdecode;
pub mod honeypot;
pub mod honeypot_ports;
pub mod honeypot_services;
pub mod signatures;
pub mod text;

use std::collections::VecDeque;
use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use wsbuilder::{obj, Json};

use crate::files::{home, items, only_fields, read_json};
use crate::packet::{TCP, UDP};
use crate::security::{Kind, Severity};
use crate::Res;

/// Findings waiting for the guard; more are dropped, and the guard counts the loss.
const MAX_FINDINGS: usize = 512;

pub fn path() -> PathBuf {
    home().join("sniffer.json")
}

/// Something the sniffer or the honeypot saw a device do.
#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    /// Address of the device in the tunnel.
    pub ip: IpAddr,
    pub kind: Kind,
    /// `None` takes the severity of the detector in `security.json`.
    pub severity: Option<Severity>,
    pub details: Json,
}

static FINDINGS: Mutex<VecDeque<Finding>> = Mutex::new(VecDeque::new());
static DROPPED: Mutex<u64> = Mutex::new(0);
static DECODERS: AtomicBool = AtomicBool::new(true);

/// Tests that read the queue of findings run one at a time.
#[cfg(test)]
pub(crate) fn test_lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    LOCK.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Queues a finding for the guard.
pub fn report(finding: Finding) {
    let mut queue = FINDINGS.lock().unwrap_or_else(PoisonError::into_inner);
    if queue.len() < MAX_FINDINGS {
        queue.push_back(finding);
    } else {
        *DROPPED.lock().unwrap_or_else(PoisonError::into_inner) += 1;
    }
}

/// The queued findings, oldest first.
pub fn take() -> Vec<Finding> {
    FINDINGS.lock().unwrap_or_else(PoisonError::into_inner).drain(..).collect()
}

/// A validated `sniffer.json`.
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    /// Name the application protocol of packets of the copy.
    pub decoders: bool,
    /// Look for attack strings in the payload of the copy.
    pub signatures: bool,
    /// Signatures of the operator, besides the built-in ones.
    pub extra: Vec<signatures::Signature>,
    pub honeypot: honeypot::Settings,
}

impl Default for Config {
    fn default() -> Config {
        Config { decoders: true, signatures: true, extra: vec![], honeypot: honeypot::Settings::default() }
    }
}

fn boolean(document: &Json, name: &str, default: bool) -> Res<bool> {
    match document.get(name) {
        None => Ok(default),
        Some(value) => value.as_bool().ok_or_else(|| format!("{name} must be true or false.")),
    }
}

impl Config {
    pub fn compile(document: &Json) -> Res<Config> {
        const FIELDS: [&str; 4] = ["decoders", "signatures", "extra_signatures", "honeypot"];
        if !matches!(document, Json::Object(_)) || !only_fields(document, &FIELDS) {
            return Err(format!("sniffer.json accepts {}.", FIELDS.join(", ")));
        }
        let extra = items(document, "extra_signatures").iter().map(signatures::Signature::parse).collect::<Res<Vec<_>>>()?;
        if extra.len() > signatures::MAX_EXTRA {
            return Err(format!("At most {} extra signatures.", signatures::MAX_EXTRA));
        }
        Ok(Config {
            decoders: boolean(document, "decoders", true)?,
            signatures: boolean(document, "signatures", true)?,
            extra,
            honeypot: honeypot::Settings::compile(document.get("honeypot").unwrap_or(&Json::Null))?,
        })
    }

    /// The saved configuration; without a file, decoders and signatures on and the honeypot off.
    pub fn load() -> Res<Config> {
        if path().exists() { Config::compile(&read_json(&path())?) } else { Ok(Config::default()) }
    }

    /// Makes the parts that read the copy of the traffic follow this configuration.
    pub fn apply(&self) {
        DECODERS.store(self.decoders, Ordering::Relaxed);
        signatures::install(self.signatures.then(|| Arc::new(signatures::Matcher::new(&self.extra))));
    }

    pub fn describe(&self) -> Json {
        obj! {
            "decoders" => self.decoders, "signatures" => self.signatures,
            "signatureCount" => (signatures::BUILT_IN.len() + self.extra.len()) as i64, "extraSignatures" => self.extra.len() as i64,
            "honeypot" => self.honeypot.describe(),
        }
    }
}

/// A complete `sniffer.json` to start from.
pub fn example() -> Json {
    let ports = |ports: &[u16]| Json::Array(ports.iter().map(|port| Json::from(i64::from(*port))).collect());
    obj! {
        "decoders" => true, "signatures" => true,
        "extra_signatures" => Json::Array(vec![obj! { "name" => "Internal project name", "pattern" => "project-rosebud", "severity" => "high", "category" => "leak" }]),
        "honeypot" => obj! { "enabled" => true, "tcp" => ports(&honeypot::DEFAULT_TCP), "udp" => ports(&honeypot::DEFAULT_UDP) },
    }
}

/// Well-known ports of the protocols the decoders know.
fn by_port(protocol: u8, port: u16) -> Option<&'static str> {
    Some(match (protocol, port) {
        (TCP, 21) => "ftp",
        (TCP, 22 | 2222) => "ssh",
        (TCP, 25 | 587) => "smtp",
        (TCP, 110) => "pop3",
        (TCP, 143) => "imap",
        (TCP, 6667) => "irc",
        (TCP, 119) => "nntp",
        (TCP, 6379) => "redis",
        (TCP, 179) => "bgp",
        (TCP | UDP, 88) => "kerberos",
        (TCP | UDP, 389) => "ldap",
        (TCP, 139 | 445) => "smb",
        (TCP | UDP, 5060) => "sip",
        (TCP, 80 | 8000 | 8080 | 8008 | 8888) => "http",
        (TCP, 3128) => "http-proxy",
        (UDP, 123) => "ntp",
        (UDP, 1900) => "ssdp",
        (UDP, 443) => "quic",
        (UDP, 3478 | 19302) => "stun",
        (UDP, 500 | 4500) => "isakmp",
        (UDP, 51820) => "wireguard",
        (UDP, 4789) => "vxlan",
        (UDP, 67 | 68) => "dhcp",
        (UDP, 137) => "nbns",
        (UDP, 161 | 162) => "snmp",
        (UDP, 514) => "syslog",
        (UDP, 69) => "tftp",
        (UDP, 1812 | 1813) => "radius",
        (TCP, 502) => "modbus",
        (TCP, 20000) => "dnp3",
        (TCP, 1883) => "mqtt",
        _ => return None,
    })
}

/// The application protocol and a one-line summary of a packet the dissector left as plain TCP or UDP.
pub fn enrich(protocol: u8, ports: (u16, u16), payload: &[u8]) -> Option<(&'static str, String)> {
    if payload.is_empty() || !DECODERS.load(Ordering::Relaxed) {
        return None;
    }
    let name = by_port(protocol, ports.1).or_else(|| by_port(protocol, ports.0))?;
    let fields = match name {
        "dhcp" => appdecode::parse_dhcp(payload),
        "nbns" => appdecode::parse_nbns(payload),
        "snmp" => appdecode::parse_snmp(payload),
        "syslog" => appdecode::parse_syslog(payload),
        "tftp" => appdecode::parse_tftp(payload),
        "radius" => appdecode::parse_radius(payload),
        "modbus" => appdecode::parse_modbus(payload),
        "dnp3" => appdecode::parse_dnp3(payload),
        "mqtt" => appdecode::parse_mqtt(payload),
        other => appdecode::decode(other, payload)?,
    };
    let field = |key: &str| fields.iter().find(|(name, value)| *name == key && !value.is_empty()).map(|(_, value)| value.clone());
    let summary = field("summary")?;
    let proto = match field("proto").as_deref() {
        Some(own) => by_port_name(own).unwrap_or(name),
        None => name,
    };
    Some((proto, text::normalize_text(&summary, 300)))
}

/// The static name of a protocol a decoder reported.
fn by_port_name(name: &str) -> Option<&'static str> {
    const NAMES: [&str; 33] = [
        "ftp", "ssh", "smtp", "pop3", "imap", "irc", "nntp", "redis", "bgp", "kerberos", "ldap", "smb", "sip", "http", "http-proxy", "ntp",
        "ssdp", "quic", "stun", "isakmp", "wireguard", "vxlan", "dhcp", "nbns", "snmp", "syslog", "tftp", "radius", "modbus", "dnp3", "mqtt",
        "tls", "dns",
    ];
    NAMES.into_iter().find(|known| known.eq_ignore_ascii_case(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn findings_are_bounded_and_taken_once() {
        let _lock = test_lock();
        let _ = take();
        let finding = Finding { ip: "10.77.0.2".parse().unwrap(), kind: Kind::Signature, severity: None, details: Json::object() };
        for _ in 0..MAX_FINDINGS + 5 {
            report(finding.clone());
        }
        assert_eq!(take().len(), MAX_FINDINGS);
        assert!(take().is_empty());
    }

    #[test]
    fn the_configuration_is_checked() {
        assert_eq!(Config::compile(&Json::object()).unwrap(), Config::default());
        for bad in [r#"{"x": 1}"#, r#"{"decoders": 1}"#, r#"{"extra_signatures": [{"name": "a"}]}"#, r#"{"honeypot": {"enabled": "yes"}}"#, "[]"] {
            assert!(Config::compile(&Json::parse(bad).unwrap()).is_err(), "{bad}");
        }
    }

    #[test]
    fn plain_packets_get_their_protocol() {
        let (proto, summary) = enrich(TCP, (40000, 2222), b"SSH-2.0-OpenSSH_9.6\r\n").unwrap();
        assert!(proto == "ssh" && summary.contains("OpenSSH"), "{proto} {summary}");
        assert!(enrich(TCP, (40000, 9), b"hello").is_none());
    }
}

//! Optional inspection of the HTTPS traffic of the VPN clients: a transparent proxy inside the server network that
//! decrypts the chosen names with a local authority and passes everything else on untouched.

pub mod ca;
pub mod exchange;
pub mod inflate;
pub mod keylog;
pub mod observe;
pub mod proxy;
pub mod relay;
pub mod store;

use std::net::{Ipv4Addr, SocketAddrV4, TcpListener, TcpStream};
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use vpn4hound_common::process::{handle_signals, is_root, is_stopping, wait_readable};
use wsbuilder::x509::CertificateTrust;
use wsbuilder::{obj, Json};

use crate::events::{emit, Level};
use crate::files::{flag, home, int, items, lock_dir, mitm_db, read_object, remove_if_exists, text, write_json};
use crate::mitm::ca::Ca;
use crate::mitm::proxy::{dial, log, Inspector, Scope};
use crate::mitm::store::{Kind, Store};
use crate::policy::judge::Judge;
use crate::tunnel::{config, network};
use crate::Res;

/// Not decrypted unless the operator removes them, so the tools they manage this server with keep working.
const DEFAULT_BYPASS: [&str; 2] = ["anthropic.com", "claude.ai"];
const MAX_CONNECTIONS: usize = 512;
pub const DEFAULT_QUOTA_MB: i64 = 1024;

pub fn settings_path() -> PathBuf {
    home().join("mitm.json")
}

/// `mitm.json` with every field present and within its limits.
pub fn settings() -> Json {
    let saved = read_object(&settings_path());
    let bypass = saved.get("bypass_domains").cloned();
    let bypass = bypass.unwrap_or_else(|| Json::Array(DEFAULT_BYPASS.map(Json::from).into()));
    obj! {
        "domains" => Json::Array(items(&saved, "domains").to_vec()), "bypass_domains" => bypass,
        "all_domains" => flag(&saved, "all_domains"), "port" => int(&saved, "port", 8443).clamp(1, 65535),
        "all_tcp" => saved.get("all_tcp").and_then(Json::as_bool).unwrap_or(true), "block_quic" => flag(&saved, "block_quic"),
        "retain_bodies" => flag(&saved, "retain_bodies"), "body_limit" => int(&saved, "body_limit", 65536).clamp(1024, 1024 * 1024),
        "record_limit" => int(&saved, "record_limit", 200).clamp(200, 5000),
        "db_quota_mb" => int(&saved, "db_quota_mb", DEFAULT_QUOTA_MB).clamp(16, 102_400), "upstream_cafile" => text(&saved, "upstream_cafile"),
    }
}

/// A name for the lists of `mitm.json`, or an error.
pub fn domain(name: &str) -> Res<String> {
    let name = name.trim().trim_matches('.').to_ascii_lowercase();
    let label = |label: &str| {
        (1..=63).contains(&label.len()) && !label.starts_with('-') && !label.ends_with('-') && label.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    };
    if name.len() > 253 || !name.split('.').all(label) {
        return Err(format!("{name:?} is not a domain name."));
    }
    Ok(name)
}

/// Adds or removes a domain to decrypt.
pub fn edit_domains(name: &str, add: bool) -> Res<()> {
    let name = domain(name)?;
    let _lock = lock_dir(&home())?;
    let mut saved = read_object(&settings_path());
    let mut domains: Vec<String> = items(&saved, "domains").iter().filter_map(Json::as_str).filter(|known| *known != name).map(String::from).collect();
    if add {
        domains.push(name);
        domains.sort();
    }
    saved.set("domains", Json::Array(domains.into_iter().map(Json::from).collect()));
    write_json(&settings_path(), &saved)
}

/// Applies the fields of `changes` to `mitm.json`.
pub fn edit_settings(changes: &Json) -> Res<()> {
    let _lock = lock_dir(&home())?;
    let mut saved = settings();
    let Json::Object(known) = saved.clone() else { unreachable!("settings are an object") };
    let Json::Object(fields) = changes else { return Err("Send an object.".into()) };
    for (name, value) in fields {
        let old = known.iter().find(|(field, _)| field == name).map(|(_, old)| old).ok_or_else(|| format!("Unknown MITM setting {name:?}."))?;
        let value = match (old, value) {
            (Json::Bool(_), Json::Bool(_)) => value.clone(),
            (Json::Str(_), Json::Str(_)) => value.clone(),
            (Json::Int(_), Json::Int(number)) => {
                let (least, most) = match name.as_str() {
                    "port" => (1024, 65535),
                    "body_limit" => (1024, 256 * 1024),
                    "record_limit" => (200, 5000),
                    _ => (16, 102_400),
                };
                if !(least..=most).contains(number) {
                    return Err(format!("{name} must be between {least} and {most}."));
                }
                value.clone()
            }
            (Json::Array(_), Json::Array(list)) if list.len() <= 500 => {
                let mut names = list.iter().map(|item| domain(item.as_str().unwrap_or(""))).collect::<Res<Vec<_>>>()?;
                names.sort();
                names.dedup();
                Json::Array(names.into_iter().map(Json::from).collect())
            }
            _ => return Err(format!("Invalid value for {name}.")),
        };
        saved.set(name, value);
    }
    upstream_trust(&saved)?;
    write_json(&settings_path(), &saved)
}

pub fn names(settings: &Json, key: &str) -> Vec<String> {
    items(settings, key).iter().filter_map(Json::as_str).map(|name| name.trim_matches('.').to_ascii_lowercase()).collect()
}

/// Authorities to check the real servers with.
pub fn upstream_trust(settings: &Json) -> Res<CertificateTrust> {
    let file = text(settings, "upstream_cafile");
    if file.is_empty() {
        return Ok(CertificateTrust::system().clone());
    }
    let pem = std::fs::read_to_string(file).map_err(|e| format!("Cannot read {file}: {e}"))?;
    let trust = CertificateTrust::from_pem(&pem);
    if trust.is_empty() { Err(format!("{file} has no certificates.")) } else { Ok(trust) }
}

/// Firewall rules without their action, as `(table, chain and match)`.
fn rules(settings: &Json, subnet: &str) -> Vec<(&'static str, Vec<String>)> {
    let split = |rule: String| rule.split(' ').map(String::from).collect::<Vec<_>>();
    let port = int(settings, "port", 8443);
    let ports: &[&str] = if flag(settings, "all_tcp") { &[""] } else { &[" --dport 80", " --dport 443"] };
    let mut rules: Vec<_> = ports
        .iter()
        // Connections to the server itself, such as the panel at its address in the tunnel, are never inspected.
        .map(|only| ("nat", split(format!("PREROUTING -s {subnet} -p tcp{only} -m addrtype ! --dst-type LOCAL -j REDIRECT --to-ports {port} -m comment --comment vpn4hound-mitm"))))
        .collect();
    if flag(settings, "block_quic") {
        // Without QUIC and DNS over TLS, apps fall back to protocols that can be read.
        for (matching, reject) in [("udp --dport 443", "icmp-port-unreachable"), ("tcp --dport 853", "tcp-reset")] {
            let rule = format!("FORWARD -s {subnet} -p {matching} -j REJECT --reject-with {reject} -m comment --comment vpn4hound-mitm");
            rules.push(("filter", split(rule)));
        }
    }
    rules
}

fn command<'a>(action: &'a str, (table, rule): &'a (&'static str, Vec<String>)) -> Vec<&'a str> {
    ["iptables", "-w", "-t", table, action].into_iter().chain(rule.iter().map(String::as_str)).collect()
}

fn iptables(action: &str, rule: &(&'static str, Vec<String>)) -> Res<()> {
    network::run(&command(action, rule)).map(drop)
}

/// The network of the server, which may be starting at the same time.
fn wait_network() -> Res<String> {
    let end = std::time::Instant::now() + Duration::from_secs(10);
    loop {
        match network::active() {
            Err(_) if std::time::Instant::now() < end && !is_stopping() => std::thread::sleep(Duration::from_millis(500)),
            result => return result,
        }
    }
}

/// Rules in place; dropping it removes them.
struct Redirection(Vec<(&'static str, Vec<String>)>);

impl Redirection {
    fn new(rules: Vec<(&'static str, Vec<String>)>) -> Res<Redirection> {
        // A run that was killed leaves its rules behind.
        for rule in &rules {
            while iptables("-D", rule).is_ok() {}
        }
        // Lets the server remove them if this process dies.
        let undo = rules.iter().map(|rule| Json::Array(command("-D", rule).into_iter().map(Json::from).collect()));
        let owned = obj! { "pid" => i64::from(std::process::id()), "rules" => undo.collect::<Vec<_>>() };
        write_json(&network::inspection_journal(), &owned)?;
        let mut applied = Redirection(Vec::new());
        for rule in rules {
            iptables("-I", &rule)?;
            applied.0.push(rule);
        }
        Ok(applied)
    }
}

impl Drop for Redirection {
    fn drop(&mut self) {
        for rule in self.0.iter().rev() {
            if let Err(error) = iptables("-D", rule) {
                eprintln!("{error}");
            }
        }
        let _ = remove_if_exists(&network::inspection_journal());
    }
}

/// Address a redirected client wanted to reach.
fn original_destination(socket: &TcpStream) -> Option<SocketAddrV4> {
    // SAFETY: a zeroed sockaddr_in is valid, and the kernel writes at most `size` bytes into it.
    let address = unsafe {
        let mut address: libc::sockaddr_in = std::mem::zeroed();
        let mut size = std::mem::size_of::<libc::sockaddr_in>() as libc::socklen_t;
        let out = (&raw mut address).cast();
        (libc::getsockopt(socket.as_raw_fd(), libc::SOL_IP, libc::SO_ORIGINAL_DST, out, &mut size) == 0).then_some(address)
    }?;
    let destination = SocketAddrV4::new(Ipv4Addr::from(u32::from_be(address.sin_addr.s_addr)), u16::from_be(address.sin_port));
    // A client that dials the proxy itself would make it call itself forever.
    (socket.local_addr().ok()? != destination.into()).then_some(destination)
}

fn accept(listener: &TcpListener, inspector: &Arc<Inspector>, store: &Arc<Store>) {
    let active = Arc::new(AtomicUsize::new(0));
    while !is_stopping() {
        if let Some(judge) = &inspector.judge {
            judge.tick();
        }
        if !wait_readable([listener.as_raw_fd()], Duration::from_millis(500))[0] {
            continue;
        }
        let Ok((client, _)) = listener.accept() else { continue };
        let Some(destination) = original_destination(&client) else { continue };
        if active.load(Ordering::Relaxed) >= MAX_CONNECTIONS {
            emit("mitm", Level::Warning, "connection.refused", obj! { "port" => i64::from(destination.port()) });
            continue;
        }
        active.fetch_add(1, Ordering::Relaxed);
        let (inspector, store, count) = (inspector.clone(), store.clone(), active.clone());
        let work = move || {
            let row = inspector.serve(client, &destination.ip().to_string(), destination.port(), &|| dial(destination));
            log(&row.facts, destination.port());
            store.add(Kind::Connections, &row);
            count.fetch_sub(1, Ordering::Relaxed);
        };
        if std::thread::Builder::new().name("inspect".into()).spawn(work).is_err() {
            active.fetch_sub(1, Ordering::Relaxed);
        }
    }
}

/// Runs the transparent proxy until a signal arrives.
pub fn run(all_domains: bool) -> Res<()> {
    if !is_root() {
        return Err("mitm run needs root to redirect traffic.".into());
    }
    let settings = settings();
    let ca = Arc::new(Ca::open(&ca::dir())?);
    let trust = Arc::new(upstream_trust(&settings)?);
    let namespace = wait_network()?;
    let store = Arc::new(Store::open(&mitm_db(), int(&settings, "record_limit", 200), int(&settings, "db_quota_mb", DEFAULT_QUOTA_MB) << 20)?);
    let scope = Scope {
        all: all_domains || flag(&settings, "all_domains"),
        domains: names(&settings, "domains"),
        bypass: names(&settings, "bypass_domains"),
    };
    let limit = if flag(&settings, "retain_bodies") { int(&settings, "body_limit", 65536) as usize } else { 0 };
    let started = obj! { "allDomains" => scope.all, "domainCount" => scope.domains.len() as i64, "port" => int(&settings, "port", 0), "namespace" => namespace.as_str() };
    let requests = store.clone();
    let report = Arc::new(move |row| requests.add(Kind::Requests, &row));
    let mut inspector = Inspector::new(ca, trust, scope, limit, report);
    inspector.judge = Some(Arc::new(Judge::default()));
    let inspector = Arc::new(inspector);
    let subnet = text(&config::load()?, "subnet").to_string();
    handle_signals();
    network::inside(&namespace, || {
        let port = int(&settings, "port", 8443) as u16;
        let listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, port)).map_err(|e| format!("Cannot listen on port {port}: {e}"))?;
        let _redirection = Redirection::new(rules(&settings, &subnet))?;
        emit("mitm", Level::Info, "service.started", started);
        println!("Inspecting HTTPS on port {port} of the server network.");
        accept(&listener, &inspector, &store);
        emit("mitm", Level::Info, "service.stopping", Json::object());
        Ok(())
    })
}

/// Facts about the saved configuration, for the CLI.
pub fn has_scope(path: &Path) -> bool {
    let saved = read_object(path);
    flag(&saved, "all_domains") || !items(&saved, "domains").is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::Sandbox;

    #[test]
    fn settings_are_checked_before_they_are_saved() {
        let _sandbox = Sandbox::new();
        for bad in [
            r#"{"x": 1}"#, r#"{"port": 80}"#, r#"{"port": "8443"}"#, r#"{"all_tcp": 1}"#, r#"{"domains": ["https://a"]}"#, r#"{"domains": [1]}"#,
            r#"{"body_limit": 9999999}"#, r#"{"upstream_cafile": "/nonexistent"}"#,
        ] {
            assert!(edit_settings(&Json::parse(bad).unwrap()).is_err(), "{bad}");
        }
        assert!(!settings_path().exists());
        edit_settings(&Json::parse(r#"{"domains": ["B.example", "a.example", "b.example."], "all_tcp": false, "db_quota_mb": 32}"#).unwrap()).unwrap();
        let saved = settings();
        assert_eq!((names(&saved, "domains"), flag(&saved, "all_tcp"), int(&saved, "db_quota_mb", 0)), (vec!["a.example".into(), "b.example".into()], false, 32));
        assert_eq!(names(&saved, "bypass_domains").len(), 2);
    }

    #[test]
    fn domains_are_edited_without_losing_other_fields() {
        let _sandbox = Sandbox::new();
        write_json(&settings_path(), &obj! { "port" => 9000, "future" => true }).unwrap();
        edit_domains("Shop.Example.", true).unwrap();
        edit_domains("a.example", true).unwrap();
        edit_domains("shop.example", true).unwrap();
        assert_eq!(names(&settings(), "domains"), ["a.example", "shop.example"]);
        edit_domains("a.example", false).unwrap();
        assert!(flag(&read_object(&settings_path()), "future") && has_scope(&settings_path()));
        assert_eq!((int(&settings(), "port", 0), names(&settings(), "bypass_domains").len()), (9000, 2));
        for bad in ["", "a b", "-a.example", "a..b", "x/y"] {
            assert!(edit_domains(bad, true).is_err(), "{bad}");
        }
    }

    #[test]
    fn rules_follow_the_settings() {
        let all = rules(&obj! { "port" => 8443, "all_tcp" => true, "block_quic" => true }, "10.77.0.0/24");
        assert_eq!(all[0].1.join(" "), "PREROUTING -s 10.77.0.0/24 -p tcp -m addrtype ! --dst-type LOCAL -j REDIRECT --to-ports 8443 -m comment --comment vpn4hound-mitm");
        assert_eq!(all.iter().map(|rule| rule.0).collect::<Vec<_>>(), ["nat", "filter", "filter"]);
        assert_eq!(rules(&obj! { "port" => 1 }, "10.0.0.0/8").len(), 2);
    }
}

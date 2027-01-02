//! Read-only answer to "why does it not work?": checks along the path of the traffic, from the files that the
//! server, the capture and the proxy write.

use std::path::Path;

use wsbuilder::timeutil::iso_utc;
use wsbuilder::{obj, Json};

use crate::capture::query;
use crate::events::recent;
use crate::web::gate::Choice;
use crate::files::{flag, int, items, mitm_db, num, packet_db, read_object, text, unix_now};
use crate::mitm::store;
use crate::tunnel::config;
use crate::tunnel::network::uplink;
use crate::tunnel::server::{live_status, status_path};
use crate::{capture, db, evidence, mitm};

/// What only the panel knows.
pub struct Panel {
    pub mitm_running: bool,
    /// Names that its browser proxy could not resolve lately.
    pub dns_failures: usize,
    pub cache: Json,
}

struct Checks(Vec<Json>);

impl Checks {
    fn add(&mut self, code: &str, level: &str, message: impl Into<String>) {
        self.0.push(obj! { "code" => code, "level" => level, "message" => message.into() });
    }
}

/// What the inspection could read, for the server that runs now if there is one.
pub fn coverage(status: Option<&Json>) -> Json {
    store::coverage(&mitm_db(), status.map(|status| num(status, "started")).filter(|started| *started > 0.0))
}

fn check_path(checks: &mut Checks, status: &Json, health: &Json, (received, sent): (i64, i64)) {
    let traffic = status.get("traffic").cloned().unwrap_or_else(Json::object);
    let count = |name: &str| int(&traffic, name, 0);
    if received == 0 {
        checks.add("peer_traffic", "warning", "No authenticated traffic from clients yet. ".to_string() + &open_port_hint());
    } else {
        let message = format!("Authenticated VPN bytes: received {received}, sent {sent}. This confirms the tunnel, not that the Internet is reachable.");
        checks.add("peer_traffic", "ok", message);
        if sent == 0 || received >= 8192 && sent * 50 < received {
            checks.add("return_traffic", "warning", "Clients send but receive almost nothing. The gateway, NAT, a firewall or DNS may be failing.");
        }
    }
    let (queries, replies) = (int(health, "dnsQueries", 0), int(health, "dnsReplies", 0));
    if queries >= 5 && replies == 0 || count("dnsQueries") >= 5 && count("dnsReplies") == 0 {
        checks.add("dns_return", "error", "DNS questions reach the server but no answer comes back. Check the NAT, the DNS servers and the firewall before HTTPS or the CA.");
    } else if queries > 0 && replies > 0 {
        checks.add("dns_return", "ok", "DNS questions and answers were seen in the last minute.");
    }
    if count("tcpSyn") >= 5 && count("tcpSynAck") == 0 {
        checks.add("tcp_return", "warning", "Clients open TCP connections but none is answered. Check the routes and the firewall of the uplink.");
    }
    if count("icmpErrors") > 0 {
        checks.add("upstream_errors", "warning", "Clients received ICMP errors (unreachable or expired). The packet list has the details.");
    }
    let unanswered = status.get("unanswered").cloned().unwrap_or_else(Json::object);
    let waiting = int(&unanswered, "requests", 0);
    if waiting >= 3 && int(&unanswered, "seconds", 0) >= 5 {
        let message = format!(
            "The last {waiting} connections or DNS questions of the clients got no answer. A firewall of this computer may drop forwarded \
             traffic (see: sudo nft list ruleset; with firewalld, add the link v4hh… to the trusted zone), or the uplink is down."
        );
        checks.add("no_answers", "error", message);
    }
    if let Choice::Only(names) = Choice::read(config::load().ok().as_ref().and_then(|server| server.get("interfaces"))) {
        let list = if names.is_empty() { "none".into() } else { names.join(", ") };
        if !names.iter().any(|name| Path::new("/sys/class/net").join(name).exists()) {
            let message = format!("The VPN accepts devices only through these interfaces, and this computer has none of them: {list}. Every device outside this computer is refused. Choose them again on node 03 of the panel (interfaces in server.json).");
            checks.add("vpn_interfaces", "error", message);
        } else if count("interfaceRefused") > 0 {
            let message = format!("{} datagrams came through interfaces that are not chosen and were dropped. The VPN accepts devices only through: {list}.", count("interfaceRefused"));
            checks.add("vpn_interfaces", "warning", message);
        }
    }
    let network = status.get("network").cloned().unwrap_or_else(Json::object);
    let firewall = network.get("firewall").cloned().unwrap_or_else(Json::object);
    if !text(&firewall, "error").is_empty() {
        checks.add("firewall", "error", format!("The firewall rules of the VPN are missing and cannot be put back: {}", text(&firewall, "error")));
    } else if int(&firewall, "restored", 0) > 0 {
        let message = format!("Another program removed the firewall rules of the VPN {} time(s). They were put back.", int(&firewall, "restored", 0));
        checks.add("firewall", "warning", message);
    }
    if flag(&network, "inspectionLost") {
        checks.add("mitm_lost", "error", "The HTTPS inspection ended unexpectedly, so traffic passes without it. Look at its log and start MITM again.");
    }
    let wan = status.get("network").map_or("", |network| text(network, "wan"));
    match uplink('4') {
        Ok(now) if now == wan => checks.add("gateway", "ok", format!("Traffic leaves through {wan}.")),
        Ok(now) => checks.add("gateway", "error", format!("Traffic leaves through {wan:?} but the default route now uses {now}. The server follows it in a few seconds; if this stays, restart it.")),
        Err(error) => checks.add("gateway", "warning", format!("The default IPv4 route of this computer could not be read: {error}")),
    }
    let flagged = |name: &str| items(status, "peers").iter().filter(|peer| flag(peer, name)).map(|peer| text(peer, "name")).collect::<Vec<_>>().join(", ");
    let (shared, behind) = (flagged("shared"), flagged("clockBehind"));
    if !shared.is_empty() {
        checks.add("peer_shared", "error", format!("The same profile is in use on two computers, which cut each other off: {shared}. Create one profile for each computer."));
    }
    if !behind.is_empty() {
        let message = format!("The clock of a device is behind its last connection, so it is refused as a repeated message: {behind}. Set its clock, or give it a new key (vpn4hound-server rotate-peer NAME).");
        checks.add("peer_clock", "error", message);
    }
    if count("spoofRejected") > 0 {
        checks.add("peer_source", "warning", "Packets whose source is not the address of their device were rejected. Applications opened before the VPN may need to reconnect.");
    }
    if ["handshakesRejected", "decryptRejected", "unknownSession"].iter().any(|name| count(name) > 0) {
        checks.add("authentication", "warning", "Some handshakes or packets were rejected since the start. Check that the profile of the client belongs to this server.");
    }
    if count("tunWriteDropped") + count("captureDropped") > 0 {
        checks.add("tunnel_drops", "warning", "The tunnel or the copy for the capture lost packets. See tunWriteDropped and captureDropped.");
    }
    for part in ["policy", "dns"] {
        let error = status.get(part).map_or("", |part| text(part, "error"));
        if !error.is_empty() {
            checks.add(part, "error", format!("The {part} file was rejected and the previous one stays active: {error}"));
        }
    }
}

/// Rules that were refused, devices held by a response, and recent serious alerts.
fn check_security(checks: &mut Checks, status: &Json) {
    let security = status.get("security").cloned().unwrap_or_else(Json::object);
    let dns = status.get("dns").cloned().unwrap_or_else(Json::object);
    if !text(&security, "error").is_empty() {
        checks.add("security_rules", "error", format!("security.json was refused, the previous rules stay active: {}", text(&security, "error")));
    }
    let holds = items(&security, "holds");
    if !holds.is_empty() {
        let names: Vec<String> = holds.iter().map(|hold| format!("{} ({}, {} s left)", text(hold, "peer"), text(hold, "action"), int(hold, "secondsLeft", 0))).collect();
        checks.add("security_holds", "warning", format!("Held by a security response: {}. Release them in the panel or with security release NAME.", names.join(", ")));
    }
    let recent = items(&security, "alerts").iter().filter(|alert| text(alert, "severity") == "high" && unix_now() - num(alert, "time") < 3600.0).count();
    if recent > 0 {
        checks.add("security_alerts", "warning", format!("{recent} high severity alerts in the last hour: see node 16 or security alerts."));
    }
    let errors = dns.get("blocklists").and_then(|lists| lists.get("errors")).cloned();
    if let Some(Json::Object(errors)) = errors.filter(|errors| matches!(errors, Json::Object(fields) if !fields.is_empty())) {
        let names: Vec<String> = errors.iter().map(|(id, error)| format!("{id}: {}", error.as_str().unwrap_or(""))).collect();
        checks.add("dns_blocklists", "warning", format!("Some DNS block lists are not loaded: {}.", names.join("; ")));
    }
}

fn open_port_hint() -> String {
    let server = config::load().unwrap_or_else(|_| Json::object());
    let port = config::split_listen(text(&server, "listen")).map_or(51821, |(_, port)| port);
    format!(
        "Check the endpoint of their profile and that UDP {port} reaches this computer. With a firewall here, open it: \
         sudo ufw allow {port}/udp, or sudo firewall-cmd --permanent --add-port={port}/udp and sudo firewall-cmd --reload."
    )
}

fn share(used: i64, quota: i64) -> Json {
    obj! { "bytes" => used, "quotaBytes" => quota, "percent" => used * 100 / quota.max(1) }
}

/// Sizes and limits of everything that is stored.
fn storage(checks: &mut Checks, cache: Json) -> Json {
    let (count, evidence_bytes) = evidence::usage();
    if evidence::is_nearly_full() {
        let message = format!("Evidence is nearly full ({count} of {} captures, {} MiB): only an admin can add more. Review and delete old ones.", evidence::KEEP, evidence_bytes >> 20);
        checks.add("evidence_storage", "error", message);
    }
    let quota = int(&mitm::settings(), "db_quota_mb", mitm::DEFAULT_QUOTA_MB) << 20;
    let (packets, inspected) = (db::size(&packet_db()), db::size(&mitm_db()));
    if inspected * 10 >= quota * 9 {
        checks.add("mitm_storage", "warning", format!("The inspection database is near its limit of {} MiB, so its oldest rows are deleted.", quota >> 20));
    }
    let total = packets + inspected + evidence_bytes;
    let limit = std::env::var("VPN4HOUND_STORAGE_QUOTA_MB").ok().and_then(|text| text.parse::<i64>().ok()).unwrap_or(2048).clamp(64, 1 << 30) << 20;
    if total * 10 >= limit * 9 {
        let level = if total >= limit { "error" } else { "warning" };
        let sizes = format!("packets {}, inspection {}, evidence {}", packets >> 20, inspected >> 20, evidence_bytes >> 20);
        checks.add("storage_total", level, format!("Stored traffic uses {} of {} MiB ({sizes}). Lower the limits of the packets or the inspection.", total >> 20, limit >> 20));
    }
    let mut evidence_share = share(evidence_bytes, evidence::QUOTA);
    evidence_share.set("objects", count as i64);
    obj! {
        "packetDb" => share(packets, capture::quota()), "mitmDb" => share(inspected, quota), "evidence" => evidence_share, "httpCache" => cache,
        "total" => share(total, limit),
    }
}

fn check_inspection(checks: &mut Checks, panel: Option<&Panel>) {
    if mitm::has_scope(&mitm::settings_path()) {
        checks.add("tls_scope", "ok", "There are domains to decrypt. The clients must trust the public CA. Restart MITM after changing them.");
    } else {
        checks.add("tls_scope", "warning", "No domain is chosen, so HTTPS passes encrypted. Choose domains, or all of them, in the settings.");
    }
    let Some(panel) = panel else { return };
    if panel.mitm_running {
        checks.add("mitm_process", "ok", "MITM is running.");
    } else {
        checks.add("mitm_process", "warning", "MITM is not running.");
    }
    if panel.dns_failures > 0 {
        let resolvers = std::fs::read_to_string("/etc/resolv.conf").unwrap_or_default();
        let resolvers: Vec<&str> = resolvers.lines().filter_map(|line| line.strip_prefix("nameserver ")).map(str::trim).take(3).collect();
        let list = if resolvers.is_empty() { "none".into() } else { resolvers.join(", ") };
        let message = format!("The browser proxy could not resolve {} name(s) in the last 10 minutes. It uses the DNS of this computer ({list}), not the VPN.", panel.dns_failures);
        checks.add("proxy_dns", "warning", message);
    }
}

pub fn diagnose(panel: Option<&Panel>) -> Json {
    let now = unix_now();
    let live = live_status();
    let status = live.clone().unwrap_or_else(|| read_object(&status_path()));
    let is_running = live.is_some();
    let total = |name: &str| items(&status, "peers").iter().map(|peer| int(peer, name, 0)).sum::<i64>();
    let (received, sent) = (total("rx"), total("tx"));
    let latest = query::latest(&packet_db());
    let rows = items(&latest, "rows");
    let mut checks = Checks(Vec::new());
    let mut health = obj! { "available" => false };
    if is_running {
        checks.add("server", "ok", "The VPN server is running.");
        health = query::health(&packet_db(), num(&status, "started").max(now - 60.0), now);
        check_path(&mut checks, &status, &health, (received, sent));
        check_security(&mut checks, &status);
    } else {
        checks.add("server", "error", "The VPN server is not running. Start it, or look at its log if it stopped.");
    }
    let capture = status.get("capture").filter(|_| is_running).cloned().unwrap_or_else(|| obj! { "running" => false });
    if !flag(&capture, "running") {
        checks.add("capture", "error", "No packets are captured now. The VPN can work without it.");
    } else if flag(&capture, "failing") {
        checks.add("capture", "error", "The capture cannot store packets. Check the free disk space and the permissions of the data directory.");
    } else {
        checks.add("capture", "ok", "Packets are being captured.");
    }
    if rows.is_empty() {
        checks.add("packet_store", "warning", "There are no stored packets to show.");
    } else {
        checks.add("packet_store", "ok", format!("There are stored packets; the newest {} may be from an earlier run.", rows.len()));
    }
    if received > 0 && flag(&health, "available") && int(&health, "sampledPackets", 0) == 0 {
        checks.add("recent_capture", "warning", "No packet was stored in the last minute.");
    }
    check_inspection(&mut checks, panel);
    let storage = storage(&mut checks, panel.map_or(Json::Null, |panel| panel.cache.clone()));
    checks.add(
        "traffic_views", "info",
        "Packets: everything inside the tunnel. MITM: decrypted requests. TCP/TLS: finished connections. Proxy HTTP: only the browser proxy of this panel.",
    );
    let copy = |name: &str| status.get(name).cloned().unwrap_or(Json::Null);
    let reader = |path: &Path| path.to_string_lossy().into_owned();
    obj! {
        "time" => iso_utc(now), "checks" => checks.0,
        "server" => obj! {
            "fresh" => is_running, "ageSeconds" => status.get("updated").map(|_| (now - num(&status, "updated")).max(0.0).round()),
            "networkNamespace" => copy("network_namespace"), "started" => copy("started"), "network" => copy("network"), "rx" => received, "tx" => sent,
            "counters" => copy("traffic"),
        },
        "capture" => capture,
        "packetDatabase" => obj! {
            "path" => reader(&packet_db()), "available" => flag(&latest, "available"), "recentRows" => rows.len() as i64,
            "latestPacketAt" => rows.first().and_then(|row| row.get("created_at")).cloned(),
        },
        "packetHealth" => health, "coverage" => coverage(live.as_ref()), "storage" => storage,
        "events" => recent("all", 60, "INFO").unwrap_or(Json::Null),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::write_json;
    use crate::testkit::Sandbox;

    fn level(result: &Json, code: &str) -> String {
        items(result, "checks").iter().find(|check| text(check, "code") == code).map_or(String::new(), |check| text(check, "level").into())
    }

    #[test]
    fn an_idle_server_is_explained() {
        let _sandbox = Sandbox::new();
        let result = diagnose(None);
        assert_eq!((level(&result, "server"), level(&result, "capture"), level(&result, "tls_scope")), ("error".into(), "error".into(), "warning".into()));
        assert!(level(&result, "mitm_process").is_empty() && level(&result, "peer_traffic").is_empty());
        assert_eq!(result.get("server").and_then(|server| server.get("ageSeconds")), Some(&Json::Null));
    }

    #[test]
    fn a_broken_path_is_found() {
        let _sandbox = Sandbox::new();
        let mut status = obj! {
            "updated" => unix_now(), "role" => "server", "started" => unix_now() - 100.0,
            "traffic" => obj! { "dnsQueries" => 9, "tcpSyn" => 9, "spoofRejected" => 1, "captureDropped" => 1, "unknownSession" => 1 },
            "peers" => vec![obj! { "rx" => 10_000, "tx" => 10 }], "capture" => obj! { "running" => true, "failing" => true },
            "policy" => obj! { "error" => "bad rule" }, "unanswered" => obj! { "requests" => 3, "seconds" => 9 },
            "network" => obj! { "inspectionLost" => true, "firewall" => obj! { "restored" => 1, "error" => "" } },
        };
        write_json(&status_path(), &status).unwrap();
        mitm::edit_domains("a.example", true).unwrap();
        let panel = Panel { mitm_running: true, dns_failures: 2, cache: Json::object() };
        let result = diagnose(Some(&panel));
        for (code, expected) in [
            ("server", "ok"), ("return_traffic", "warning"), ("dns_return", "error"), ("tcp_return", "warning"), ("peer_source", "warning"),
            ("tunnel_drops", "warning"), ("authentication", "warning"), ("policy", "error"), ("capture", "error"), ("tls_scope", "ok"),
            ("no_answers", "error"), ("firewall", "warning"), ("mitm_lost", "error"), ("mitm_process", "ok"), ("proxy_dns", "warning"),
        ] {
            assert_eq!(level(&result, code), expected, "{code}");
        }
        status.set("updated", unix_now() - 60.0);
        write_json(&status_path(), &status).unwrap();
        assert_eq!(level(&diagnose(None), "server"), "error");
    }
}

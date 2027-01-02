//! Full-tunnel connection: transport socket, TUN, temporary policy routing, DNS and their cleanup.

use std::ffi::CStr;
use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{self, Read, Write};
use std::net::{IpAddr, SocketAddr};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use vpn4hound_common::crypto;
use vpn4hound_common::net::Cidr;
use vpn4hound_common::netlink::{self, Family, Rule, MAIN};
use vpn4hound_common::process::{handle_signals, is_root, wait_readable, STOP};
use vpn4hound_common::tun;
use wsbuilder::{obj, Json};

use crate::client::{Client, Link};
use crate::config::Profile;
use crate::names::{nameservers, PUBLIC};
use crate::telemetry::{self, debug, log, say, Telemetry};
use crate::transport::{self, Finder, Stamps, Transport};

const TABLE: u32 = 51820;
const LOOPBACK: &str = "lo";
/// Metric of the route used when that of the tunnel is gone; above the 1024 that IPv6 gives by default.
const LAST: u32 = 4096;
/// Of the policy rules; see `network_changes`.
const PRIORITIES: std::ops::RangeInclusive<i64> = 1..=5;
const JOURNAL: &str = "/run/vpn4hound-cli/undo.json";
const STATE: &str = "/var/lib/vpn4hound-cli";
const RESOLV_CONF: &CStr = c"/etc/resolv.conf";
/// First line of our own `resolv.conf`: only a file that starts with it is ever unmounted.
const RESOLV_MARK: &str = "# vpn4hound-cli: DNS of the VPN; the original file is back when it ends";
/// How the mark began up to 0.13, which may have left its file behind.
const OLD_RESOLV_MARK: &str = "# Vpn4HoundCli: DNS of the VPN;";
const RESERVED_PORTS: &str = "/proc/sys/net/ipv4/ip_local_reserved_ports";
const TCP: u8 = libc::IPPROTO_TCP as u8;
const UDP: u8 = libc::IPPROTO_UDP as u8;

/// Test overrides exist only in debug builds; a release never reads them.
fn test_override(name: &str) -> Option<String> {
    if cfg!(debug_assertions) { std::env::var(name).ok() } else { None }
}

/// Seconds without data from the server before reconnecting.
pub fn dead_after() -> f64 {
    test_override("VPN4HOUND_TEST_DEAD").and_then(|value| value.parse().ok()).unwrap_or(180.0)
}

/// Where this run writes its log.
pub fn log_path() -> PathBuf {
    test_override("VPN4HOUND_TEST_STATE").map_or_else(|| telemetry::LOG.into(), |folder| Path::new(&folder).join("client.log"))
}

/// The times of the handshakes of this device.
pub fn stamps(profile: &Profile) -> Stamps {
    let folder = test_override("VPN4HOUND_TEST_STATE").unwrap_or_else(|| STATE.into());
    Stamps::open(Path::new(&folder), &crypto::device_id(&profile.private_key))
}

fn journal_path() -> PathBuf {
    test_override("VPN4HOUND_TEST_JOURNAL").unwrap_or_else(|| JOURNAL.into()).into()
}

/// Ports of this computer that others may reach outside the VPN: a protocol and its first and last port.
pub type Service = (u8, u16, u16);

/// Parses `PORT[-PORT][/tcp|/udp],…`.
pub fn parse_services(text: &str) -> Result<Vec<Service>, String> {
    let parse = |item: &str| {
        let (ports, protocol) = item.split_once('/').unwrap_or((item, "tcp"));
        let protocol = [("tcp", TCP), ("udp", UDP)].iter().find(|(name, _)| *name == protocol)?.1;
        let (first, last) = ports.split_once('-').unwrap_or((ports, ports));
        let (first, last) = (first.parse().ok()?, last.parse().ok()?);
        (0 < first && first <= last).then_some((protocol, first, last))
    };
    text.split(',').map(|item| parse(item.trim()).ok_or_else(|| format!("--serve takes ports such as 5353/udp or 60000-60010/udp, not {item:?}"))).collect()
}

/// Ranges of a kernel list such as `80,1000-1010`.
fn parse_ports(text: &str) -> Vec<(u16, u16)> {
    let parse = |item: &str| {
        let (first, last) = item.trim().split_once('-').unwrap_or((item.trim(), item.trim()));
        Some((first.parse().ok()?, last.parse().ok()?))
    };
    text.split(',').filter_map(parse).filter(|(first, last)| first <= last).collect()
}

fn show_ports(ports: &[(u16, u16)]) -> String {
    ports.iter().map(|(first, last)| format!("{first}-{last}")).collect::<Vec<_>>().join(",")
}

/// `ports` without those of `excluded`.
fn without(ports: &[(u16, u16)], excluded: &[(u16, u16)]) -> Vec<(u16, u16)> {
    let has = |list: &[(u16, u16)], port: u16| list.iter().any(|(first, last)| (*first..=*last).contains(&port));
    let mut left: Vec<(u16, u16)> = Vec::new();
    for port in (0..=u16::MAX).filter(|port| has(ports, *port) && !has(excluded, *port)) {
        match left.last_mut() {
            Some((_, last)) if *last + 1 == port => *last = port,
            _ => left.push((port, port)),
        }
    }
    left
}

/// One change to the host, always removable.
#[derive(Debug, Clone, PartialEq)]
pub enum Change {
    Rule(Rule),
    Route { family: Family, dev: String },
    Dns { iface: String },
    /// Our file over `/etc/resolv.conf`, which is not modified.
    ResolvConf { file: String },
    /// Ports that no outgoing connection may take, because the VPN does not carry them.
    Reserved { ports: Vec<(u16, u16)> },
}

impl Change {
    fn json(&self) -> Json {
        match self {
            Change::Rule(rule) => {
                let mut out = obj! { "kind" => "rule", "family" => rule.family.number(), "priority" => rule.priority };
                if let Some(table) = rule.table {
                    out.set("table", table);
                }
                for (name, net) in [("dst", rule.to), ("src", rule.from)] {
                    if let Some(net) = net {
                        out.set(name, net.to_string());
                    }
                }
                if let Some((protocol, first, last)) = rule.sport {
                    out.set(if protocol == TCP { "tcpSport" } else { "udpSport" }, format!("{first}-{last}"));
                }
                if rule.skip_default {
                    out.set("skipDefault", true);
                }
                out
            }
            Change::Route { family, dev } => {
                obj! { "kind" => "route", "family" => family.number(), "table" => TABLE, "dev" => dev.as_str() }
            }
            Change::Dns { iface } => obj! { "kind" => "dns", "iface" => iface.as_str() },
            Change::ResolvConf { file } => obj! { "kind" => "resolvConf", "file" => file.as_str() },
            Change::Reserved { ports } => obj! { "kind" => "reserved", "ports" => show_ports(ports) },
        }
    }

    /// Only changes of the shapes this client makes may be replayed as root from the journal.
    fn from_json(value: &Json) -> Option<Change> {
        let Json::Object(fields) = value else { return None };
        let only = |names: &[&str]| fields.iter().all(|(name, _)| name == "kind" || names.contains(&name.as_str()));
        let text = |name: &str| value.get(name).and_then(Json::as_str).map(str::to_string);
        let family = match value.get("family").and_then(Json::as_i64) {
            Some(4) => Some(Family::V4),
            Some(6) => Some(Family::V6),
            _ => None,
        };
        let table = value.get("table").and_then(Json::as_i64);
        match value.get("kind")?.as_str()? {
            "dns" if only(&["iface"]) => Some(Change::Dns { iface: text("iface")? }),
            "resolvConf" if only(&["file"]) => {
                let ours = journal_path().with_file_name("resolv.conf").to_string_lossy().into_owned();
                (text("file")? == ours).then_some(Change::ResolvConf { file: ours })
            }
            "reserved" if only(&["ports"]) => Some(Change::Reserved { ports: parse_ports(&text("ports")?) }),
            "route" if only(&["family", "table", "dev"]) && table == Some(TABLE.into()) => {
                // Journals of older versions omit the family of an IPv4 route.
                Some(Change::Route { family: if value.get("family").is_none() { Family::V4 } else { family? }, dev: text("dev")? })
            }
            "rule" if only(&["family", "priority", "table", "dst", "src", "tcpSport", "udpSport", "skipDefault"]) => {
                let priority = value.get("priority")?.as_i64().filter(|p| PRIORITIES.contains(p))? as u32;
                let is_set = |name: &str| !matches!(value.get(name), None | Some(Json::Null));
                let net = |name: &str| if is_set(name) { Cidr::parse(&text(name)?).map(Some) } else { Some(None) };
                let ports = |name: &str, protocol| {
                    let (first, last) = if is_set(name) { *parse_ports(&text(name)?).first()? } else { return Some(None) };
                    Some(Some((protocol, first, last)))
                };
                Some(Change::Rule(Rule {
                    family: family?,
                    priority,
                    table: if is_set("table") { Some(table.filter(|t| [MAIN.into(), i64::from(TABLE)].contains(t))? as u32) } else { None },
                    from: net("src")?,
                    to: net("dst")?,
                    sport: ports("tcpSport", TCP)?.or(ports("udpSport", UDP)?),
                    skip_default: is_set("skipDefault"),
                }))
            }
            _ => None,
        }
    }

    fn set(&self, add: bool) -> io::Result<()> {
        match self {
            Change::Rule(rule) => rule.set(add),
            Change::Route { family, dev } => netlink::default_route(add, *family, dev, TABLE, if dev == LOOPBACK { LAST } else { 0 }),
            Change::Dns { .. } if add => Ok(()), // applied by configure_dns
            Change::Dns { iface } => {
                let _ = resolvectl(&["revert", iface]);
                Ok(())
            }
            Change::ResolvConf { file } if add => cover_resolv_conf(file),
            Change::ResolvConf { file } => {
                let _ = fs::remove_file(file);
                if is_resolv_conf_ours() {
                    // SAFETY: the path is a valid string.
                    return check(unsafe { libc::umount2(RESOLV_CONF.as_ptr(), libc::MNT_DETACH) });
                }
                Ok(())
            }
            Change::Reserved { ports } => {
                let now = parse_ports(&fs::read_to_string(RESERVED_PORTS)?);
                let all = if add { [&now[..], ports].concat() } else { without(&now, ports) };
                fs::write(RESERVED_PORTS, show_ports(&all) + "\n")
            }
        }
    }

    /// Best-effort removal: the resource may already be gone (closed TUN, earlier cleanup).
    fn undo(&self) {
        if let Err(error) = self.set(false) {
            debug(format_args!("cleanup of {self:?} skipped: {error}"));
        }
    }
}

fn check(result: libc::c_int) -> io::Result<()> {
    if result == 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
}

fn is_resolv_conf_ours() -> bool {
    fs::read_to_string("/etc/resolv.conf").is_ok_and(|text| text.starts_with(RESOLV_MARK) || text.starts_with(OLD_RESOLV_MARK))
}

/// Puts `file` over `/etc/resolv.conf` with a read-only bind mount. The original stays as it is, even after a power
/// loss, and programs that write their own version meanwhile (DHCP clients) cannot replace it.
fn cover_resolv_conf(file: &str) -> io::Result<()> {
    let file = std::ffi::CString::new(file)?;
    let mount = |flags| {
        // SAFETY: every path is a valid string and the other pointers may be null for a bind mount.
        check(unsafe { libc::mount(file.as_ptr(), RESOLV_CONF.as_ptr(), std::ptr::null(), flags, std::ptr::null()) })
    };
    mount(libc::MS_BIND)?;
    mount(libc::MS_BIND | libc::MS_REMOUNT | libc::MS_RDONLY)
}

/// systemd-resolved is configured over D-Bus, so its own tool is used. No shell is involved.
fn resolvectl(args: &[&str]) -> Result<(), String> {
    let output = Command::new("resolvectl").args(args).stdin(std::process::Stdio::null()).output();
    let output = output.map_err(|e| format!("resolvectl: {e}"))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(format!("resolvectl {}: {}", args.join(" "), String::from_utf8_lossy(&output.stderr).trim()))
    }
}

/// Changes made so far, mirrored in a journal so the next run can repair a crash. Undone on drop.
pub(crate) struct Undo {
    path: PathBuf,
    changes: Vec<Change>,
}

impl Undo {
    /// Fails before any change if crash recovery would be impossible.
    fn start(path: PathBuf) -> Result<Undo, String> {
        let undo = Undo { path, changes: Vec::new() };
        undo.write()?;
        Ok(undo)
    }

    fn write(&self) -> Result<(), String> {
        let save = || {
            if let Some(parent) = self.path.parent() {
                DirBuilder::new().recursive(true).mode(0o700).create(parent)?;
            }
            let temporary = self.path.with_extension("tmp");
            let mut file = OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&temporary)?;
            let undo = Json::Array(self.changes.iter().map(Change::json).collect());
            file.write_all(obj! { "pid" => std::process::id(), "undo" => undo }.dump().as_bytes())?;
            fs::rename(temporary, &self.path)
        };
        save().map_err(|e: io::Error| format!("Cannot write the cleanup journal {}: {e}", self.path.display()))
    }

    /// Records the change before making it: a crash in between only replays a harmless removal.
    fn apply(&mut self, change: Change) -> Result<(), String> {
        self.changes.push(change);
        self.write()?;
        let change = &self.changes[self.changes.len() - 1];
        if let Err(error) = change.set(true) {
            let is_optional_ipv6 = matches!(change, Change::Rule(rule) if rule.family == Family::V6 && rule.table != Some(TABLE));
            if is_optional_ipv6 && error.raw_os_error() == Some(libc::EAFNOSUPPORT) {
                debug("this kernel has no IPv6: there is nothing to block");
                self.changes.pop();
                return Ok(());
            }
            let text = format!("Cannot apply {}: {error}", change.json().dump());
            self.changes.pop(); // never remove an entry that was already there
            return Err(text);
        }
        Ok(())
    }

    /// The server is at another address: its rule changes, the new one first.
    fn move_server(&mut self, old: IpAddr, new: IpAddr) -> Result<(), String> {
        let old = to_server(old);
        if old == to_server(new) {
            return Ok(());
        }
        self.apply(to_server(new))?;
        if let Some(at) = self.changes.iter().position(|change| *change == old) {
            self.changes.remove(at).undo();
        }
        self.write()
    }
}

impl Drop for Undo {
    fn drop(&mut self) {
        for change in self.changes.iter().rev() {
            change.undo();
        }
        let _ = fs::remove_file(&self.path);
    }
}

/// `--cleanup`: gives the network back after a run that was killed, without connecting again.
pub fn cleanup() -> Result<(), String> {
    let path = journal_path();
    if !path.exists() {
        println!("Nothing to clean up: no run of vpn4hound-cli left changes behind.");
        return Ok(());
    }
    repair_orphans(&path)
}

/// Whether a command line is of this client: the command, its executable, or the Python client.
fn names_client(command: &str) -> bool {
    ["vpn4hound-cli", "Vpn4HoundCli", "vpn4hound_cli"].iter().any(|name| command.contains(name))
}

/// Undoes routing left by a run that died without cleanup (SIGKILL, crash, power loss).
fn repair_orphans(path: &Path) -> Result<(), String> {
    let text = match fs::read_to_string(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        other => other.ok(),
    };
    let parsed = text.and_then(|text| {
        let data = Json::parse(&text).ok()?;
        Some((data.get("pid")?.as_i64()?, data.get("undo")?.as_array()?.clone()))
    });
    let Some((pid, undo)) = parsed else {
        return Err(format!("Unreadable cleanup journal {}; inspect it, then remove it.", path.display()));
    };
    // The name guards against PID reuse.
    let command = fs::read(format!("/proc/{pid}/cmdline")).unwrap_or_default();
    let command = String::from_utf8_lossy(&command);
    if pid != i64::from(std::process::id()) && names_client(&command) {
        return Err(format!("Another vpn4hound-cli instance (pid {pid}) is active. Disconnect it first."));
    }
    for change in undo.iter().rev().filter_map(Change::from_json) {
        change.undo();
    }
    let _ = fs::remove_file(path);
    log("Removed routing left by a previous run that did not exit cleanly.");
    Ok(())
}

/// First ephemeral port: connections that this computer opens leave from it or a higher one.
fn first_ephemeral_port() -> u16 {
    let range = fs::read_to_string("/proc/sys/net/ipv4/ip_local_port_range").unwrap_or_default();
    range.split_whitespace().next().and_then(|first| first.parse().ok()).unwrap_or(32768)
}

/// The VPN transport uses the normal routes.
fn to_server(server: IpAddr) -> Change {
    let to = Some(Cidr { ip: server, prefix: if server.is_ipv4() { 32 } else { 128 } });
    Change::Rule(Rule { to, ..Rule::new(Family::of(server), 1, Some(MAIN)) })
}

/// Fail-closed policy routing for this profile. By priority:
/// 1. the VPN transport uses the normal routes;
/// 2. so do the UDP services the user chose, whose replies have no source address yet, and with `lan` everything but
///    the default route;
/// 3. new connections (no source address yet) and the tunnel's own address enter the tunnel;
/// 4. replies of the TCP services of this computer (SSH) leave the way the connection came. Their source is one of
///    its addresses and a port below the ephemeral ones, which no outgoing connection uses, or one the user chose;
/// 5. the rest enters the tunnel, or is blocked for IPv6 without a tunnel address.
///
/// The table of the tunnel has a second default route, to the loopback, where such packets are discarded. The first one
/// goes away with the interface when this process is killed, and the traffic would then leave outside the VPN, unnoticed.
/// `--cleanup` or the next start removes it. A rule or a route that prohibits would do the same, but it would also apply
/// to sockets bound to another interface, such as those of `lookup_outside`, and to the gateways of new routes.
fn network_changes(profile: &Profile, server: IpAddr, lan: bool, serve: &[Service], ephemeral: u16) -> Vec<Change> {
    let host = |ip: IpAddr| Some(Cidr { ip, prefix: if ip.is_ipv4() { 32 } else { 128 } });
    let mut rules = Vec::new();
    let mut routes = Vec::new();
    for (family, address) in [(Family::V4, Some(profile.address)), (Family::V6, profile.address6)] {
        let rule = |priority, table| Rule::new(family, priority, table);
        rules.push(rule(5, address.map(|_| TABLE)));
        if address.is_some() {
            routes.push(Change::Route { family, dev: LOOPBACK.into() });
            routes.push(Change::Route { family, dev: profile.iface.clone() });
        }
        if family == Family::V4 {
            rules.push(Rule { from: host(IpAddr::from([0u8; 4])), ..rule(3, Some(TABLE)) });
        }
        if let Some(address) = address {
            rules.push(Rule { from: host(address.ip), ..rule(3, Some(TABLE)) });
        }
        if lan {
            rules.push(Rule { skip_default: true, ..rule(2, Some(MAIN)) });
        }
        // For IPv6, a source prefix is what leaves out packets without a source address yet; two halves cover all.
        let sources: &[_] = if family == Family::V4 { &[None] } else { &[Some("::/1"), Some("8000::/1")] };
        let below = (ephemeral > 1).then_some((TCP, 1, ephemeral - 1));
        for service in below.iter().chain(serve) {
            if service.0 == UDP {
                rules.push(Rule { sport: Some(*service), ..rule(2, Some(MAIN)) });
                continue;
            }
            for source in sources {
                rules.push(Rule { from: source.and_then(Cidr::parse), sport: Some(*service), ..rule(4, Some(MAIN)) });
            }
        }
    }
    // Blocks go first. Everything else from the most to the least specific, so nothing leaves the wrong way meanwhile.
    rules.sort_by_key(|rule| (rule.table.is_some(), rule.priority));
    let udp: Vec<_> = serve.iter().filter(|service| service.0 == UDP).map(|service| (service.1, service.2)).collect();
    // Before the rules: a connection that this computer opens must not get one of those ports by chance.
    let reserved = (!udp.is_empty()).then_some(Change::Reserved { ports: udp });
    let mut changes: Vec<Change> = reserved.into_iter().chain(routes).chain(rules.into_iter().map(Change::Rule)).collect();
    changes.push(to_server(server));
    changes
}

/// DNS servers of the VPN: those of the profile, or public ones. A profile with a panel and no DNS was made when the
/// server did not offer its own: it is asked first, because only it knows the panel, and the public ones stay behind it.
fn vpn_resolvers(profile: &Profile) -> Vec<IpAddr> {
    if !profile.dns.is_empty() {
        return profile.dns.clone();
    }
    let server = profile.panel.as_ref().and_then(|_| match profile.address.network() {
        IpAddr::V4(network) => Some(IpAddr::V4((u32::from(network) + 1).into())),
        IpAddr::V6(_) => None,
    });
    server.into_iter().chain(PUBLIC).collect()
}

fn joined(servers: &[IpAddr]) -> String {
    servers.iter().map(IpAddr::to_string).collect::<Vec<_>>().join(", ")
}

/// Our `resolv.conf`: the servers of the VPN with the search domains and options of the original. `None` to keep the
/// original, whose only servers run on this computer and the profile has no others.
fn new_resolv_conf(profile: &Profile, original: &str) -> Option<String> {
    let current = nameservers(original);
    if profile.dns.is_empty() && profile.panel.is_none() && !current.is_empty() && current.iter().all(IpAddr::is_loopback) {
        return None;
    }
    let servers = vpn_resolvers(profile).into_iter().take(3).map(|ip| format!("nameserver {ip}\n"));
    let mut kept: Vec<String> =
        original.lines().filter(|line| ["search ", "domain ", "options "].iter().any(|word| line.starts_with(word))).map(String::from).collect();
    // The domain of the private network comes first, so its catalog of services is found by DNS-SD.
    if let Some(panel) = &profile.panel {
        match kept.iter_mut().find(|line| line.starts_with("search ")) {
            Some(line) if !line.split_whitespace().any(|domain| domain == panel.domain) => *line = format!("search {} {}", panel.domain, &line[7..]),
            Some(_) => {}
            None => kept.push(format!("search {}", panel.domain)),
        }
    }
    Some(format!("{RESOLV_MARK}\n") + &servers.chain(kept.into_iter().map(|line| line + "\n")).collect::<String>())
}

/// Without systemd-resolved the whole computer reads `/etc/resolv.conf`.
fn configure_resolv_conf(profile: &Profile, undo: &mut Undo) -> Result<(), String> {
    let original = fs::read_to_string("/etc/resolv.conf").unwrap_or_default();
    let Some(text) = new_resolv_conf(profile, &original) else {
        say("The DNS resolver of this computer stays in use. If it asks a server of the local network, names will not resolve: set the DNS of the profile.");
        return Ok(());
    };
    let file = undo.path.with_file_name("resolv.conf");
    let save = || {
        use std::os::unix::fs::PermissionsExt;
        fs::write(&file, text)?;
        fs::set_permissions(&file, fs::Permissions::from_mode(0o644))
    };
    let result = save().map_err(|e| e.to_string()).and_then(|()| undo.apply(Change::ResolvConf { file: file.to_string_lossy().into_owned() }));
    match result {
        Ok(()) => log(format_args!("DNS of the VPN: {}. /etc/resolv.conf is covered until the VPN ends.", joined(&vpn_resolvers(profile)))),
        Err(error) => say(format_args!("The DNS of this computer could not be changed ({error}). If its server is in the local network, names will not resolve.")),
    }
    Ok(())
}

/// Per-link DNS through systemd-resolved, or else a temporary `resolv.conf`.
fn configure_dns(profile: &Profile, undo: &mut Undo) -> Result<(), String> {
    if let Err(error) = resolvectl(&["status"]) {
        debug(format_args!("systemd-resolved is not available: {error}"));
        return configure_resolv_conf(profile, undo);
    }
    let servers: Vec<String> = vpn_resolvers(profile).iter().map(IpAddr::to_string).collect();
    let iface = profile.iface.as_str();
    undo.apply(Change::Dns { iface: iface.into() })?; // recorded first so a partial setup is always reverted
    let mut dns = vec!["dns", iface];
    dns.extend(servers.iter().map(String::as_str));
    let mut domains = vec!["domain", iface, "~."];
    domains.extend(profile.panel.as_ref().map(|panel| panel.domain.as_str()));
    [&dns[..], &domains[..], &["default-route", iface, "yes"]]
        .iter()
        .try_for_each(|args| resolvectl(args))
        .map_err(|e| format!("DNS configuration through systemd-resolved failed (the tunnel itself was not at fault): {e}"))
}

/// Where the copy of the authority of the panel is kept while the VPN runs.
pub const PANEL_CA: &str = "/run/vpn4hound-cli/panel-ca.pem";

/// Whether the client asks the private DNS of the server, the only one that knows the name of the panel.
fn knows_panel(profile: &Profile) -> bool {
    vpn_resolvers(profile).iter().any(|dns| profile.address.contains(*dns) || profile.address6.is_some_and(|net| net.contains(*dns)))
}

/// Says where the panel of the server answers, and keeps its authority where tools can use it (`curl --cacert`).
fn announce_panel(profile: &Profile) {
    let Some(panel) = &profile.panel else { return };
    let saved = {
        use std::os::unix::fs::PermissionsExt;
        fs::write(PANEL_CA, &panel.ca).and_then(|()| fs::set_permissions(PANEL_CA, fs::Permissions::from_mode(0o644)))
    };
    let host = &panel.name;
    if !knows_panel(profile) {
        say(format_args!("https://{host}/ will not open: this profile does not use the DNS of the server. Get it again with: vpn4hound-server view NAME"));
    }
    match saved {
        Ok(()) => log(format_args!("Panel of the server, while it runs: https://{host}/ (TLS 1.3, post-quantum key exchange). Its CA: {PANEL_CA}")),
        Err(error) => say(format_args!("The CA of the panel could not be saved ({error}).")),
    }
    if !Path::new(crate::trust::SYSTEM_FILE).exists() {
        say("This computer does not trust the CA of the panel, so browsers will warn. Once, in another terminal: vpn4hound-cli ca, with what vpn4hound-server ca shows.");
    }
}

/// The real network behind [`Client`].
pub struct System<'a> {
    /// Changes to the host. Declared before the TUN, so they are undone first: resolvectl still needs the interface.
    pub(crate) undo: Option<Undo>,
    pub transport: Transport,
    pub finder: Option<Finder>,
    pub stamps: Stamps,
    pub tun: File,
    pub events: &'a Telemetry,
    /// Fields added to every state line.
    pub extra: Json,
    pub started: Instant,
}

impl Link for System<'_> {
    fn now(&self) -> f64 {
        self.started.elapsed().as_secs_f64()
    }

    fn send(&mut self, datagram: &[u8]) -> io::Result<()> {
        self.transport.socket.send(datagram).map(drop)
    }

    fn write_tun(&mut self, packet: &[u8]) -> io::Result<()> {
        self.tun.write(packet).map(drop)
    }

    fn stamp(&mut self) -> u64 {
        self.stamps.next()
    }

    fn follow(&mut self, lost: bool) -> bool {
        let found = self.finder.as_mut().filter(|_| lost).and_then(|finder| finder.search(self.transport.server));
        let Some(found) = found else { return self.transport.follow() };
        let (old, new) = (self.transport.server.ip(), found.server.ip());
        if let Err(error) = self.undo.as_mut().map_or(Ok(()), |undo| undo.move_server(old, new)) {
            say(format_args!("The server may be at {new} now, but it cannot be reached: {error}"));
            return false;
        }
        log(format_args!("Trying the server at {new}"));
        self.transport = found;
        let _ = self.transport.refresh(); // its rule did not exist when it was connected
        true
    }

    fn path_mtu(&self) -> Option<i64> {
        let (mut mtu, mut size) = (0 as libc::c_int, std::mem::size_of::<libc::c_int>() as libc::socklen_t);
        let (level, option) = match self.transport.socket.peer_addr().ok()? {
            SocketAddr::V4(_) => (libc::IPPROTO_IP, libc::IP_MTU),
            SocketAddr::V6(_) => (libc::IPPROTO_IPV6, libc::IPV6_MTU),
        };
        // SAFETY: `mtu` and `size` are valid for writes of the declared size.
        let result = unsafe { libc::getsockopt(self.transport.socket.as_raw_fd(), level, option, (&raw mut mtu).cast(), &mut size) };
        (result == 0).then_some(mtu.into())
    }

    fn on_state(&mut self, status: &str, details: Json) {
        let mut line = obj! { "status" => status };
        for part in [&self.extra, &details] {
            if let Json::Object(fields) = part {
                for (name, value) in fields {
                    line.set(name, value.clone());
                }
            }
        }
        self.events.state(&line);
    }

    fn on_health(&mut self, health: Json) {
        self.events.health(&health);
    }
}

/// Forwards packets until `stop` is set.
pub fn run(client: &mut Client<System>, stop: &AtomicBool) {
    let mut buffer = vec![0u8; 65535];
    client.authenticating();
    while !stop.load(Ordering::Relaxed) {
        client.tick();
        let fds = [client.link.transport.socket.as_raw_fd(), client.link.tun.as_raw_fd()]; // the socket may be another one
        let [udp, tun] = wait_readable(fds, Duration::from_millis(500));
        for (ready, from_udp) in [(udp, true), (tun, false)] {
            if !ready {
                continue;
            }
            for _ in 0..64 {
                let read = if from_udp { client.link.transport.socket.recv(&mut buffer) } else { client.link.tun.read(&mut buffer) };
                let result = match read {
                    Ok(size) if from_udp => {
                        client.on_udp(&buffer[..size]);
                        Ok(())
                    }
                    Ok(size) => client.on_tun(&buffer[..size]),
                    Err(error) => Err(error),
                };
                match result {
                    Ok(()) => {}
                    // Drained, or the server's port is closed for now.
                    Err(e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::ConnectionRefused | io::ErrorKind::Interrupted) => {
                        client.closed_port(&e);
                        break;
                    }
                    Err(error) => {
                        debug(format_args!("packet processing failed: {error}"));
                        if !from_udp && error.raw_os_error() == Some(libc::EBADFD) {
                            std::thread::sleep(Duration::from_millis(500)); // the TUN was removed or set down by someone else
                        }
                        break;
                    }
                }
            }
        }
    }
    client.stopped();
}

/// Reserves only unused routing resources. Priority 0 keeps local sockets reachable.
fn check_routing_is_free(profile: &Profile) -> Result<(), String> {
    let explain = |e: io::Error| format!("Cannot read the routing configuration: {e}");
    for family in [Family::V4, Family::V6] {
        let rules = netlink::rules(family).map_err(explain)?;
        if rules.iter().any(|(priority, _)| PRIORITIES.contains(&i64::from(*priority))) {
            return Err("Routing priorities 1–5 are already in use. Disconnect the other policy VPN first.".into());
        }
        let used = rules.iter().any(|(_, table)| *table == TABLE) || netlink::route_count(family, TABLE).map_err(explain)? > 0;
        if used && (family == Family::V4 || profile.address6.is_some()) {
            return Err("Routing table 51820 is already in use.".into());
        }
    }
    Ok(())
}

/// `lan` keeps the local networks reachable outside the tunnel, and `serve` the services of this computer.
pub fn connect(profile: &Profile, protocol: u8, lan: bool, serve: &[Service]) -> Result<(), String> {
    if !is_root() {
        return Err("The VPN requires root for the TUN and temporary routes.".into());
    }
    let journal = journal_path();
    repair_orphans(&journal)?;
    check_routing_is_free(profile)?;
    let mut stamps = stamps(profile);
    let transport = transport::open(profile, &mut stamps)?;
    let known = nameservers(&fs::read_to_string("/etc/resolv.conf").unwrap_or_default());
    let finder = Finder::start(profile, move |host, port| transport::lookup_outside(host, port, &known));
    handle_signals();
    let undo = Undo::start(journal)?;
    let addresses: Vec<_> = [Some(profile.address), profile.address6].into_iter().flatten().collect();
    let tun = tun::open(&profile.iface, &addresses, profile.mtu)?;
    let mut undo = undo; // on an error, dropped before the TUN
    // `iif lo` selects locally generated packets. Forwarded packets keep main routing: a same-host
    // server's private gateway must reach the WAN without re-entering this TUN.
    for change in network_changes(profile, transport.server.ip(), lan, serve, first_ephemeral_port()) {
        let is_for_replies = matches!(&change, Change::Rule(rule) if rule.sport.is_some());
        match undo.apply(change) {
            Err(error) if is_for_replies => say(format_args!("{error}. Connections to this computer, such as SSH, will not work while the VPN is on.")),
            other => other?,
        }
    }
    configure_dns(profile, &mut undo)?;
    announce_panel(profile);
    let events = Telemetry::start();
    let extra = obj! { "fullTunnel" => true };
    let link = System { undo: Some(undo), transport, finder, stamps, tun, events: &events, extra, started: Instant::now() };
    let mut client = Client::new(profile.clone(), protocol, dead_after(), link);
    run(&mut client, &STOP);
    drop(client); // undoes the changes to the host
    events.close();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config;

    fn profile() -> Profile {
        config::validate(&config::tests::sample()).unwrap()
    }

    #[test]
    fn a_running_client_is_known_by_any_of_its_names() {
        for command in ["vpn4hound-cli\0phone.json", "/usr/bin/Vpn4HoundCli\0phone.json", "python3\0-m\0vpn4hound_cli"] {
            assert!(names_client(command), "{command}");
        }
        assert!(!names_client("vpn4hound-server\0up") && !names_client(""));
    }

    #[test]
    fn only_the_dns_of_the_server_knows_the_panel() {
        let mut profile = profile();
        profile.address = Cidr::parse("10.77.0.9/24").unwrap();
        profile.dns = vec!["1.1.1.1".parse().unwrap()];
        assert!(!knows_panel(&profile));
        profile.dns = vec!["10.77.0.1".parse().unwrap()];
        assert!(knows_panel(&profile));
    }

    fn scratch(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("vpn4h-journal-{}-{name}/undo.json", std::process::id()))
    }

    #[test]
    fn every_family_is_routed_or_blocked() {
        let (v4, v6): (IpAddr, IpAddr) = ("192.0.2.1".parse().unwrap(), "2001:db8::1".parse().unwrap());
        let rest = |family, table| Change::Rule(Rule::new(family, 5, table));
        let transport = |net| {
            let to = Cidr::parse(net);
            Change::Rule(Rule { to, ..Rule::new(Family::of(to.unwrap().ip), 1, Some(MAIN)) })
        };
        let mut profile = profile();
        let changes = network_changes(&profile, v4, false, &[], 32768);
        for expected in [rest(Family::V6, None), rest(Family::V4, Some(TABLE)), transport("192.0.2.1/32")] {
            assert!(changes.contains(&expected), "{expected:?}");
        }
        assert!(network_changes(&profile, v6, false, &[], 32768).contains(&transport("2001:db8::1/128")));
        profile.address6 = Cidr::parse("fd77::2/64");
        let changes = network_changes(&profile, v4, true, &[(UDP, 5353, 5353), (TCP, 40000, 40010)], 32768);
        assert!(changes.contains(&rest(Family::V4, Some(TABLE))) && changes.contains(&rest(Family::V6, Some(TABLE))));
        for change in changes {
            assert_eq!(Change::from_json(&change.json()), Some(change));
        }
    }

    #[test]
    fn only_replies_and_the_chosen_networks_leave_outside() {
        let outside = |lan, ephemeral| {
            let changes = network_changes(&profile(), "192.0.2.1".parse().unwrap(), lan, &[], ephemeral);
            let rules = changes.into_iter().filter_map(|change| if let Change::Rule(rule) = change { Some(rule) } else { None });
            rules.filter(|rule| rule.table == Some(MAIN) && rule.to.is_none()).collect::<Vec<_>>()
        };
        let replies = outside(false, 32768);
        assert!(replies.len() == 3 && replies.iter().all(|rule| rule.priority == 4 && rule.sport == Some((TCP, 1, 32767))));
        assert!(outside(false, 1).is_empty()); // every port may be ephemeral
        assert!(outside(true, 1).iter().all(|rule| rule.skip_default && rule.priority == 2));
    }

    #[test]
    fn chosen_services_answer_outside_and_their_udp_ports_are_reserved() {
        let serve = parse_services("40000, 5353/udp,60000-60010/udp").unwrap();
        assert_eq!(serve, [(TCP, 40000, 40000), (UDP, 5353, 5353), (UDP, 60000, 60010)]);
        for bad in ["", "x", "0", "5-4", "80/icmp", "70000", "80,,90"] {
            assert!(parse_services(bad).is_err(), "{bad}");
        }
        let changes = network_changes(&profile(), "192.0.2.1".parse().unwrap(), false, &serve, 32768);
        assert_eq!(changes[0], Change::Reserved { ports: vec![(5353, 5353), (60000, 60010)] });
        let rules: Vec<_> = changes.iter().filter_map(|change| if let Change::Rule(rule) = change { rule.sport.map(|sport| (rule.priority, sport)) } else { None }).collect();
        assert!(rules.contains(&(2, (UDP, 60000, 60010))) && rules.contains(&(4, (TCP, 40000, 40000))));
        assert!(rules.iter().all(|(priority, sport)| (*priority == 2) == (sport.0 == UDP)));

        let now = parse_ports("80,5353-5354,60000-60010\n");
        assert_eq!(show_ports(&without(&now, &[(5353, 5353), (60000, 60010)])), "80-80,5354-5354");
        assert_eq!(without(&parse_ports("65535"), &[]), [(65535, 65535)]);
        assert_eq!(show_ports(&parse_ports("\n")), "");
    }

    #[test]
    fn the_resolver_is_replaced_unless_it_runs_here() {
        let original = "# router\nnameserver 192.168.1.1\nsearch home.example\noptions edns0\n";
        let mut profile = profile();
        profile.dns = vec![];
        let text = new_resolv_conf(&profile, original).unwrap();
        assert_eq!(text, format!("{RESOLV_MARK}\nnameserver 1.1.1.1\nnameserver 9.9.9.9\nsearch home.example\noptions edns0\n"));
        assert!(new_resolv_conf(&profile, "").is_some() && new_resolv_conf(&profile, "nameserver 127.0.0.1\n").is_none());
        profile.dns = vec!["10.77.0.1".parse().unwrap()];
        assert!(new_resolv_conf(&profile, "nameserver 127.0.0.1\n").unwrap().contains("\nnameserver 10.77.0.1\n"));
        let ca = wsbuilder::pki::CertificateAuthority::create("Panel").unwrap().certificate_pem().to_string();
        profile.panel = Some(vpn4hound_common::profile::Panel { name: "panel.home.arpa".into(), domain: "home.arpa".into(), ca });
        assert!(new_resolv_conf(&profile, original).unwrap().contains("\nsearch home.arpa home.example\n"), "the private domain comes first");
        assert!(new_resolv_conf(&profile, "").unwrap().ends_with("search home.arpa\n"));
        profile.address = Cidr::parse("10.77.0.9/24").unwrap();
        profile.dns = vec![];
        let old = new_resolv_conf(&profile, "nameserver 127.0.0.1\n").unwrap();
        assert!(old.contains("nameserver 10.77.0.1\nnameserver 1.1.1.1\n"), "an older profile asks the server first: {old}");
    }

    #[test]
    fn foreign_journal_entries_are_never_replayed() {
        for text in [
            r#"{"kind":"rule","family":4,"priority":0,"table":255}"#, r#"{"kind":"rule","family":4,"priority":6}"#,
            r#"{"kind":"rule","family":5,"priority":1}"#, r#"{"kind":"rule","family":4,"priority":1,"table":99}"#,
            r#"{"kind":"rule","family":4,"priority":1,"command":"x"}"#, r#"{"kind":"rule","family":4,"priority":4,"tcpSport":"x"}"#,
            r#"{"kind":"rule","family":4,"priority":1,"dst":"x"}"#, r#"{"kind":"route","table":254,"dev":"eth0"}"#,
            r#"{"kind":"route","table":51820,"dev":5}"#, r#"{"kind":"dns"}"#, r#"{"kind":"resolvConf","file":"/etc/passwd"}"#, r#"{"kind":"exec"}"#, "[]", "null",
        ] {
            assert_eq!(Change::from_json(&Json::parse(text).unwrap()), None, "{text}");
        }
        // Written by the Python client.
        let old = Json::parse(r#"{"kind":"route","table":51820,"dev":"vpn4h1"}"#).unwrap();
        assert_eq!(Change::from_json(&old), Some(Change::Route { family: Family::V4, dev: "vpn4h1".into() }));
    }

    #[test]
    fn the_journal_is_private_and_its_errors_stop_the_start() {
        use std::os::unix::fs::PermissionsExt;
        let path = scratch("private");
        let undo = Undo::start(path.clone()).unwrap();
        assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
        drop(undo);
        assert!(!path.exists() && repair_orphans(&path).is_ok());
        fs::write(&path, "{").unwrap();
        assert!(repair_orphans(&path).unwrap_err().contains("Unreadable") && path.exists());
        fs::write(&path, r#"{"pid": 999999999, "undo": [{"kind": "exec"}]}"#).unwrap();
        assert!(repair_orphans(&path).is_ok() && !path.exists());
    }
}

//! The isolated network of the server: a namespace with the TUN and its NAT, joined to the host by a private
//! link. The host keeps its default route, policy rules and DNS. What is created is journalled first, so a
//! crashed run can be cleaned up without touching anything else.

use std::fs::{self, File};
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::Duration;

use vpn4hound_common::net::{default_interface, Cidr};
use vpn4hound_common::{netlink, tun};
use wsbuilder::{obj, Json};

use crate::events::{emit, Level};
use crate::files::{home, int, items, read_object, remove_if_exists, run_dir, text, token, write_json};
use crate::tunnel::config::{network, nth};
use crate::Res;

const FORWARD: [(&str, &str); 2] = [("4", "/proc/sys/net/ipv4/ip_forward"), ("6", "/proc/sys/net/ipv6/conf/all/forwarding")];

/// Runs a system tool without a shell and returns its output.
pub fn run(command: &[&str]) -> Res<String> {
    let (program, arguments) = command.split_first().ok_or("Empty command.")?;
    let output = Command::new(program).args(arguments).output().map_err(|e| format!("Cannot run {program}: {e}"))?;
    if !output.status.success() {
        return Err(format!("{}: {}", command.join(" "), String::from_utf8_lossy(&output.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Runs `work` in a thread moved to the network namespace; this thread stays where it is.
pub fn inside<T: Send>(namespace: &str, work: impl FnOnce() -> Res<T> + Send) -> Res<T> {
    inside_of(&open(namespace)?, work)
}

/// A handle of the network namespace: it still enters the namespace after its name is removed, while sockets
/// opened there keep it alive.
pub fn open(namespace: &str) -> Res<File> {
    File::open(namespace_path(namespace)).map_err(|e| format!("Cannot open the server network: {e}"))
}

/// [`inside`] with a handle from [`open`].
pub fn inside_of<T: Send>(handle: &File, work: impl FnOnce() -> Res<T> + Send) -> Res<T> {
    let enter = move || {
        // SAFETY: `handle` is an open namespace descriptor; only this short-lived thread changes namespace.
        if unsafe { libc::setns(handle.as_raw_fd(), libc::CLONE_NEWNET) } != 0 {
            return Err(format!("Cannot enter the server network: {}", std::io::Error::last_os_error()));
        }
        work()
    };
    std::thread::scope(|scope| scope.spawn(enter).join()).unwrap_or_else(|_| Err("A network task failed.".into()))
}

/// Brings a thread born inside [`inside`] back to the network of this computer. The HTTP/3 listener creates its workers
/// together with its socket, and what the panel does (services, routes, downloads) belongs out of the VPN.
pub fn leave() -> Res<()> {
    thread_local!(static IS_HOME: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
    if IS_HOME.get() {
        return Ok(());
    }
    let explain = |e: std::io::Error| format!("Cannot tell the network of this thread: {e}");
    let id = |path: &str| fs::metadata(path).map(|meta| std::os::unix::fs::MetadataExt::ino(&meta)).map_err(explain);
    // The first thread of the process never enters another network.
    let home = "/proc/self/ns/net";
    if id("/proc/thread-self/ns/net")? != id(home)? {
        let handle = File::open(home).map_err(explain)?;
        // SAFETY: an open namespace descriptor; the sockets of this thread keep working.
        if unsafe { libc::setns(handle.as_raw_fd(), libc::CLONE_NEWNET) } != 0 {
            return Err(format!("Cannot leave the server network: {}", std::io::Error::last_os_error()));
        }
    }
    IS_HOME.set(true);
    Ok(())
}

fn namespace_path(name: &str) -> PathBuf {
    Path::new("/run/netns").join(name)
}

fn is_ours(name: &str, prefix: &str) -> bool {
    name.strip_prefix(prefix).is_some_and(|id| id.len() == 8 && id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))
}

/// Namespace of the running server. There is no fallback to the host network.
pub fn active() -> Res<String> {
    crate::tunnel::server::live_status()
        .filter(|status| is_server_process(int(status, "pid", 0))) // the network of a server that died is about to be removed
        .map(|status| text(&status, "network_namespace").to_string())
        .filter(|name| is_ours(name, "v4hs-") && namespace_path(name).exists())
        .ok_or_else(|| "Start the server listener first and wait until it is ready. MITM never runs in the host network.".into())
}

fn is_up(value: &Json) -> bool {
    !items(value, "flags").iter().any(|flag| matches!(flag.as_str(), Some("linkdown" | "dead")))
}

/// Interface of the best default route in the main table.
pub fn uplink(family: char) -> Res<String> {
    let option = format!("-{family}");
    let output = run(&["ip", "-j", &option, "route", "show", "table", "main", "default"])?;
    let routes = Json::parse(if output.trim().is_empty() { "[]" } else { &output }).map_err(|_| "Unexpected output of ip route.")?;
    let mut best: Option<(i64, String)> = None;
    for route in routes.as_array().into_iter().flatten() {
        if !matches!(text(route, "type"), "" | "unicast") || !is_up(route) {
            continue;
        }
        let hops = items(route, "nexthops");
        for hop in if hops.is_empty() { std::slice::from_ref(route) } else { hops } {
            let (device, metric) = (text(hop, "dev"), int(route, "metric", 0));
            if !device.is_empty() && is_up(hop) && best.as_ref().is_none_or(|(least, _)| metric < *least) {
                best = Some((metric, device.to_string()));
            }
        }
    }
    best.map(|(_, device)| device)
        .ok_or_else(|| format!("No usable IPv{family} default gateway in table main. Connect the server's uplink before starting it."))
}

/// Tagged iptables rules and forwarding switches of one network namespace.
#[derive(Default)]
struct Nat {
    /// Exact commands that remove what was added.
    undo: Vec<Vec<String>>,
    /// Previous values of the forwarding switches.
    forwarding: Vec<(&'static str, String)>,
}

impl Nat {
    fn rule(&mut self, binary: &str, table: &str, chain: &str, rule: &[&str]) -> Res<()> {
        let command = |action| [&[binary, "-w", "-t", table, action, chain], rule, &["-m", "comment", "--comment", "vpn4hound"]].concat();
        run(&command("-I"))?;
        self.undo.push(command("-D").into_iter().map(String::from).collect());
        Ok(())
    }

    /// Masquerades `subnet`, which arrives through `inner`, out of `outer`.
    fn add(&mut self, subnet: &Cidr, inner: &str, outer: &str) -> Res<()> {
        let (binary, (family, switch)) = if subnet.is_ipv4() { ("iptables", FORWARD[0]) } else { ("ip6tables", FORWARD[1]) };
        let previous = fs::read_to_string(switch).map_err(|e| format!("Cannot read {switch}: {e}"))?;
        self.forwarding.push((family, previous.trim().to_string()));
        fs::write(switch, "1").map_err(|e| format!("Cannot enable IP forwarding: {e}"))?;
        let net = subnet.to_string();
        self.rule(binary, "nat", "POSTROUTING", &["-s", &net, "-o", outer, "-j", "MASQUERADE"])?;
        self.rule(binary, "filter", "FORWARD", &["-i", inner, "-s", &net, "-o", outer, "-j", "ACCEPT"])?;
        let replies = ["-i", outer, "-o", inner, "-d", &net, "-m", "conntrack", "--ctstate", "RELATED,ESTABLISHED", "-j", "ACCEPT"];
        self.rule(binary, "filter", "FORWARD", &replies)
    }

    /// Makes the rules for `old` be for `new`. The new ones go first; if one fails, nothing changes.
    fn move_uplink(&mut self, binary: &str, old: &str, new: &str) -> Res<()> {
        let mut added: Vec<(usize, Vec<String>)> = Vec::new();
        for (at, rule) in self.undo.iter().enumerate().filter(|(_, rule)| rule[0] == binary) {
            let moved = retarget(rule, old, new);
            if moved == *rule {
                continue;
            }
            if let Err(error) = run(&with_action(&moved, "-I")) {
                for (_, rule) in &added {
                    let _ = run(&with_action(rule, "-D"));
                }
                return Err(error);
            }
            added.push((at, moved));
        }
        for (at, rule) in added {
            let _ = run(&with_action(&std::mem::replace(&mut self.undo[at], rule), "-D"));
        }
        Ok(())
    }

    fn remove(&mut self) {
        for command in self.undo.drain(..).rev() {
            let _ = run(&command.iter().map(String::as_str).collect::<Vec<_>>());
        }
        restore_forwarding(self.forwarding.drain(..));
    }
}

/// A recorded rule with another action instead of its deletion.
fn with_action<'a>(rule: &'a [String], action: &'a str) -> Vec<&'a str> {
    rule.iter().map(|word| if word == "-D" { action } else { word.as_str() }).collect()
}

/// The same rule for another interface.
fn retarget(rule: &[String], old: &str, new: &str) -> Vec<String> {
    let mut rule = rule.to_vec();
    for at in 1..rule.len() {
        if matches!(rule[at - 1].as_str(), "-i" | "-o") && rule[at] == old {
            rule[at] = new.into();
        }
    }
    rule
}

/// Whether something else on this computer, such as Docker or libvirt, needs the forwarding: there are bridges, or
/// forwarding rules that are not ours. Called without ours in place.
fn is_forwarding_shared(family: &str) -> bool {
    let binary = if family == "4" { "iptables" } else { "ip6tables" };
    run(&["ip", "-o", "link", "show", "type", "bridge"]).is_ok_and(|bridges| !bridges.trim().is_empty())
        || run(&[binary, "-w", "-S", "FORWARD"]).is_ok_and(|rules| rules.lines().any(|rule| rule.starts_with("-A")))
}

fn restore_forwarding(values: impl IntoIterator<Item = (&'static str, String)>) {
    for (family, value) in values {
        if let Some((_, switch)) = FORWARD.iter().find(|(name, _)| *name == family && matches!(value.as_str(), "0" | "1")) {
            if value == "0" && is_forwarding_shared(family) {
                println!("IPv{family} forwarding stays on: other networks of this computer use it.");
                continue;
            }
            let _ = fs::write(switch, value);
        }
    }
}

fn journal_path() -> PathBuf {
    run_dir().join("network-owned.json")
}

pub fn is_server_process(pid: i64) -> bool {
    pid > 0
        && pid != i64::from(std::process::id())
        && fs::read(format!("/proc/{pid}/cmdline")).is_ok_and(|raw| String::from_utf8_lossy(&raw).to_ascii_lowercase().contains("vpn4hound"))
}

/// Removes only what a dead server recorded as its own. True if there was something.
pub fn recover() -> Res<bool> {
    let owned = read_object(&journal_path());
    if is_server_process(int(&owned, "pid", 0)) {
        return Err("Another Vpn4hound server still owns its isolated network; stop it first.".into());
    }
    for rule in items(&owned, "hostRules") {
        let words: Vec<&str> = rule.as_array().into_iter().flatten().filter_map(Json::as_str).collect();
        // Only deletions of rules with our comment are run; anything else in the file is ignored.
        let tagged = words.ends_with(&["-m", "comment", "--comment", "vpn4hound"]);
        if tagged && matches!(words[0], "iptables" | "ip6tables") && words.contains(&"-D") {
            let _ = run(&words);
        }
    }
    let previous = owned.get("forwarding").cloned().unwrap_or(Json::Null);
    restore_forwarding(FORWARD.map(|(family, _)| (family, text(&previous, family).to_string())));
    let (link, namespace) = (text(&owned, "hostLink"), text(&owned, "namespace"));
    if is_ours(link, "v4hh") {
        let _ = run(&["ip", "link", "del", link]);
    }
    if is_ours(namespace, "v4hs-") {
        let _ = run(&["ip", "netns", "del", namespace]);
    }
    let _ = remove_if_exists(&inspection_journal()); // its rules went away with the namespace
    remove_if_exists(&journal_path()).map_err(|e| format!("Cannot clear the network journal: {e}"))?;
    Ok(!link.is_empty())
}

/// What an inspection process redirects inside the namespace: its pid and the commands that undo it.
pub fn inspection_journal() -> PathBuf {
    run_dir().join("mitm-owned.json")
}

/// What the server made in the network of the host.
struct Owned {
    namespace: String,
    host_link: String,
    nat: Nat,
}

impl Owned {
    /// Written before creation too: deleting a name that never existed is harmless.
    fn journal(&self) -> Res<()> {
        let rules: Vec<Json> = self.nat.undo.iter().map(|rule| Json::Array(rule.iter().map(|word| word.as_str().into()).collect())).collect();
        let mut forwarding = Json::object();
        for (family, value) in &self.nat.forwarding {
            forwarding.set(family, value.as_str());
        }
        let owned = obj! {
            "pid" => i64::from(std::process::id()), "namespace" => self.namespace.as_str(), "hostLink" => self.host_link.as_str(),
            "hostRules" => rules, "forwarding" => forwarding, "home" => home().to_string_lossy().into_owned(),
        };
        write_json(&journal_path(), &owned)
    }
}

/// What `Guard` found and repaired.
#[derive(Default, Clone)]
struct Health {
    /// Interfaces that the traffic leaves through.
    wan: String,
    wan6: Option<String>,
    /// Times that rules or the forwarding had to be put back.
    restored: i64,
    error: String,
    /// An inspection process died and its redirection was removed.
    inspection_lost: bool,
}

/// Puts back the rules that a firewall reload removes, moves them when the default route changes, and removes the redirection of an inspection that died,
/// which would leave the clients without TCP.
struct Guard {
    health: Arc<Mutex<Health>>,
    /// Dropping it ends the thread.
    alive: Option<Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

const INSPECTION_CHECK: Duration = Duration::from_secs(2);
const RULES_CHECK: u32 = 5; // in inspection checks

fn lock<T>(value: &Mutex<T>) -> MutexGuard<'_, T> {
    value.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Guard {
    fn start(owned: Arc<Mutex<Owned>>, health: Health) -> Res<Guard> {
        let health = Arc::new(Mutex::new(health));
        let (alive, ended) = channel();
        let theirs = health.clone();
        let work = move || watch(&owned, &ended, &theirs);
        let thread = std::thread::Builder::new().name("guard".into()).spawn(work).map_err(|e| format!("Cannot watch the firewall: {e}"))?;
        Ok(Guard { health, alive: Some(alive), thread: Some(thread) })
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        self.alive = None;
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn watch(owned: &Mutex<Owned>, ended: &Receiver<()>, health: &Mutex<Health>) {
    let namespace = lock(owned).namespace.clone();
    let mut round = 0;
    while ended.recv_timeout(INSPECTION_CHECK) == Err(RecvTimeoutError::Timeout) {
        round += 1;
        if let Some(lost) = check_inspection(&namespace) {
            lock(health).inspection_lost = lost;
        }
        if let Err(error) = follow_uplink(owned, health, round % RULES_CHECK == 0) {
            eprintln!("The VPN cannot follow the new connection of this computer yet: {error}");
        }
        if round % RULES_CHECK != 0 {
            continue;
        }
        let result = put_back(&lock(owned).nat);
        let mut health = lock(health);
        match result {
            Ok(0) => health.error.clear(),
            Ok(count) => {
                health.error.clear();
                health.restored += 1;
                eprintln!("Another program removed {count} firewall setting(s) of the VPN; they are in place again.");
                emit("vpn", Level::Warning, "network.restored", obj! { "dropped" => count });
            }
            Err(error) if health.error != error => {
                eprintln!("The firewall rules of the VPN are missing and cannot be put back: {error}");
                health.error = error;
            }
            Err(_) => {}
        }
    }
}

/// Moves the rules to the interface of the default route when it changes, as from the cable to the Wi-Fi. Without any
/// default route they stay. `all` also checks IPv6, which needs a process.
fn follow_uplink(owned: &Mutex<Owned>, health: &Mutex<Health>, all: bool) -> Res<()> {
    let (wan, wan6) = { let health = lock(health); (health.wan.clone(), health.wan6.clone()) };
    let routes = fs::read_to_string("/proc/net/route").unwrap_or_default();
    let is_another = default_interface(&routes).is_some_and(|now| now != wan);
    let found = [is_another.then_some(('4', wan)), wan6.filter(|_| all).map(|wan6| ('6', wan6))];
    for (family, old) in found.into_iter().flatten() {
        let Some(new) = uplink(family).ok().filter(|new| *new != old) else { continue };
        let mut owned = lock(owned);
        owned.nat.move_uplink(if family == '4' { "iptables" } else { "ip6tables" }, &old, &new)?;
        owned.journal()?;
        println!("The default IPv{family} route changed from {old} to {new}; the VPN follows it.");
        emit("vpn", Level::Info, "network.uplink", obj! { "state" => new.as_str() });
        let mut health = lock(health);
        if family == '4' { health.wan = new } else { health.wan6 = Some(new) }
    }
    Ok(())
}

/// Adds the rules that are missing and turns forwarding on again. Returns how many things it repaired.
fn put_back(nat: &Nat) -> Res<i64> {
    let mut count = 0;
    for rule in &nat.undo {
        if run(&with_action(rule, "-C")).is_err() {
            run(&with_action(rule, "-I"))?;
            count += 1;
        }
    }
    let is_used = |family: &str| nat.forwarding.iter().any(|(used, _)| *used == family);
    for (_, switch) in FORWARD.iter().filter(|(family, _)| is_used(family)) {
        if fs::read_to_string(switch).is_ok_and(|value| value.trim() == "0") {
            fs::write(switch, "1").map_err(|e| format!("Cannot enable IP forwarding: {e}"))?;
            count += 1;
        }
    }
    Ok(count)
}

/// `None` without a recorded inspection; otherwise whether it had died, in which case its rules are removed.
fn check_inspection(namespace: &str) -> Option<bool> {
    let owned = read_object(&inspection_journal());
    let pid = int(&owned, "pid", 0);
    if pid == 0 {
        return None;
    }
    if is_server_process(pid) {
        return Some(false);
    }
    let _ = inside(namespace, || {
        for rule in items(&owned, "rules") {
            let words: Vec<&str> = rule.as_array().into_iter().flatten().filter_map(Json::as_str).collect();
            if words.first() == Some(&"iptables") && words.contains(&"-D") && words.ends_with(&["--comment", "vpn4hound-mitm"]) {
                let _ = run(&words);
            }
        }
        Ok(())
    });
    let _ = remove_if_exists(&inspection_journal());
    eprintln!("The HTTPS inspection ended without cleaning up. Its redirection was removed: traffic passes without inspection.");
    emit("vpn", Level::Error, "mitm.lost", Json::object());
    Some(true)
}

fn overlap(a: &Cidr, b: &Cidr) -> bool {
    a.contains(b.network()) || b.contains(a.network())
}

/// A small network that no route of the host nor the VPN uses.
fn transit(vpn: &Cidr) -> Res<Cidr> {
    let (family, pools, prefix) = if vpn.is_ipv4() {
        ("-4", &["172.31.252.0/22", "10.255.252.0/22", "192.168.252.0/22"][..], 30)
    } else {
        ("-6", &["fd00:ffff:fc00::/118"][..], 126)
    };
    let output = run(&["ip", "-j", family, "route", "show", "table", "all"])?;
    let routes = Json::parse(if output.trim().is_empty() { "[]" } else { &output }).map_err(|_| "Unexpected output of ip route.")?;
    let used = routes.as_array().into_iter().flatten().filter_map(|route| Cidr::parse(text(route, "dst")));
    let used: Vec<Cidr> = used.filter(|net| net.prefix > 0).chain([*vpn]).collect();
    pools
        .iter()
        .filter_map(|pool| Cidr::parse(pool))
        .flat_map(|pool| (0..256).map(move |n| Cidr { ip: nth(&pool, n * 4), prefix }))
        .find(|candidate| !used.iter().any(|net| overlap(candidate, net)))
        .ok_or_else(|| "No unused transit subnet is available for the isolated server.".into())
}

fn subnet(server: &Json, name: &str, address: &str) -> Res<Cidr> {
    network(text(server, name))
        .filter(|net| nth(net, 1).to_string() == text(server, address))
        .ok_or_else(|| "Invalid server subnet or address.".to_string())
}

/// The running network; dropping it removes everything it created.
pub struct Network {
    pub name: String,
    host_link: String,
    transit: Cidr,
    transit6: Option<Cidr>,
    ipv6_reason: String,
    owned: Arc<Mutex<Owned>>,
    guard: Option<Guard>,
}

impl Network {
    /// Creates the network and its TUN.
    pub fn create(server: &Json) -> Res<(Network, File)> {
        let vpn = subnet(server, "subnet", "server_ip")?;
        let vpn6 = (!text(server, "subnet6").is_empty()).then(|| subnet(server, "subnet6", "server_ip6")).transpose()?;
        // The uplink is read before any link exists.
        let wan = uplink('4')?;
        let (wan6, ipv6_reason) = match vpn6.map(|_| uplink('6')) {
            None => (None, "not configured".to_string()),
            Some(Ok(device)) => (Some(device), String::new()),
            Some(Err(reason)) => (None, reason), // IPv4 still works
        };
        let id = token(4);
        let (name, host_link) = (format!("v4hs-{id}"), format!("v4hh{id}"));
        let owned = Owned { namespace: name.clone(), host_link: host_link.clone(), nat: Nat::default() };
        let mut network = Network {
            name,
            host_link,
            transit: transit(&vpn)?,
            transit6: vpn6.as_ref().map(transit).transpose()?,
            ipv6_reason,
            owned: Arc::new(Mutex::new(owned)),
            guard: None,
        };
        // From here on an error drops `network`, which removes what was made.
        let tun = network.up(server, vpn, vpn6, &format!("v4hp{id}"), Health { wan, wan6, ..Health::default() })?;
        Ok((network, tun))
    }

    fn up(&mut self, server: &Json, vpn: Cidr, vpn6: Option<Cidr>, peer_link: &str, health: Health) -> Res<File> {
        lock(&self.owned).journal()?;
        run(&["ip", "netns", "add", &self.name])?;
        run(&["ip", "link", "add", &self.host_link, "type", "veth", "peer", "name", peer_link])?;
        run(&["ip", "link", "set", peer_link, "netns", &self.name])?;
        let links: Vec<Cidr> = [Some(self.transit), self.transit6].into_iter().flatten().collect();
        let side = |net: &Cidr, n| Cidr { ip: nth(net, n), prefix: net.prefix };
        let explain = |e: std::io::Error| format!("Cannot configure the server network: {e}");
        for net in &links {
            netlink::add_address(&self.host_link, side(net, 1)).map_err(explain)?;
        }
        netlink::set_link_up(&self.host_link, None).map_err(explain)?;
        let tun = inside(&self.name, || {
            netlink::set_link_up("lo", None).map_err(explain)?;
            for net in &links {
                netlink::add_address(peer_link, side(net, 2)).map_err(explain)?;
            }
            netlink::set_link_up(peer_link, None).map_err(explain)?;
            for net in &links {
                let family = if net.is_ipv4() { "-4" } else { "-6" };
                run(&["ip", family, "route", "add", "default", "via", &nth(net, 1).to_string(), "dev", peer_link])?;
            }
            let addresses: Vec<Cidr> = [Some(vpn), vpn6].into_iter().flatten().map(|net| side(&net, 1)).collect();
            let (iface, mtu) = (text(server, "iface"), int(server, "mtu", 1380) as u32);
            let tun = tun::open(iface, &addresses, mtu)?;
            // These rules vanish with the namespace.
            let mut nat = Nat::default();
            nat.add(&vpn, iface, peer_link)?;
            vpn6.map_or(Ok(()), |net| nat.add(&net, iface, peer_link))?;
            Ok(tun)
        })?;
        let mut owned = lock(&self.owned);
        owned.nat.add(&self.transit, &self.host_link, &health.wan)?;
        if let (Some(net), Some(wan)) = (&self.transit6, &health.wan6) {
            owned.nat.add(net, &self.host_link, wan)?;
        }
        owned.journal()?;
        drop(owned);
        self.guard = Some(Guard::start(self.owned.clone(), health)?);
        Ok(tun)
    }

    pub fn details(&self) -> Json {
        let health = self.guard.as_ref().map(|guard| lock(&guard.health).clone()).unwrap_or_default();
        let egress = match (&self.transit6, &health.wan6) {
            (None, _) => "disabled",
            (_, Some(_)) => "nat66",
            _ => "unsupported",
        };
        let show = |net: &Cidr| Json::from(net.to_string());
        obj! {
            "wan" => health.wan.as_str(), "hostLink" => self.host_link.as_str(), "transitSubnet" => show(&self.transit), "routeTable" => "main",
            "firewall" => obj! { "restored" => health.restored, "error" => health.error }, "inspectionLost" => health.inspection_lost,
            "ipv6" => obj! {
                "configured" => self.transit6.is_some(), "egress" => egress, "reason" => self.ipv6_reason.as_str(),
                "wan" => health.wan6.clone().map_or(Json::Null, Json::from), "transitSubnet" => self.transit6.as_ref().map_or(Json::Null, show),
            },
        }
    }
}

impl Drop for Network {
    fn drop(&mut self) {
        self.guard = None; // or it would put the rules back
        lock(&self.owned).nat.remove();
        let _ = run(&["ip", "link", "del", &self.host_link]);
        let _ = run(&["ip", "netns", "del", &self.name]);
        let _ = remove_if_exists(&inspection_journal());
        let _ = remove_if_exists(&journal_path());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::Sandbox;

    #[test]
    fn only_recorded_names_and_tagged_rules_are_cleaned() {
        assert!(is_ours("v4hs-0123abcd", "v4hs-"));
        for name in ["v4hs-", "v4hs-0123ABCD", "eth0", "v4hs-0123abcd/..", "v4hs-0123abcde"] {
            assert!(!is_ours(name, "v4hs-"), "{name}");
        }
        let sandbox = Sandbox::new();
        assert!(!recover().unwrap());
        let marker = sandbox.root.join("ran");
        let evil = Json::Array(["touch", marker.to_str().unwrap(), "-D", "-m", "comment", "--comment", "vpn4hound"].map(Json::from).into());
        write_json(&journal_path(), &obj! { "pid" => 999_999_999, "hostRules" => vec![evil], "hostLink" => "eth0" }).unwrap();
        recover().unwrap();
        assert!(!marker.exists() && !journal_path().exists());
    }

    #[test]
    fn rules_move_to_another_interface() {
        let words = |text: &str| text.split(' ').map(String::from).collect::<Vec<_>>();
        let rule = words("iptables -w -t filter -D FORWARD -i eth0 -o v4hh1 -m comment --comment eth0");
        let moved = retarget(&rule, "eth0", "wlan0");
        assert_eq!(moved, words("iptables -w -t filter -D FORWARD -i wlan0 -o v4hh1 -m comment --comment eth0"));
        assert_eq!(with_action(&moved, "-I")[4], "-I");
    }

    #[test]
    fn transit_networks_do_not_overlap() {
        let net = |text| Cidr::parse(text).unwrap();
        assert!(overlap(&net("10.0.0.0/8"), &net("10.77.0.0/24")) && overlap(&net("10.77.0.0/24"), &net("10.0.0.0/8")));
        assert!(!overlap(&net("10.77.0.0/24"), &net("10.78.0.0/24")));
        if run(&["ip", "-V"]).is_ok() {
            assert!(!overlap(&transit(&net("172.31.0.0/16")).unwrap(), &net("172.31.0.0/16")));
        }
    }
}

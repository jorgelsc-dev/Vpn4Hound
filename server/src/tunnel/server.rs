//! The VPN server: one thread moves packets between the UDP socket and the TUN. Everything slower (storage,
//! sealing evidence, DNS) runs in other threads behind bounded queues that never hold up the tunnel.

use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::{self, File};
use std::io::{self, ErrorKind, Read, Write};
use std::net::{IpAddr, SocketAddr};
use std::os::fd::AsRawFd;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use vpn4hound_common::contracts::{self, Inbox};
use vpn4hound_common::crypto::{self, Key, Refused, Session, MSG_CTRL, MSG_DATA, MSG_INIT};
use vpn4hound_common::net::{is_internet, own_addresses, Cidr};
use vpn4hound_common::process::{handle_signals, is_root, is_stopping, wait_readable};
use wsbuilder::{obj, Json};

use crate::capture::Capture;
use crate::events::{emit, Level};
use crate::evidence::Recorder;
use crate::files::{flag, home, int, items, num, operator_uid, read_json, read_object, run_dir, text, unix_now, write_json, write_private_for};
use crate::packet::{self, ICMP, ICMP6, TCP, UDP};
use crate::policy::{Enforcer, Policy};
use crate::security::{self, commands, Guard, Kind};
use crate::sniffer::honeypot::{self, Honeypot};
use crate::sniffer::{self, signatures};
use crate::tunnel::{catalog, config};
use crate::tunnel::dns::{self, Device, Resolver, Service, Zone};
use crate::tunnel::network::{self, inside, Network};
use crate::tunnel::udp::{Local, Udp};
use crate::web::gate::{Choice, Gate};
use crate::Res;

/// Seconds since its last handshake that a device counts as connected.
const ONLINE: f64 = 180.0;
const MAX_FLOWS: usize = 1024;
/// How long data from a device may wait for something to be sent back. Clients expect an answer in ten seconds.
const REPLY_WITHIN: Duration = Duration::from_secs(4);
/// A handshake this much older than the last one is a clock that went back, rather than a repeated datagram.
const CLOCK_WENT_BACK: Duration = Duration::from_secs(60);

pub fn status_path() -> PathBuf {
    run_dir().join("status.json")
}

/// The cached DNS answers, written when the panel asks to see them and removed soon after.
pub fn dns_cache_path() -> PathBuf {
    run_dir().join("dns-cache.json")
}
/// How long they stay there, in seconds.
/// Latest connections that the policy refused, when the panel asks for them.
pub fn blocked_path() -> PathBuf {
    run_dir().join("blocked.json")
}

const DNS_CACHE_SHOWN: f64 = 60.0;
/// Answers shown at most.
const DNS_CACHE_ROWS: usize = 1000;

/// The status of a server that is running now.
pub fn live_status() -> Option<Json> {
    let status = read_object(&status_path());
    let age = unix_now() - num(&status, "updated");
    (text(&status, "role") == "server" && (-1.0..15.0).contains(&age) && is_alive(int(&status, "pid", 0))).then_some(status)
}

/// False as soon as the process ends, long before its last status is old. A status without a process counts as alive.
fn is_alive(pid: i64) -> bool {
    // SAFETY: signal 0 only asks; it is refused, not missing, for the process of another user.
    let exists = |pid| unsafe { libc::kill(pid, 0) } == 0 || std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM);
    pid == 0 || i32::try_from(pid).is_ok_and(|pid| pid > 0 && exists(pid))
}

/// Where a device was last heard, and how to answer it.
type Endpoint = (SocketAddr, Local);

/// Notices two computers with the same profile: the device seems to come back again and again to an address that it
/// had just left. Someone who changes network does it once.
#[derive(Default)]
struct Sharing {
    previous: Option<SocketAddr>,
    returns: VecDeque<Instant>,
}

impl Sharing {
    const WINDOW: Duration = Duration::from_secs(300);
    const RETURNS: usize = 3;

    /// The device moved from one address to another.
    fn moved(&mut self, from: SocketAddr, to: SocketAddr, now: Instant) {
        // Datagrams out of order during a real move come back too, but only for a moment.
        if self.previous.replace(from) == Some(to) && self.returns.back().is_none_or(|last| now - *last >= Duration::from_secs(2)) {
            self.returns.push_back(now);
            if self.returns.len() > Self::RETURNS {
                self.returns.pop_front();
            }
        }
    }

    fn is_shared(&self, now: Instant) -> bool {
        self.returns.len() == Self::RETURNS && now - self.returns[0] < Self::WINDOW
    }
}

struct Peer {
    name: String,
    ips: Vec<IpAddr>,
    device_id: String,
    credential: i64,
    expires: i64,
    revoked: String,
    /// The previous session, if any, and the current one.
    sessions: VecDeque<Session>,
    endpoint: Option<Endpoint>,
    last_handshake: f64,
    received: u64,
    sent: u64,
    protocol: i64,
    sequence: i64,
    inbox: Inbox,
    flows: HashSet<String>,
    decision: Json,
    /// Since when it waits for something from the server.
    waiting: Option<Instant>,
    sharing: Sharing,
    was_shared: bool,
    /// Its last handshakes were refused because their time is before that of an earlier one.
    clock_behind: bool,
}

impl Peer {
    fn new(entry: &Json) -> Res<Peer> {
        let key = crypto::unb64(text(entry, "public_key"))?;
        let device_id = Some(text(entry, "device_id").to_string()).filter(|id| !id.is_empty());
        let reason = Some(text(entry, "revocation_reason")).filter(|reason| !reason.is_empty()).unwrap_or("credential_revoked");
        Ok(Peer {
            name: text(entry, "name").into(),
            ips: ["ip", "ip6"].iter().filter_map(|field| text(entry, field).parse().ok()).collect(),
            device_id: device_id.unwrap_or_else(|| crypto::device_id_of_public(&key)),
            credential: int(entry, "credential_version", 1),
            expires: int(entry, "expires_at", 0),
            revoked: if flag(entry, "revoked") { reason.into() } else { String::new() },
            sessions: VecDeque::new(),
            endpoint: None,
            last_handshake: 0.0,
            received: 0,
            sent: 0,
            protocol: 1,
            sequence: 0,
            inbox: Inbox::default(),
            flows: HashSet::new(),
            decision: Json::Null,
            waiting: None,
            sharing: Sharing::default(),
            was_shared: false,
            clock_behind: false,
        })
    }

    /// Continues the connection of the same device after its entry was read again.
    fn resume(&mut self, old: Peer) {
        *self = Peer {
            name: std::mem::take(&mut self.name),
            ips: std::mem::take(&mut self.ips),
            device_id: std::mem::take(&mut self.device_id),
            revoked: std::mem::take(&mut self.revoked),
            credential: self.credential,
            expires: self.expires,
            ..old
        };
    }

    fn move_to(&mut self, endpoint: Endpoint) {
        if let Some((old, _)) = self.endpoint.replace(endpoint).filter(|(old, _)| *old != endpoint.0) {
            self.sharing.moved(old, endpoint.0, Instant::now());
        }
    }

    /// Tells the client why it is going to be left without a session. It may be lost, as any datagram.
    fn say_goodbye(&mut self, udp: &Udp, reason: &str) {
        let (Some(session), Some((address, local))) = (self.sessions.back_mut(), self.endpoint) else { return };
        let message = contracts::encode("Error", &obj! { "reason" => reason }, self.sequence);
        if let Some(frame) = message.ok().and_then(|message| session.encrypt_kind(&message, MSG_CTRL).ok()) {
            let _ = udp.send(&frame, address, local);
        }
    }

    /// Why this device may not connect now.
    fn refusal(&self, now: f64) -> Option<&str> {
        if !self.revoked.is_empty() {
            return Some(&self.revoked);
        }
        (self.expires != 0 && self.expires as f64 <= now).then_some("credential_expired")
    }
}

/// Limits the key agreements that unauthenticated messages can cause. Known addresses only spend their own
/// allowance, so junk from elsewhere cannot keep a device out.
struct Limiter {
    buckets: HashMap<Option<IpAddr>, (f64, Instant)>,
}

impl Limiter {
    fn level(&self, key: Option<IpAddr>, rate: f64, burst: f64, now: Instant) -> f64 {
        self.buckets.get(&key).map_or(burst, |(tokens, last)| (tokens + (now - *last).as_secs_f64() * rate).min(burst))
    }

    fn allow(&mut self, ip: IpAddr, known: bool, now: Instant) -> bool {
        let limits: &[_] = if known { &[(Some(ip), 20.0, 20.0)] } else { &[(None, 200.0, 400.0), (Some(ip), 5.0, 10.0)] };
        let levels: Vec<_> = limits.iter().map(|(key, rate, burst)| (*key, self.level(*key, *rate, *burst, now))).collect();
        if levels.iter().any(|(_, level)| *level < 1.0) {
            return false;
        }
        self.buckets.extend(levels.into_iter().map(|(key, level)| (key, (level - 1.0, now))));
        if self.buckets.len() > 4096 {
            // After two seconds an address has its whole allowance back, as if it was never seen.
            self.buckets.retain(|key, (_, last)| key.is_none() || now - *last < Duration::from_secs(2));
        }
        true
    }
}

/// Notices when a configuration file is created, replaced or removed.
struct Watched {
    path: PathBuf,
    seen: Option<Option<std::time::SystemTime>>,
}

impl Watched {
    fn new(path: PathBuf) -> Watched {
        Watched { path, seen: None }
    }

    fn changed(&mut self) -> bool {
        let modified = fs::symlink_metadata(&self.path).ok().filter(|info| info.is_file()).and_then(|info| info.modified().ok());
        self.seen.replace(modified) != Some(modified)
    }

    fn exists(&self) -> bool {
        matches!(self.seen, Some(Some(_)))
    }
}

macro_rules! counters {
    ($($field:ident $name:literal,)*) => {
        #[derive(Default)]
        struct Counters { $($field: i64,)* }

        impl Counters {
            fn json(&self) -> Json {
                Json::Object(vec![$(($name.into(), Json::Int(self.$field)),)*])
            }
        }
    };
}

counters! {
    udp_received "udpReceived", handshakes_accepted "handshakesAccepted", handshakes_rejected "handshakesRejected",
    classic_refused "handshakesClassicRefused", unknown_session "unknownSession", decrypt_rejected "decryptRejected",
    invalid_ip "invalidIp", spoof_rejected "spoofRejected", tun_write_dropped "tunWriteDropped", tun_received "tunReceived",
    unroutable_tun "unroutableTun", capture_dropped "captureDropped", policy_dropped "policyDropped", dns_queries "dnsQueries",
    dns_replies "dnsReplies", tcp_syn "tcpSyn", tcp_syn_ack "tcpSynAck", icmp_errors "icmpErrors",
    security_dropped "securityDropped", dns_bypass_dropped "dnsBypassDropped", handshakes_banned "handshakesBanned",
    interface_refused "interfaceRefused",
}

/// What the server moves packets through.
pub struct Links {
    pub tun: File,
    pub udp: Udp,
    pub capture: Option<Capture>,
    pub network: Option<Network>,
}

pub struct Server {
    private: Key,
    identity: [String; 3],
    links: Links,
    started: f64,
    peers: Vec<Peer>,
    /// Keys that may connect, and whose they are.
    keys: HashMap<Key, usize>,
    /// Latest handshake time of each key, kept on disk so that a recorded handshake stays dead after a restart.
    stamps: HashMap<Key, u64>,
    routes: HashMap<IpAddr, usize>,
    sessions: HashMap<[u8; 4], usize>,
    limiter: Limiter,
    counters: Counters,
    recorder: Recorder,
    policy: Enforcer,
    policy_file: Watched,
    isolation: Isolation,
    /// The interfaces of this computer that may reach the listener (`interfaces` in server.json).
    gate: Gate,
    dns: Option<Service>,
    /// The thread that keeps the DNS-SD catalog of the private network, and how to end it.
    catalog: Option<(Arc<AtomicBool>, std::thread::JoinHandle<()>)>,
    dns_file: Watched,
    /// The settings of the panel, and whether its record says that it accepts HTTP/2.
    web_file: Watched,
    announces_http2: bool,
    dns_error: String,
    /// When `dns.json` says that devices may ask no other resolver: the addresses of the server, and its upstreams.
    /// A device on this same computer carries the questions of the server to its upstreams, so it may reach them.
    dns_enforced: Option<(Vec<IpAddr>, Vec<IpAddr>)>,
    guard: Guard,
    security_file: Watched,
    /// The decoys of the honeypot, with the settings they were opened with.
    honeypot: Option<(honeypot::Settings, Honeypot)>,
    /// The networks of the devices (`subnet`, `subnet6`).
    devices: Vec<Cidr>,
    sniffer_file: Watched,
    sniffer: sniffer::Config,
    sniffer_error: String,
    /// New connections and DNS questions of the devices since anything last came back, and when the first was.
    unanswered: (i64, Option<Instant>),
    warned_classic: Option<Instant>,
}

/// With `isolate`, devices reach the Internet and nothing nearer: neither each other, nor this computer, nor the
/// networks around it.
#[derive(Default)]
struct Isolation {
    is_on: bool,
    /// Where DNS questions may go anyway.
    resolvers: Vec<IpAddr>,
    /// Addresses of this computer and of the devices, some of which may be public.
    own: HashSet<IpAddr>,
    /// Addresses of the server in the tunnel, where the panel listens on ports 80 and 443.
    panel: Vec<IpAddr>,
    /// TCP and UDP ports of the honeypot on those addresses: a probe must reach the decoy to be seen.
    decoys: (Vec<u16>, Vec<u16>),
}

impl Isolation {
    fn load(server: &Json) -> Isolation {
        if !flag(server, "isolate") {
            return Isolation::default();
        }
        let servers = items(server, "client_dns").iter().filter_map(Json::as_str).chain([text(server, "server_ip"), text(server, "server_ip6")]);
        // The VPN may use addresses that would pass for public ones.
        let peers = items(server, "peers").iter().flat_map(|peer| [text(peer, "ip"), text(peer, "ip6")]);
        let vpn = peers.chain([text(server, "server_ip"), text(server, "server_ip6")]).filter_map(|ip| ip.parse().ok());
        let panel = [text(server, "server_ip"), text(server, "server_ip6")].iter().filter_map(|ip| ip.parse().ok()).collect();
        let resolvers = servers.filter_map(|ip| ip.parse().ok()).collect();
        Isolation { is_on: true, own: own_addresses().into_iter().chain(vpn).collect(), resolvers, panel, decoys: (vec![], vec![]) }
    }

    fn forbids(&self, info: &packet::Packet, ports: Option<(u16, u16)>) -> bool {
        let to = |port: u16| matches!(info.protocol, UDP | TCP) && ports.is_some_and(|(_, target)| target == port);
        let decoy = ports.is_some_and(|(_, port)| match info.protocol {
            TCP => self.decoys.0.contains(&port),
            UDP => self.decoys.1.contains(&port),
            _ => false,
        });
        let is_allowed = to(53) && self.resolvers.contains(&info.dst) || (to(crate::web::tunnel::PORT) || to(crate::web::tunnel::PLAIN_PORT) || decoy) && self.panel.contains(&info.dst);
        self.is_on && !is_allowed && (!is_internet(info.dst) || self.own.contains(&info.dst))
    }
}

fn stamps_path() -> PathBuf {
    home().join("handshake-state.json")
}

fn identity(server: &Json) -> [String; 3] {
    ["public_key", "server_ip", "server_ip6"].map(|name| text(server, name).to_string())
}

impl Server {
    pub fn new(server: &Json, links: Links) -> Res<Server> {
        let saved = read_object(&stamps_path());
        let Json::Object(saved) = saved else { unreachable!() };
        let stamp = |(key, value): &(String, Json)| Some((crypto::unb64(key).ok()?, u64::try_from(value.as_i64()?).ok()?));
        let mut result = Server {
            private: crypto::unb64(text(server, "private_key"))?,
            identity: identity(server),
            links,
            started: unix_now(),
            peers: Vec::new(),
            keys: HashMap::new(),
            stamps: saved.iter().filter_map(stamp).collect(),
            routes: HashMap::new(),
            sessions: HashMap::new(),
            limiter: Limiter { buckets: HashMap::new() },
            counters: Counters::default(),
            recorder: Recorder::default(),
            policy: Enforcer::default(),
            policy_file: Watched::new(home().join("policy.json")),
            isolation: Isolation::default(),
            gate: Gate::default(),
            dns: None,
            catalog: None,
            dns_file: Watched::new(dns::path()),
            web_file: Watched::new(crate::web::settings::path()),
            announces_http2: true, // the default of web.json
            dns_error: String::new(),
            dns_enforced: None,
            guard: Guard::new(),
            security_file: Watched::new(security::path()),
            honeypot: None,
            devices: Vec::new(),
            sniffer_file: Watched::new(sniffer::path()),
            sniffer: sniffer::Config::default(),
            sniffer_error: String::new(),
            unanswered: (0, None),
            warned_classic: None,
        };
        result.load_peers(server)?;
        result.load_policy();
        result.load_security();
        result.load_dns();
        result.load_sniffer();
        Ok(result)
    }

    /// Applies the device list. A connection survives if its device does, also through a key rotation.
    pub fn load_peers(&mut self, server: &Json) -> Res<()> {
        if identity(server) != self.identity {
            return Err("The server identity changed: restart it to apply the new one.".into());
        }
        self.isolation = Isolation::load(server);
        self.isolation.decoys = self.decoys();
        self.devices = ["subnet", "subnet6"].iter().filter_map(|name| config::network(text(server, name))).collect();
        signatures::set_devices(self.devices.clone());
        self.gate.set(Choice::read(server.get("interfaces")));
        let servers: Vec<IpAddr> = self.identity[1..].iter().filter_map(|ip| ip.parse().ok()).collect();
        self.policy.set_servers(servers.clone(), dns::panel_name());
        self.guard.set_addresses(own_addresses().into_iter().collect(), servers);
        let now = unix_now();
        let (mut peers, mut keys, mut previous) = (Vec::new(), HashMap::new(), Vec::new());
        for entry in items(server, "peers") {
            let peer = Peer::new(entry)?;
            let index = peers.len();
            let key = crypto::unb64(text(entry, "public_key"))?;
            let old: Vec<Key> = items(entry, "previous_public_keys").iter().filter_map(|key| crypto::unb64(key.as_str()?).ok()).collect();
            // A new key without the old one in its history is another device that took the name.
            let same = |key: &Key| self.keys.get(key).is_some_and(|at| self.peers[*at].ips.first() == peer.ips.first());
            previous.push(std::iter::once(&key).chain(&old).find(|key| same(key)).map(|key| self.keys[key]));
            if peer.revoked.is_empty() {
                if int(entry, "previous_expires_at", 0) as f64 > now {
                    keys.extend(old.into_iter().map(|key| (key, index)));
                }
                keys.insert(key, index);
            }
            peers.push(peer);
        }
        let mut old: Vec<Option<Peer>> = std::mem::take(&mut self.peers).into_iter().map(Some).collect();
        for (peer, from) in peers.iter_mut().zip(previous) {
            if let Some(old) = from.and_then(|at| old[at].take()) {
                peer.resume(old);
            }
            if let Some(reason) = peer.refusal(now).map(String::from) {
                peer.say_goodbye(&self.links.udp, &reason);
                peer.sessions.clear();
                peer.last_handshake = 0.0;
            }
        }
        for mut removed in old.into_iter().flatten() {
            removed.say_goodbye(&self.links.udp, "device_removed");
        }
        (self.peers, self.keys) = (peers, keys);
        self.routes = self.peers.iter().enumerate().flat_map(|(at, peer)| peer.ips.iter().map(move |ip| (*ip, at))).collect();
        self.index_sessions();
        self.name_devices();
        Ok(())
    }

    fn index_sessions(&mut self) {
        let sessions = self.peers.iter().enumerate().flat_map(|(at, peer)| peer.sessions.iter().map(move |session| (session.local_idx, at)));
        self.sessions = sessions.collect();
    }

    fn name_devices(&self) {
        if let Some(dns) = &self.dns {
            let active = self.peers.iter().filter(|peer| peer.revoked.is_empty());
            dns.resolver.set_devices(active.map(|peer| Device { name: peer.name.clone(), addresses: peer.ips.clone() }).collect());
        }
    }

    /// An invalid document keeps the active policy.
    fn load_policy(&mut self) {
        if !self.policy_file.changed() {
            return;
        }
        let policy = if self.policy_file.exists() {
            read_json(&self.policy_file.path).and_then(|document| Policy::compile(&document))
        } else {
            Ok(Policy::default())
        };
        match policy {
            Ok(policy) => {
                emit("vpn", Level::Info, "policy.activated", obj! { "version" => policy.version.as_str() });
                self.policy.swap(policy);
            }
            Err(error) => {
                eprintln!("policy.json rejected, the previous policy stays active: {error}");
                emit("vpn", Level::Error, "policy.rejected", Json::object());
                self.policy.error = Some(error);
            }
        }
    }

    /// An invalid document keeps the active rate limits, detectors and responses.
    fn load_security(&mut self) {
        if !self.security_file.changed() {
            return;
        }
        let config = if self.security_file.exists() {
            read_json(&self.security_file.path).and_then(|document| security::Config::compile(&document))
        } else {
            Ok(security::Config::default())
        };
        match config {
            Ok(config) => {
                emit("security", Level::Info, "rules.activated", obj! { "version" => config.version.as_str() });
                self.guard.configure(config);
            }
            Err(error) => {
                eprintln!("security.json rejected, the previous rules stay active: {error}");
                emit("security", Level::Error, "rules.rejected", Json::object());
                self.guard.error = Some(error);
            }
        }
    }

    /// An invalid document keeps the active resolver.
    /// Reads `sniffer.json` again when it changed, and opens or closes the decoys as it says.
    fn load_sniffer(&mut self) {
        if self.sniffer_file.changed() {
            match sniffer::Config::load() {
                Ok(config) => {
                    config.apply();
                    emit("sniffer", Level::Info, "sniffer.configured", config.describe());
                    self.sniffer = config;
                    self.sniffer_error.clear();
                }
                Err(error) => {
                    eprintln!("sniffer.json rejected, the previous settings stay active: {error}");
                    emit("sniffer", Level::Error, "sniffer.rejected", Json::object());
                    self.sniffer_error = error;
                }
            }
        }
        let wanted = self.sniffer.honeypot.enabled.then(|| self.sniffer.honeypot.clone());
        if self.honeypot.as_ref().map(|(settings, _)| settings) == wanted.as_ref() {
            return;
        }
        if self.honeypot.take().is_some() {
            emit("sniffer", Level::Info, "honeypot.stopped", Json::object());
        }
        self.isolation.decoys = (vec![], vec![]);
        let Some(settings) = wanted else { return };
        let addresses: Vec<IpAddr> = self.identity[1..].iter().filter_map(|ip| ip.parse().ok()).collect();
        let open = || Ok(honeypot::bind(&settings, &addresses));
        let sockets = match &self.links.network {
            Some(network) => inside(&network.name, open),
            None => open(),
        };
        match sockets.and_then(|sockets| Honeypot::start(sockets, self.devices.clone())) {
            Ok(started) => {
                emit("sniffer", Level::Info, "honeypot.started", started.status());
                self.honeypot = Some((settings, started));
                self.isolation.decoys = self.decoys();
            }
            Err(error) => {
                eprintln!("The honeypot did not start: {error}");
                self.sniffer_error = error;
                // Not again every round: only when sniffer.json changes.
                self.sniffer.honeypot.enabled = false;
            }
        }
    }

    fn decoys(&self) -> (Vec<u16>, Vec<u16>) {
        self.honeypot.as_ref().map_or_else(Default::default, |(settings, _)| (settings.tcp.clone(), settings.udp.clone()))
    }

    /// Status of the sniffer for the panel.
    fn sniffer_status(&self) -> Json {
        let mut status = self.sniffer.describe();
        let honeypot = self.honeypot.as_ref().map_or_else(|| obj! { "running" => false }, |(_, honeypot)| honeypot.status());
        status.set("honeypotStatus", honeypot).set("error", self.sniffer_error.as_str());
        status
    }

    /// Turns what the sniffer and the honeypot saw into alerts of the device that did it.
    fn take_findings(&mut self, now: Instant) {
        for finding in sniffer::take() {
            let Some(at) = self.routes.get(&finding.ip) else { continue };
            let name = self.peers[*at].name.clone();
            self.guard.found(&name, finding.kind, finding.severity, finding.details, now);
        }
    }

    fn load_dns(&mut self) {
        let mut changed = self.dns_file.changed();
        if self.web_file.changed() {
            let http2 = !flag(&crate::web::settings::load(), "tunnel_http3_only");
            // Other settings are not worth losing the cached answers.
            changed |= std::mem::replace(&mut self.announces_http2, http2) != http2;
        }
        if !changed {
            return;
        }
        let result = Zone::load().and_then(|zone| self.apply_dns(zone));
        self.dns_error = result.err().unwrap_or_default();
        if !self.dns_error.is_empty() {
            eprintln!("dns.json rejected, the previous resolver stays active: {}", self.dns_error);
            emit("vpn", Level::Error, "dns.rejected", Json::object());
        }
        self.name_devices();
    }

    /// Starts or ends the catalog of the private network as `dns.json` says.
    fn follow_catalog(&mut self, wanted: bool) {
        match (&self.catalog, &self.dns) {
            (None, Some(dns)) if wanted => {
                let stop = Arc::new(AtomicBool::new(false));
                self.catalog = Some((stop.clone(), catalog::follow(dns.resolver.clone(), stop)));
            }
            (Some(_), _) if !wanted || self.dns.is_none() => {
                if let Some((stop, thread)) = self.catalog.take() {
                    stop.store(true, Ordering::Relaxed);
                    let _ = thread.join();
                }
            }
            _ => {}
        }
    }

    fn apply_dns(&mut self, zone: Zone) -> Res<()> {
        let wanted = zone.enabled && zone.catalog;
        let result = self.start_dns(zone);
        self.follow_catalog(wanted && self.dns.is_some());
        result
    }

    fn start_dns(&mut self, zone: Zone) -> Res<()> {
        if !zone.enabled {
            self.dns_enforced = None;
            if self.dns.take().is_some() {
                emit("vpn", Level::Info, "dns.stopped", Json::object());
            }
            return Ok(());
        }
        let servers: Vec<IpAddr> = self.identity[1..].iter().filter_map(|ip| ip.parse().ok()).collect();
        let zone = zone.with_server(&servers, self.announces_http2);
        self.dns_enforced = zone.enforce.then(|| (servers, zone.upstream_addresses()));
        let sources = zone.blocklists.clone();
        if let Some(dns) = &self.dns {
            dns.resolver.replace(zone);
            dns.resolver.load_lists(sources);
            emit("vpn", Level::Info, "dns.reloaded", Json::object());
            return Ok(());
        }
        let explain = |e: io::Error| format!("Cannot start the DNS service: {e}");
        let addresses: Vec<IpAddr> = self.identity[1..].iter().filter_map(|ip| ip.parse().ok()).collect();
        let bind = || Service::bind(&addresses).map_err(explain);
        let sockets = match &self.links.network {
            Some(network) => inside(&network.name, bind)?,
            None => bind()?,
        };
        let resolver = Arc::new(Resolver::new(zone));
        resolver.load_lists(sources);
        self.dns = Some(Service::start(resolver, sockets).map_err(explain)?);
        emit("vpn", Level::Info, "dns.started", Json::object());
        Ok(())
    }

    fn on_udp(&mut self, data: &[u8], from: Endpoint) {
        self.counters.udp_received += 1;
        match data.first() {
            Some(&MSG_INIT) => self.on_handshake(data, from),
            Some(&(MSG_DATA | MSG_CTRL)) => {
                let index = data.get(1..5).and_then(|index| self.sessions.get(index)).copied();
                let Some(at) = index else {
                    self.counters.unknown_session += 1;
                    return;
                };
                let peer = &mut self.peers[at];
                let session = peer.sessions.iter_mut().find(|session| session.local_idx == data[1..5]);
                match session.map(|session| session.decrypt_frame(data)) {
                    Some(Ok((kind, payload))) => {
                        peer.move_to(from); // devices roam; only an authenticated packet moves them
                        if kind == MSG_CTRL { self.on_control(at, &payload) } else { self.on_packet(at, payload) }
                    }
                    _ => self.counters.decrypt_rejected += 1,
                }
            }
            _ => {}
        }
    }

    fn on_handshake(&mut self, data: &[u8], from: Endpoint) {
        let ip = from.0.ip().to_canonical();
        let known = self.peers.iter().any(|peer| peer.endpoint.is_some_and(|(address, _)| address.ip().to_canonical() == ip));
        if !known && self.guard.is_banned(ip) {
            self.counters.handshakes_banned += 1;
            return;
        }
        if !self.limiter.allow(ip, known, Instant::now()) {
            self.counters.handshakes_rejected += 1;
            self.guard.handshake_failed(ip, known, Instant::now());
            return;
        }
        let stamps = self.keys.keys().map(|key| (*key, self.stamps.get(key).copied().unwrap_or(0))).collect();
        let accepted = match crypto::respond(&self.private, data, &stamps) {
            Ok(accepted) => accepted,
            Err(refused) => {
                self.counters.handshakes_rejected += 1;
                self.guard.handshake_failed(ip, known, Instant::now());
                if let Refused::Late { peer, behind } = refused {
                    self.on_late(self.keys[&peer], behind);
                }
                if data.len() == crypto::LEGACY_INIT_LEN {
                    self.warn_classic(ip);
                }
                return;
            }
        };
        let at = self.keys[&accepted.peer];
        let now = unix_now();
        if let Some(reason) = self.peers[at].refusal(now) {
            self.counters.handshakes_rejected += 1;
            emit("vpn", Level::Warning, "peer.handshake_rejected", obj! { "peer" => self.peers[at].name.as_str(), "reason" => reason });
            return;
        }
        self.stamps.insert(accepted.peer, accepted.timestamp);
        self.save_stamps();
        let peer = &mut self.peers[at];
        if peer.sessions.len() > 1 {
            peer.sessions.pop_front();
        }
        peer.sessions.push_back(accepted.session);
        peer.move_to(from);
        peer.clock_behind = false;
        self.guard.authenticated(ip);
        peer.last_handshake = now;
        (peer.protocol, peer.sequence, peer.inbox) = (1, 0, Inbox::default());
        let name = peer.name.clone();
        self.index_sessions();
        let _ = self.links.udp.send(&accepted.reply, from.0, from.1);
        self.counters.handshakes_accepted += 1;
        emit("vpn", Level::Info, "peer.handshake", obj! { "peer" => name.as_str() });
        println!("Handshake with {name} from {ip}");
    }

    /// An authentic handshake older than the last one is never accepted: anyone could have recorded it.
    fn on_late(&mut self, at: usize, behind: Duration) {
        let peer = &mut self.peers[at];
        if behind >= CLOCK_WENT_BACK && !std::mem::replace(&mut peer.clock_behind, true) {
            eprintln!("Refused {}: its clock is {} s behind its last connection. Set its clock, or give it a new key (rotate-peer {}).", peer.name, behind.as_secs(), peer.name);
            emit("vpn", Level::Warning, "peer.handshake_rejected", obj! { "peer" => peer.name.as_str(), "reason" => "clock_behind" });
        }
    }

    /// Says once that a profile is used by two computers, which cut each other off.
    fn check_sharing(&mut self) {
        let now = Instant::now();
        for peer in &mut self.peers {
            let is_shared = peer.sharing.is_shared(now);
            if is_shared && !peer.was_shared {
                eprintln!("The profile of {} is in use on two computers, which cut each other off. Create one for each.", peer.name);
                emit("vpn", Level::Warning, "peer.shared", obj! { "peer" => peer.name.as_str() });
            }
            peer.was_shared = is_shared;
        }
    }

    /// Clients that send without getting anything back would take the server for dead.
    fn answer_waiting(&mut self) {
        for at in 0..self.peers.len() {
            if self.peers[at].waiting.is_some_and(|since| since.elapsed() >= REPLY_WITHIN) {
                self.send(at, b"", MSG_DATA);
            }
        }
    }

    /// Clients without ML-KEM are refused, never downgraded; say so at most once a minute.
    fn warn_classic(&mut self, ip: IpAddr) {
        self.counters.classic_refused += 1;
        if self.warned_classic.is_none_or(|last| last.elapsed() >= Duration::from_secs(60)) {
            self.warned_classic = Some(Instant::now());
            eprintln!("Refused a classical (pre-quantum) handshake from {ip}: update that client to X25519+ML-KEM-768.");
        }
    }

    fn save_stamps(&self) {
        let stamps = self.stamps.iter().filter(|(key, _)| self.keys.contains_key(*key));
        let saved = Json::Object(stamps.map(|(key, stamp)| (crypto::b64(key), Json::Int(*stamp as i64))).collect());
        if let Err(error) = write_json(&stamps_path(), &saved) {
            eprintln!("{error}"); // the time window of handshakes still limits replays
        }
    }

    fn on_control(&mut self, at: usize, payload: &[u8]) {
        let peer = &mut self.peers[at];
        let Ok(message) = contracts::decode(payload) else {
            self.counters.decrypt_rejected += 1;
            return;
        };
        if !peer.inbox.accept(&message) {
            return;
        }
        let body = &message.body;
        match message.kind.as_str() {
            "FlowStats" => {
                let id = text(body, "flow_id");
                if (1..=64).contains(&id.len()) && peer.flows.len() < MAX_FLOWS {
                    peer.flows.insert(id.to_string());
                }
            }
            "ClientHello" if text(body, "device_id") == peer.device_id && int(body, "credential_version", 1) == peer.credential => {
                let offers = |version: i64| items(body, "versions").iter().any(|offer| offer.as_i64() == Some(version));
                let Some(version) = [2, 1].into_iter().find(|version| offers(*version)) else { return };
                peer.protocol = version;
                let common = items(body, "capabilities").iter().filter(|name| matches!(name.as_str(), Some("control.v1" | "health")));
                let hello = obj! { "version" => version, "capabilities" => common.cloned().collect::<Vec<_>>(), "ref" => "vpn4hound-server" };
                if version > 1 {
                    if let Ok(envelope) = contracts::encode("ServerHello", &hello, peer.sequence) {
                        peer.sequence += 1;
                        self.send(at, &envelope, MSG_CTRL);
                    }
                }
            }
            _ => {}
        }
    }

    /// A packet from a device.
    fn on_packet(&mut self, at: usize, data: Vec<u8>) {
        if data.is_empty() {
            return; // keepalive
        }
        let peer = &mut self.peers[at];
        peer.waiting.get_or_insert_with(Instant::now);
        let Some(info) = packet::parse(&data) else {
            self.counters.invalid_ip += 1;
            return;
        };
        if !peer.ips.contains(&info.src) {
            self.counters.spoof_rejected += 1;
            return;
        }
        let ports = packet::ports(&data, &info);
        let now = Instant::now();
        let mut refused = self.guard.outbound(&peer.name, &data, &info, ports, now).map(String::from);
        if refused.is_some() {
            self.counters.security_dropped += 1;
        }
        if let Some((servers, upstreams)) = self.dns_enforced.as_ref().filter(|_| refused.is_none()) {
            let asks_dns = matches!(info.protocol, UDP | TCP) && ports.is_some_and(|(_, port)| matches!(port, 53 | 853));
            let is_here = peer.endpoint.is_some_and(|(address, _)| self.guard.is_own(address.ip())) && upstreams.contains(&info.dst);
            if asks_dns && !servers.contains(&info.dst) && !is_here {
                self.counters.dns_bypass_dropped += 1;
                self.guard.dns_bypass(&peer.name, info.dst, ports.map_or(0, |(_, port)| port), now);
                refused = Some("dns-enforced".into());
            }
        }
        let (allowed, reason, answers) = if let Some(reason) = refused {
            (false, reason, None)
        } else if self.isolation.forbids(&info, ports) {
            (false, "isolated".to_string(), None)
        } else {
            let verdict = self.policy.outbound(&peer.name, &data, now);
            if !verdict.allowed {
                self.counters.policy_dropped += 1;
                if !verdict.is_quiet {
                    self.guard.policy_dropped(&peer.name, now);
                }
            }
            for found in verdict.found {
                self.guard.found(&peer.name, Kind::Rule, Some(found.severity), found.details, now);
            }
            (verdict.allowed, verdict.reason.to_string(), Some((verdict.to_device, verdict.to_far)))
        };
        peer.decision = obj! { "allowed" => allowed, "reason" => reason, "version" => self.policy.policy.version.as_str() };
        if !allowed {
            self.answer(at, answers.unwrap_or_default());
            return;
        }
        peer.received += data.len() as u64;
        self.observe(&data, &info, true);
        if self.links.tun.write(&data).is_err() {
            self.counters.tun_write_dropped += 1;
        }
        self.record(data);
    }

    /// What a refused connection gets, so that its programs do not wait: for the device and for the far side.
    fn answer(&mut self, at: usize, (device, far): (Option<Vec<u8>>, Option<Vec<u8>>)) {
        if let Some(packet) = device {
            self.send(at, &packet, MSG_DATA);
        }
        if let Some(packet) = far {
            let _ = self.links.tun.write(&packet);
        }
    }

    /// A packet for a device.
    fn on_tun(&mut self, data: &[u8]) {
        self.counters.tun_received += 1;
        let info = packet::parse(data);
        let route = info.and_then(|info| Some((info, *self.routes.get(&info.dst)?)));
        let Some((info, at)) = route.filter(|(_, at)| !self.peers[*at].sessions.is_empty()) else {
            self.counters.unroutable_tun += 1;
            return;
        };
        if !self.guard.inbound(&self.peers[at].name, data, &info, packet::ports(data, &info), Instant::now()) {
            self.counters.security_dropped += 1;
            return;
        }
        let now = Instant::now();
        let verdict = self.policy.inbound(&self.peers[at].name, data, now);
        for found in verdict.found {
            self.guard.found(&self.peers[at].name, Kind::Rule, Some(found.severity), found.details, now);
        }
        if !verdict.allowed {
            self.counters.policy_dropped += 1;
            self.answer(at, (verdict.to_device, verdict.to_far));
            return;
        }
        self.send(at, data, MSG_DATA);
        self.peers[at].sent += data.len() as u64;
        self.observe(data, &info, false);
        self.record(data.to_vec());
    }

    fn send(&mut self, at: usize, payload: &[u8], kind: u8) {
        let peer = &mut self.peers[at];
        let (Some(session), Some((address, local))) = (peer.sessions.back_mut(), peer.endpoint) else { return };
        peer.waiting = None;
        if let Ok(frame) = session.encrypt_kind(payload, kind) {
            let _ = self.links.udp.send(&frame, address, local);
        }
    }

    fn record(&mut self, data: Vec<u8>) {
        let frame = (unix_now(), Arc::from(data));
        if self.links.capture.as_ref().is_some_and(|capture| !capture.push(&frame)) {
            self.counters.capture_dropped += 1;
        }
        self.recorder.add(frame);
    }

    /// Counts protocol signs of a working path: no addresses, names or contents.
    fn observe(&mut self, data: &[u8], info: &packet::Packet, outbound: bool) {
        let Some(at) = info.transport else { return };
        let data = &data[..info.end];
        let ports = packet::ports(data, info);
        let is_request = match (info.protocol, ports) {
            (UDP, Some((_, 53))) => true,
            (TCP, Some(_)) => data.get(at + 13).is_some_and(|flags| flags & 0x12 == 0x02),
            _ => false,
        };
        if !outbound {
            self.unanswered = (0, None);
        } else if is_request {
            self.unanswered = (self.unanswered.0 + 1, self.unanswered.1.or(Some(Instant::now())));
        }
        let counters = &mut self.counters;
        match (info.protocol, ports) {
            (UDP, Some((source, target))) => match data.get(at + 10).map(|flags| flags & 0x80 != 0) {
                Some(false) if outbound && target == 53 => counters.dns_queries += 1,
                Some(true) if !outbound && source == 53 => counters.dns_replies += 1,
                _ => {}
            },
            (TCP, Some(_)) => match data.get(at + 13).map(|flags| flags & 0x12) {
                Some(0x02) if outbound => counters.tcp_syn += 1,
                Some(0x12) if !outbound => counters.tcp_syn_ack += 1,
                _ => {}
            },
            (ICMP, _) if !outbound && matches!(data.get(at), Some(3 | 11 | 12)) => counters.icmp_errors += 1,
            (ICMP6, _) if !outbound && matches!(data.get(at), Some(1..=4)) => counters.icmp_errors += 1,
            _ => {}
        }
    }

    pub fn status(&self) -> Json {
        let now = unix_now();
        let peers = self.peers.iter().map(|peer| {
            let endpoint = peer.endpoint.map(|(address, _)| address.ip().to_canonical());
            let ip = |v4: bool| peer.ips.iter().find(|ip| ip.is_ipv4() == v4).map_or(Json::Null, |ip| ip.to_string().into());
            obj! {
                "name" => peer.name.as_str(), "ip" => ip(true), "ip6" => ip(false), "protocol" => peer.protocol,
                "endpoint" => endpoint.map_or(Json::Null, |ip| ip.to_string().into()),
                "transportFamily" => endpoint.map_or(Json::Null, |ip| Json::Int(if ip.is_ipv4() { 4 } else { 6 })),
                "last_handshake" => peer.last_handshake, "rx" => peer.received as i64, "tx" => peer.sent as i64,
                "attribution" => obj! { "flowCount" => peer.flows.len() as i64 }, "policyDecision" => peer.decision.clone(),
                "online" => now - peer.last_handshake < ONLINE, "shared" => peer.was_shared, "clockBehind" => peer.clock_behind,
            }
        });
        let mut dns = self.dns.as_ref().map_or_else(Json::object, |dns| dns.resolver.status());
        dns.set("enabled", self.dns.is_some()).set("error", self.dns_error.as_str());
        let network = self.links.network.as_ref();
        obj! {
            "updated" => now, "started" => self.started, "pid" => i64::from(std::process::id()), "role" => "server",
            "network_namespace" => network.map_or(Json::Null, |network| network.name.as_str().into()),
            "network" => network.map_or_else(Json::object, Network::details),
            "handshake" => obj! { "protocol" => String::from_utf8_lossy(crypto::PROTO).into_owned(), "kem" => "ML-KEM-768", "postQuantum" => true },
            "traffic" => self.counters.json(),
            "unanswered" => obj! { "requests" => self.unanswered.0, "seconds" => self.unanswered.1.map_or(0, |since| since.elapsed().as_secs() as i64) },
            "policy" => self.policy.status(), "isolated" => self.isolation.is_on, "dns" => dns, "security" => self.guard.status(), "sniffer" => self.sniffer_status(),
            "capture" => self.links.capture.as_ref().map_or_else(|| obj! { "running" => false }, Capture::status),
            "peers" => peers.collect::<Vec<_>>(),
        }
    }

    fn drain_udp(&mut self, buffer: &mut [u8]) {
        for _ in 0..64 {
            match self.links.udp.receive(buffer) {
                // Datagrams that come through an interface that is not chosen are not answered at all.
                Ok((_, address, _)) if !self.gate.allows(address) => self.counters.interface_refused += 1,
                Ok((size, address, local)) => self.on_udp(&buffer[..size], (address, local)),
                Err(error) if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) => return,
                Err(_) => {}
            }
        }
    }

    fn drain_tun(&mut self, buffer: &mut [u8]) {
        for _ in 0..64 {
            let Ok(size) = self.links.tun.read(buffer) else { return };
            self.on_tun(&buffer[..size]);
        }
    }

    fn refresh(&mut self, reload: &dyn Fn() -> Res<Json>) {
        if let Err(error) = reload().and_then(|server| self.load_peers(&server)) {
            eprintln!("The configuration was not reloaded: {error}");
        }
        self.check_sharing();
        self.load_policy();
        self.load_security();
        self.load_dns();
        self.load_sniffer();
        self.policy.tick(unix_now());
        self.run_commands();
        let now = Instant::now();
        if let Some(dns) = &self.dns {
            for hit in dns.resolver.take_hits() {
                if let Some(at) = self.routes.get(&hit.client) {
                    self.guard.blocklisted(&self.peers[*at].name, &hit, now);
                }
            }
        }
        self.take_findings(now);
        let names: Vec<String> = self.peers.iter().map(|peer| peer.name.clone()).collect();
        self.guard.tick(now, &names);
        let status = self.status().dump();
        if let Err(error) = write_private_for(&status_path(), status.as_bytes(), operator_uid()) {
            eprintln!("Cannot write the status: {error}");
        }
    }

    fn show_dns_cache(&self) -> Res<()> {
        let mut shown = self.dns.as_ref().ok_or("The DNS of the server is off.")?.resolver.cached(DNS_CACHE_ROWS);
        shown.set("at", unix_now());
        write_private_for(&dns_cache_path(), shown.dump().as_bytes(), operator_uid()).map_err(|e| format!("Cannot write the DNS cache: {e}"))
    }

    fn show_blocked(&self) -> Res<()> {
        write_private_for(&blocked_path(), self.policy.blocked().dump().as_bytes(), operator_uid()).map_err(|e| format!("Cannot write the latest blocks: {e}"))
    }

    /// Requests of the panel and the command line.
    fn run_commands(&mut self) {
        // The names that devices asked for do not stay in a file when nobody looks at them.
        for path in [dns_cache_path(), blocked_path()] {
            if num(&read_object(&path), "at") < unix_now() - DNS_CACHE_SHOWN {
                let _ = std::fs::remove_file(path);
            }
        }
        for command in commands::take() {
            let action = text(&command, "action");
            if matches!(action, "show_dns_cache" | "show_blocked") {
                // Only reads, and the panel repeats it: it leaves no event.
                if let Err(error) = if action == "show_blocked" { self.show_blocked() } else { self.show_dns_cache() } {
                    eprintln!("Request {action} not applied: {error}");
                }
                continue;
            }
            if action == "rule_matches" {
                for found in items(&command, "rows").iter().take(100) {
                    let peer = text(found, "peer");
                    if let Some(found) = self.policy.note(found) {
                        self.guard.found(peer, Kind::Rule, Some(found.severity), found.details, Instant::now());
                    }
                }
                continue;
            }
            let result = match action {
                "flush_dns" => match &self.dns {
                    Some(dns) => Ok(format!("DNS cache flushed: {} answers forgotten.", dns.resolver.flush())),
                    None => Err("The DNS of the server is off.".to_string()),
                },
                "forget_dns" => match &self.dns {
                    Some(dns) => dns.resolver.forget(text(&command, "name")).map(|count| format!("{count} cached DNS answers forgotten.")),
                    None => Err("The DNS of the server is off.".to_string()),
                },
                "reload_blocklists" => match &self.dns {
                    Some(dns) => Zone::load().map(|zone| {
                        dns.resolver.load_lists(zone.blocklists);
                        "Loading the DNS block lists again.".to_string()
                    }),
                    None => Err("The DNS of the server is off.".to_string()),
                },
                _ => {
                    let peers = &self.peers;
                    self.guard.command(&command, |name| peers.iter().any(|peer| peer.name == name))
                }
            };
            match result {
                Ok(message) => {
                    println!("{message}");
                    emit("security", Level::Info, "request.done", obj! { "action" => action });
                }
                Err(error) => {
                    eprintln!("Request {action} not applied: {error}");
                    emit("security", Level::Warning, "request.failed", obj! { "action" => action });
                }
            }
        }
    }

    /// Runs until `stop`. `reload` reads the configuration again.
    pub fn run(&mut self, stop: impl Fn() -> bool, reload: &dyn Fn() -> Res<Json>) {
        let mut buffer = vec![0u8; 65535];
        let descriptors = [self.links.udp.as_raw_fd(), self.links.tun.as_raw_fd()];
        let mut next = Instant::now();
        let mut rounds = 0u32;
        while !stop() {
            let [udp, tun] = wait_readable(descriptors, Duration::from_secs(1));
            if udp {
                self.drain_udp(&mut buffer);
            }
            if tun {
                self.drain_tun(&mut buffer);
            }
            self.answer_waiting();
            if Instant::now() < next {
                continue;
            }
            next = Instant::now() + Duration::from_secs(3);
            self.refresh(reload);
            self.recorder.tick(unix_now());
            if rounds.is_multiple_of(5) {
                let total = |count: fn(&Peer) -> u64| self.peers.iter().map(count).sum::<u64>() as i64;
                let mut fields = self.counters.json();
                fields.set("rx", total(|peer| peer.received)).set("tx", total(|peer| peer.sent));
                emit("vpn", Level::Info, "traffic.summary", fields);
            }
            rounds = rounds.wrapping_add(1);
        }
    }
}

/// Traversable but not listable: the operator reaches only the files that are theirs.
fn prepare_run_dir() -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::create_dir_all(run_dir())?;
    fs::set_permissions(run_dir(), fs::Permissions::from_mode(0o711))
}

/// Runs the server with the saved configuration until SIGINT or SIGTERM.
pub fn serve() -> Res<()> {
    if !is_root() {
        return Err("The VPN server needs root (TUN and firewall rules). Run it with sudo.".into());
    }
    let server = config::load()?;
    let listen = text(&server, "listen");
    let (host, port) = config::split_listen(listen).ok_or("Invalid listen address in server.json.")?;
    let resolved = std::net::ToSocketAddrs::to_socket_addrs(&(host, port)).ok().and_then(|mut found| found.next());
    let udp = Udp::bind(resolved.ok_or_else(|| format!("Cannot resolve {host}."))?).map_err(|e| format!("Cannot listen on UDP {listen}: {e}"))?;
    prepare_run_dir().map_err(|e| format!("Cannot prepare {}: {e}", run_dir().display()))?;
    if network::recover()? {
        emit("vpn", Level::Warning, "network.recovered", Json::object());
        eprintln!("Removed the network left by a crashed server.");
    }
    handle_signals();
    let (network, tun) = Network::create(&server)?;
    let capture = Capture::start().inspect_err(|error| eprintln!("Packets will not be stored: {error}")).ok();
    let name = network.name.clone();
    let mut running = Server::new(&server, Links { tun, udp, capture, network: Some(network) })?;
    emit("vpn", Level::Info, "service.started", obj! { "port" => i64::from(port), "namespace" => name.as_str() });
    println!("Server listening on {listen}; isolated network {name}. Connect from vpn4hound-cli.");
    println!("The host keeps its default route, policy rules and DNS.");
    running.run(is_stopping, &config::load);
    emit("vpn", Level::Info, "service.stopping", Json::object());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::packet::tests::build;
    use crate::testkit::Sandbox;
    use std::os::fd::{FromRawFd, OwnedFd};
    use vpn4hound_common::crypto::{b64, public_key, random, Initiator};

    struct Client {
        private: Key,
        ip: String,
        socket: std::net::UdpSocket,
        session: Option<Session>,
    }

    /// A server whose TUN is a datagram socket pair, with clients on the loopback.
    struct Bench {
        server: Server,
        tun: File,
        config: Json,
        _sandbox: Sandbox,
    }

    fn entry(name: &str, private: &Key, ip: &str) -> Json {
        obj! { "name" => name, "public_key" => b64(&public_key(private)), "ip" => ip }
    }

    fn bench(peers: Vec<Json>) -> Bench {
        let sandbox = Sandbox::new();
        let private: Key = random();
        let config = obj! {
            "private_key" => b64(&private), "public_key" => b64(&public_key(&private)), "server_ip" => "10.77.0.1", "peers" => peers,
        };
        let mut pair = [0; 2];
        // SAFETY: `pair` receives two new descriptors, each owned once.
        let [near, far] = unsafe {
            assert_eq!(libc::socketpair(libc::AF_UNIX, libc::SOCK_DGRAM | libc::SOCK_NONBLOCK, 0, pair.as_mut_ptr()), 0);
            pair.map(|fd| File::from(OwnedFd::from_raw_fd(fd)))
        };
        let links = Links { tun: near, udp: Udp::bind("127.0.0.1:0".parse().unwrap()).unwrap(), capture: None, network: None };
        Bench { server: Server::new(&config, links).unwrap(), tun: far, config, _sandbox: sandbox }
    }

    impl Bench {
        fn pump(&mut self) {
            wait_readable([self.server.links.udp.as_raw_fd()], Duration::from_secs(2));
            self.server.drain_udp(&mut vec![0; 65535]);
        }

        fn delivered(&mut self) -> Option<Vec<u8>> {
            let mut buffer = [0u8; 2048];
            self.tun.read(&mut buffer).ok().map(|size| buffer[..size].to_vec())
        }
    }

    impl Client {
        fn new(private: Key, ip: &str, bench: &Bench) -> Client {
            let socket = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
            socket.set_read_timeout(Some(Duration::from_millis(200))).unwrap();
            socket.connect(bench.server.links.udp.local_addr().unwrap()).unwrap();
            Client { private, ip: ip.into(), socket, session: None }
        }

        fn connect(&mut self, bench: &mut Bench) -> bool {
            let mut initiator = Initiator::new(self.private, crypto::unb64(text(&bench.config, "public_key")).unwrap());
            self.socket.send(&initiator.create().unwrap()).unwrap();
            bench.pump();
            let mut buffer = [0u8; 2048];
            self.session = self.socket.recv(&mut buffer).ok().map(|size| initiator.consume(&buffer[..size]).unwrap());
            self.session.is_some()
        }

        fn send(&mut self, bench: &mut Bench, packet: &[u8]) -> Option<Vec<u8>> {
            self.socket.send(&self.session.as_mut().unwrap().encrypt(packet).unwrap()).unwrap();
            bench.pump();
            bench.delivered()
        }
    }

    #[test]
    fn packets_cross_both_ways_and_sources_cannot_be_forged() {
        let (one, two): (Key, Key) = (random(), random());
        let mut bench = bench(vec![entry("one", &one, "10.77.0.2"), entry("two", &two, "10.77.0.3")]);
        let mut client = Client::new(one, "10.77.0.2", &bench);
        assert!(client.connect(&mut bench));
        let out = build(&client.ip, "8.8.8.8", TCP, 4000, 443);
        assert_eq!(client.send(&mut bench, &out), Some(out));
        assert_eq!(client.send(&mut bench, &build("10.77.0.3", "8.8.8.8", TCP, 1, 1)), None);
        assert_eq!(client.send(&mut bench, b"junk"), None);
        assert_eq!((bench.server.counters.spoof_rejected, bench.server.counters.invalid_ip), (1, 1));
        let reply = build("8.8.8.8", &client.ip, TCP, 443, 4000);
        bench.server.on_tun(&reply);
        bench.server.on_tun(&build("8.8.8.8", "10.77.0.3", TCP, 443, 4000)); // never connected
        let mut buffer = [0u8; 2048];
        let size = client.socket.recv(&mut buffer).unwrap();
        assert_eq!(client.session.as_mut().unwrap().decrypt(&buffer[..size]).unwrap(), reply);
        assert_eq!(bench.server.counters.unroutable_tun, 1);
        let status = bench.server.status();
        let peer = &items(&status, "peers")[0];
        assert!(flag(peer, "online") && int(peer, "rx", 0) == 40 && text(peer, "endpoint") == "127.0.0.1");
    }

    #[test]
    fn replayed_handshakes_stay_dead_after_a_restart() {
        let key: Key = random();
        let mut bench = bench(vec![entry("one", &key, "10.77.0.2")]);
        let client = Client::new(key, "10.77.0.2", &bench);
        let hello = Initiator::new(key, crypto::unb64(text(&bench.config, "public_key")).unwrap()).create().unwrap();
        for accepted in [1, 1] {
            client.socket.send(&hello).unwrap();
            bench.pump();
            assert_eq!(bench.server.counters.handshakes_accepted, accepted);
        }
        let Links { tun, udp, .. } = bench.server.links;
        bench.server = Server::new(&bench.config, Links { tun, udp, capture: None, network: None }).unwrap();
        client.socket.send(&hello).unwrap();
        bench.pump();
        assert_eq!((bench.server.counters.handshakes_accepted, bench.server.counters.handshakes_rejected), (0, 1));
    }

    #[test]
    fn revoking_a_device_ends_its_open_session() {
        let key: Key = random();
        let mut bench = bench(vec![entry("one", &key, "10.77.0.2")]);
        let mut client = Client::new(key, "10.77.0.2", &bench);
        assert!(client.connect(&mut bench));
        let packet = build("10.77.0.2", "8.8.8.8", TCP, 4000, 443);
        assert!(client.send(&mut bench, &packet).is_some());
        for (field, value) in [("revoked", Json::Bool(true)), ("expires_at", Json::Int(5))] {
            let mut changed = entry("one", &key, "10.77.0.2");
            changed.set(field, value);
            let mut config = bench.config.clone();
            config.set("peers", vec![changed]);
            bench.server.load_peers(&config).unwrap();
            let mut buffer = [0u8; 2048];
            let size = client.socket.recv(&mut buffer).unwrap();
            let (kind, message) = client.session.as_mut().unwrap().decrypt_frame(&buffer[..size]).unwrap();
            let expected = if field == "revoked" { "credential_revoked" } else { "credential_expired" };
            assert_eq!((kind, text(&contracts::decode(&message).unwrap().body, "reason")), (MSG_CTRL, expected));
            assert!(client.send(&mut bench, &packet).is_none() && !client.connect(&mut bench), "{field}");
            bench.server.load_peers(&bench.config.clone()).unwrap();
            assert!(client.connect(&mut bench));
        }
        let mut other = bench.config.clone();
        other.set("server_ip", "10.77.0.9");
        assert!(bench.server.load_peers(&other).is_err());
    }

    #[test]
    fn isolated_devices_reach_only_the_internet() {
        let key: Key = random();
        let mut bench = bench(vec![entry("one", &key, "10.77.0.2")]);
        let mut client = Client::new(key, "10.77.0.2", &bench);
        assert!(client.connect(&mut bench));
        let near = [("10.77.0.3", 80), ("10.77.0.1", 8765), ("192.168.1.1", 80), ("169.254.169.254", 80), ("100.64.0.1", 80), ("192.168.1.1", 53)];
        let mut reaches = |bench: &mut Bench, (ip, port): (&str, u16)| client.send(bench, &build("10.77.0.2", ip, UDP, 4000, port)).is_some();
        assert!(near.iter().all(|target| reaches(&mut bench, *target)));
        let mut config = bench.config.clone();
        config.set("isolate", true).set("client_dns", vec![Json::from("192.168.1.9")]);
        bench.server.load_peers(&config).unwrap();
        assert!(near.iter().all(|target| !reaches(&mut bench, *target)));
        for far in [("8.8.8.8", 443), ("10.77.0.1", 53), ("192.168.1.9", 53)] {
            assert!(reaches(&mut bench, far), "{far:?}");
        }
        bench.server.isolation.own.insert("8.8.8.8".parse().unwrap()); // a server with a public address
        assert!(!reaches(&mut bench, ("8.8.8.8", 443)));
        assert_eq!(text(&items(&bench.server.status(), "peers")[0].get("policyDecision").cloned().unwrap(), "reason"), "isolated");
    }

    #[test]
    fn only_the_chosen_interfaces_reach_the_listener() {
        let key: Key = random();
        let mut bench = bench(vec![entry("one", &key, "10.77.0.2")]);
        let mut config = bench.config.clone();
        config.set("interfaces", Json::parse(r#"["eth9"]"#).unwrap());
        bench.server.load_peers(&config).unwrap();
        assert_eq!(bench.server.gate.choice(), Choice::Only(vec!["eth9".into()]));
        let mut client = Client::new(key, "10.77.0.2", &bench);
        assert!(client.connect(&mut bench), "a device on this same computer always gets in");
        assert!(!bench.server.gate.allows("203.0.113.9:51821".parse().unwrap()), "one that comes through another interface does not");
        assert_eq!(bench.server.status().get("traffic").and_then(|counters| counters.get("interfaceRefused")), Some(&Json::Int(0)));
        bench.server.load_peers(&bench.config.clone()).unwrap();
        assert_eq!(bench.server.gate.choice(), Choice::All, "every interface when none is chosen");
    }

    #[test]
    fn a_clock_that_went_back_is_told_from_a_repeated_message() {
        let key: Key = random();
        let mut bench = bench(vec![entry("one", &key, "10.77.0.2")]);
        let client = Client::new(key, "10.77.0.2", &bench);
        let public = crypto::unb64(text(&bench.config, "public_key")).unwrap();
        let behind = |bench: &mut Bench, stamp| {
            client.socket.send(&Initiator::new(key, public).create_at(stamp).unwrap()).unwrap();
            bench.pump();
            flag(&items(&bench.server.status(), "peers")[0], "clockBehind")
        };
        let hour = 3_600_000_000_000;
        assert!(!behind(&mut bench, 9 * hour) && !behind(&mut bench, 9 * hour)); // a repeated datagram
        assert!(behind(&mut bench, 8 * hour) && !behind(&mut bench, 9 * hour + 1));
        assert_eq!(bench.server.counters.handshakes_accepted, 2);
    }

    #[test]
    fn two_computers_with_one_profile_are_noticed() {
        let (one, two): (SocketAddr, SocketAddr) = ("192.0.2.1:1".parse().unwrap(), "192.0.2.2:2".parse().unwrap());
        let start = Instant::now();
        let after = |seconds: f64| start + Duration::from_secs_f64(seconds);
        let mut roaming = Sharing::default();
        for n in 0..9 {
            let (from, to) = if n % 2 == 0 { (one, two) } else { (two, one) };
            roaming.moved(from, to, after(f64::from(n) / 100.0)); // datagrams out of order
        }
        assert!(!roaming.is_shared(after(1.0)));
        let mut shared = Sharing::default();
        for n in 0..5 {
            let (from, to) = if n % 2 == 0 { (one, two) } else { (two, one) };
            shared.moved(from, to, after(f64::from(n) * 5.0));
        }
        assert!(shared.is_shared(after(20.0)) && !shared.is_shared(after(900.0)));
    }

    #[test]
    fn data_without_an_answer_gets_an_empty_one() {
        let key: Key = random();
        let mut bench = bench(vec![entry("one", &key, "10.77.0.2")]);
        let mut client = Client::new(key, "10.77.0.2", &bench);
        assert!(client.connect(&mut bench));
        client.send(&mut bench, &build("10.77.0.2", "8.8.8.8", UDP, 4000, 514));
        bench.server.answer_waiting();
        let mut buffer = [0u8; 2048];
        assert!(client.socket.recv(&mut buffer).is_err()); // still soon
        bench.server.peers[0].waiting = Instant::now().checked_sub(REPLY_WITHIN);
        bench.server.answer_waiting();
        let size = client.socket.recv(&mut buffer).unwrap();
        assert_eq!(client.session.as_mut().unwrap().decrypt(&buffer[..size]).unwrap(), b"");
        assert!(bench.server.peers[0].waiting.is_none());
    }

    #[test]
    fn a_rotated_key_keeps_the_connection_during_its_grace() {
        let (old, new): (Key, Key) = (random(), random());
        let mut bench = bench(vec![entry("one", &old, "10.77.0.2")]);
        let mut client = Client::new(old, "10.77.0.2", &bench);
        assert!(client.connect(&mut bench));
        let mut rotated = entry("one", &new, "10.77.0.2");
        rotated.set("previous_public_keys", vec![Json::from(b64(&public_key(&old)))]).set("previous_expires_at", unix_now() as i64 + 60);
        let mut config = bench.config.clone();
        config.set("peers", vec![rotated.clone()]);
        bench.server.load_peers(&config).unwrap();
        assert!(client.send(&mut bench, &build("10.77.0.2", "8.8.8.8", TCP, 1, 2)).is_some());
        assert!(client.connect(&mut bench) && Client::new(new, "10.77.0.2", &bench).connect(&mut bench));
        rotated.set("previous_expires_at", 1);
        config.set("peers", vec![rotated]);
        bench.server.load_peers(&config).unwrap();
        assert!(!client.connect(&mut bench));
    }

    #[test]
    fn policy_changes_apply_and_a_broken_file_keeps_the_last_one() {
        let key: Key = random();
        let mut bench = bench(vec![entry("one", &key, "10.77.0.2")]);
        let mut client = Client::new(key, "10.77.0.2", &bench);
        assert!(client.connect(&mut bench));
        let path = home().join("policy.json");
        write_json(&path, &obj! { "default" => "drop", "rules" => Json::array() }).unwrap();
        bench.server.load_policy();
        assert!(client.send(&mut bench, &build("10.77.0.2", "8.8.8.8", UDP, 4000, 53)).is_none());
        assert_eq!(bench.server.counters.policy_dropped, 1);
        fs::remove_file(&path).unwrap();
        fs::write(&path, "{").unwrap();
        bench.server.load_policy();
        assert!(bench.server.policy.error.is_some() && client.send(&mut bench, &build("10.77.0.2", "8.8.8.8", UDP, 4000, 53)).is_none());
        fs::remove_file(&path).unwrap();
        bench.server.load_policy();
        assert!(client.send(&mut bench, &build("10.77.0.2", "8.8.8.8", UDP, 4000, 53)).is_some());
    }

    #[test]
    fn quarantine_rate_limits_and_dns_enforcement_apply_in_the_packet_loop() {
        let key: Key = random();
        let mut bench = bench(vec![entry("one", &key, "10.77.0.2")]);
        let mut client = Client::new(key, "10.77.0.2", &bench);
        assert!(client.connect(&mut bench));
        let web = build("10.77.0.2", "8.8.8.8", TCP, 4000, 443);
        commands::send("quarantine", obj! { "peer" => "one", "seconds" => 60 }).unwrap();
        bench.server.run_commands();
        assert!(client.send(&mut bench, &web).is_none());
        let status = bench.server.status();
        assert_eq!(text(&items(status.get("security").unwrap(), "holds")[0], "peer"), "one");
        assert_eq!(text(&items(&status, "peers")[0].get("policyDecision").cloned().unwrap(), "reason"), "quarantined");
        assert!(client.send(&mut bench, &build("10.77.0.2", "10.77.0.1", UDP, 4000, 53)).is_some(), "the DNS of the server stays");
        commands::send("release", obj! { "peer" => "one" }).unwrap();
        bench.server.run_commands();
        assert!(client.send(&mut bench, &web).is_some());

        // The names of the cache are shown when somebody asks, and do not stay.
        commands::send("show_dns_cache", Json::object()).unwrap();
        bench.server.run_commands();
        assert!(!dns_cache_path().exists(), "the DNS is off");
        bench.server.dns = Some(Service::start(Arc::new(Resolver::new(Zone::compile(&Json::object()).unwrap())), vec![]).unwrap());
        commands::send("show_dns_cache", Json::object()).unwrap();
        bench.server.run_commands();
        assert_eq!((int(&read_object(&dns_cache_path()), "total", -1), crate::testkit::mode(&dns_cache_path())), (0, 0o600));
        bench.server.run_commands();
        assert!(dns_cache_path().exists());
        write_json(&dns_cache_path(), &obj! { "at" => unix_now() - 61.0 }).unwrap();
        bench.server.run_commands();
        assert!(!dns_cache_path().exists());
        bench.server.dns = None;

        bench.server.dns_enforced = Some((vec!["10.77.0.1".parse().unwrap()], vec!["1.1.1.1".parse().unwrap()]));
        assert!(client.send(&mut bench, &build("10.77.0.2", "8.8.8.8", UDP, 4000, 53)).is_none());
        assert!(client.send(&mut bench, &build("10.77.0.2", "9.9.9.9", TCP, 4000, 853)).is_none());
        assert!(client.send(&mut bench, &build("10.77.0.2", "10.77.0.1", UDP, 4000, 53)).is_some());
        assert_eq!(bench.server.counters.dns_bypass_dropped, 2);
        bench.server.guard.set_addresses(HashSet::new(), vec![]);
        assert!(client.send(&mut bench, &build("10.77.0.2", "1.1.1.1", UDP, 4000, 53)).is_none(), "an upstream, from another computer");
        bench.server.guard.set_addresses(HashSet::from(["127.0.0.1".parse().unwrap()]), vec![]);
        assert!(client.send(&mut bench, &build("10.77.0.2", "1.1.1.1", UDP, 4000, 53)).is_some(), "the questions of the server itself"); 
        bench.server.dns_enforced = None;

        write_json(&security::path(), &obj! { "rate_limits" => vec![obj! { "id" => "slow", "packets_per_second" => 2, "burst" => 1 }] }).unwrap();
        bench.server.load_security();
        let passed = (0..6).filter(|_| client.send(&mut bench, &web).is_some()).count();
        assert_eq!((passed, bench.server.counters.security_dropped), (2, 5));
        fs::write(security::path(), "{").unwrap();
        bench.server.load_security();
        assert!(bench.server.guard.error.is_some() && bench.server.guard.config.limits.len() == 1, "a broken file keeps the rules");
    }

    #[test]
    fn control_messages_negotiate_the_protocol() {
        let key: Key = random();
        let mut bench = bench(vec![entry("one", &key, "10.77.0.2")]);
        let mut client = Client::new(key, "10.77.0.2", &bench);
        assert!(client.connect(&mut bench));
        let hello = |device: String| {
            obj! { "versions" => vec![Json::Int(1), Json::Int(2)], "capabilities" => vec![Json::from("health"), Json::from("x")],
            "device_id" => device, "credential_version" => 1 }
        };
        let mut say = |sequence, body: Json| {
            let envelope = contracts::encode("ClientHello", &body, sequence).unwrap();
            client.socket.send(&client.session.as_mut().unwrap().encrypt_kind(&envelope, MSG_CTRL).unwrap()).unwrap();
            bench.pump();
            let mut buffer = [0u8; 2048];
            let size = client.socket.recv(&mut buffer).ok()?;
            let (_, reply) = client.session.as_mut().unwrap().decrypt_frame(&buffer[..size]).unwrap();
            Some(contracts::decode(&reply).unwrap())
        };
        assert!(say(0, hello("wrong".into())).is_none());
        let reply = say(1, hello(crypto::device_id(&key))).unwrap();
        assert_eq!((reply.kind.as_str(), int(&reply.body, "version", 0), items(&reply.body, "capabilities").len()), ("ServerHello", 2, 1));
        assert!(say(1, hello(crypto::device_id(&key))).is_none()); // repeated sequence
    }

    #[test]
    fn handshake_floods_do_not_lock_out_connected_devices() {
        let mut limiter = Limiter { buckets: HashMap::new() };
        let now = Instant::now();
        let ip = |n: u32| IpAddr::from(n.to_be_bytes());
        assert_eq!((0..50).filter(|_| limiter.allow(ip(1), false, now)).count(), 10);
        assert_eq!((2..5000).filter(|n| limiter.allow(ip(*n), false, now)).count(), 390);
        assert!(limiter.allow(ip(9000), true, now) && !limiter.allow(ip(9001), false, now));
        assert!(limiter.buckets.len() < 500);
        assert!(limiter.allow(ip(9001), false, now + Duration::from_secs(1)));
    }
}

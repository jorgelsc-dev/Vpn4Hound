//! What the views of the panel show of the packet history: traffic by device and destination over time, and what
//! each protocol says about itself. Read-only, bounded in packets and in time, and without payloads.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::net::IpAddr;
use std::path::Path;
use std::time::Duration;

use wsbuilder::sqlite::{DbError, Row, Value};
use wsbuilder::{obj, params, Json};

use crate::files::{items, text, unix_now};
use crate::tunnel::config;
use crate::tunnel::dns::is_private;
use crate::{db, Res};

/// Packets read at most for one view; older ones of the window are left out, and the answer says so.
const MAX_PACKETS: i64 = 200_000;
const MAX_LOOKUPS: i64 = 20_000;
const BUDGET: Duration = Duration::from_secs(4);
/// Seconds of a view and of each point of its chart.
const WINDOWS: [(i64, i64); 6] = [(120, 1), (300, 2), (900, 5), (3600, 20), (21_600, 120), (86_400, 600)];
/// Lines of a chart; the rest are added up in one more.
const LINES: usize = 7;
const MAX_LINKS: usize = 60;

/// The devices of the VPN and the addresses of the server, to tell each side of a packet.
#[derive(Default)]
pub struct Peers {
    names: HashMap<String, String>,
    servers: BTreeSet<String>,
}

fn canonical(ip: &str) -> String {
    ip.parse::<IpAddr>().map_or_else(|_| ip.to_string(), |ip| ip.to_string())
}

impl Peers {
    /// Empty without a server.
    pub fn load() -> Peers {
        let server = config::load().unwrap_or_else(|_| Json::object());
        let mut peers = Peers::default();
        for peer in items(&server, "peers") {
            for ip in [text(peer, "ip"), text(peer, "ip6")].into_iter().filter(|ip| !ip.is_empty()) {
                peers.names.insert(canonical(ip), text(peer, "name").into());
            }
        }
        peers.servers = [text(&server, "server_ip"), text(&server, "server_ip6")].into_iter().filter(|ip| !ip.is_empty()).map(canonical).collect();
        peers
    }

    pub fn name<'a>(&'a self, ip: &'a str) -> &'a str {
        self.names.get(ip).map_or(ip, String::as_str)
    }

    /// True when the sender is the device. Without a known device, the private side is.
    fn is_sent(&self, src: &str, dst: &str) -> bool {
        let is_private = |ip: &str| ip.parse().is_ok_and(is_private);
        match (self.names.contains_key(src), self.names.contains_key(dst)) {
            (true, _) => true,
            (false, true) => false,
            _ => is_private(src) || !is_private(dst),
        }
    }
}

/// What a view asks for, from the query string.
#[derive(Debug, Clone)]
pub struct Ask {
    pub seconds: i64,
    step: i64,
    pub device: Option<String>,
    protocols: Vec<String>,
    search: String,
}

impl Ask {
    pub fn read(query: &[(String, String)]) -> Res<Ask> {
        let mut ask = Ask { seconds: 300, step: 2, device: None, protocols: vec![], search: String::new() };
        for (key, value) in query.iter().map(|(key, value)| (key.as_str(), value.trim())).filter(|(_, value)| !value.is_empty()) {
            match key {
                "seconds" => {
                    let window = WINDOWS.iter().find(|(seconds, _)| value.parse() == Ok(*seconds));
                    let known = || WINDOWS.map(|(seconds, _)| seconds.to_string()).join(", ");
                    (ask.seconds, ask.step) = *window.ok_or_else(|| format!("seconds must be one of {}.", known()))?;
                }
                "device" => ask.device = Some(value.parse::<IpAddr>().map_err(|_| "device must be an IP address.")?.to_string()),
                "protocol" => {
                    let valid = |name: &str| (1..=32).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b));
                    ask.protocols = value.to_ascii_lowercase().split(',').map(String::from).collect();
                    if ask.protocols.len() > 12 || !ask.protocols.iter().all(|name| valid(name)) {
                        return Err("Invalid protocol.".into());
                    }
                }
                "search" if value.chars().count() <= 256 => ask.search = value.to_ascii_lowercase(),
                _ => return Err(format!("Views accept seconds, device, protocol and search, not {key}.")),
            }
        }
        Ok(ask)
    }

    pub fn of(mut self, protocols: &[&str]) -> Ask {
        self.protocols = protocols.iter().map(|name| name.to_string()).collect();
        self
    }

    /// Start of the window, at a whole point so that the points do not change between two questions.
    fn start(&self, now: f64) -> f64 {
        (((now / self.step as f64).floor() as i64 + 1) * self.step - self.seconds) as f64
    }

    /// Conditions of the window and their values.
    fn clause(&self, since: f64) -> (String, Vec<Value>) {
        let (mut clause, mut values) = ("created_at >= ?".to_string(), params![since].to_vec());
        if !self.protocols.is_empty() {
            clause += &format!(" AND proto IN ({})", vec!["?"; self.protocols.len()].join(","));
            values.extend(self.protocols.iter().map(|name| Value::from(name.as_str())));
        }
        if let Some(device) = &self.device {
            clause += " AND (src_ip=? OR dst_ip=?)";
            values.extend([Value::from(device.as_str()), Value::from(device.as_str())]);
        }
        (clause, values)
    }
}

fn word(row: &Row, at: usize) -> &str {
    row.at(at).and_then(Value::as_str).unwrap_or("")
}

fn real(row: &Row, at: usize) -> f64 {
    row.at(at).and_then(Value::as_f64).unwrap_or(0.0)
}

fn whole(row: &Row, at: usize) -> i64 {
    row.at(at).and_then(Value::as_i64).unwrap_or(0)
}

fn names(set: &BTreeSet<String>) -> Json {
    Json::Array(set.iter().take(20).map(|name| name.as_str().into()).collect())
}

/// Runs `sql`; the error is a sentence for the person who looks at the view.
fn run(path: &Path, sql: &str, values: &[Value]) -> Result<Vec<Row>, String> {
    if !path.is_file() {
        return Err("No VPN packet database yet. Start the VPN and connect a device.".into());
    }
    let found = db::read(path, BUDGET).and_then(|mut db| db.execute(sql, values));
    found.map(|found| found.rows).map_err(|error: DbError| {
        if error.is_interrupted() { "There is too much traffic in this window. Choose a shorter one or one device.".into() } else { "The packet database is unavailable.".into() }
    })
}

fn unavailable(message: String) -> Json {
    obj! { "available" => false, "now" => unix_now(), "message" => message }
}

// ---------------------------------------------------------------- Traffic

/// Packets of the same kind in one point of the chart.
struct Cell {
    slot: usize,
    device: String,
    remote: String,
    /// Name of the other side when the capture knows it.
    name: String,
    protocol: String,
    port: i64,
    version: String,
    sent: bool,
    packets: i64,
    bytes: f64,
    last: f64,
}

impl Cell {
    fn destination(&self) -> &str {
        if self.name.is_empty() { &self.remote } else { &self.name }
    }
}

#[derive(Default, Clone)]
struct Sum {
    up: f64,
    down: f64,
    packets: i64,
    last: f64,
}

impl Sum {
    fn add(&mut self, cell: &Cell) {
        *(if cell.sent { &mut self.up } else { &mut self.down }) += cell.bytes;
        self.packets += cell.packets;
        self.last = self.last.max(cell.last);
    }

    fn bytes(&self) -> f64 {
        self.up + self.down
    }

    fn write(&self, out: &mut Json) {
        out.set("up", self.up as i64).set("down", self.down as i64).set("packets", self.packets).set("last", self.last);
    }
}

fn biggest<K: Ord>(sums: impl IntoIterator<Item = (K, Sum)>) -> Vec<(K, Sum)> {
    let mut list: Vec<(K, Sum)> = sums.into_iter().collect();
    list.sort_by(|(a, x), (b, y)| y.bytes().total_cmp(&x.bytes()).then_with(|| a.cmp(b)));
    list
}

/// The busiest lines by one property of the packets, each with its bytes per point, and the rest together.
fn lines<'a>(cells: &'a [Cell], slots: usize, key: impl Fn(&'a Cell) -> &'a str, name: impl Fn(&str) -> String) -> Json {
    let mut sums: HashMap<&str, Sum> = HashMap::new();
    cells.iter().for_each(|cell| sums.entry(key(cell)).or_default().add(cell));
    let sums = biggest(sums);
    let kept = if sums.len() <= LINES + 1 { sums.len() } else { LINES };
    let places: HashMap<&str, usize> = sums.iter().take(kept).enumerate().map(|(at, (key, _))| (*key, at)).collect();
    let mut points = vec![[vec![0i64; slots], vec![0i64; slots]]; sums.len().min(kept + 1)];
    for cell in cells {
        let line = places.get(key(cell)).copied().unwrap_or(kept);
        points[line][usize::from(!cell.sent)][cell.slot] += cell.bytes as i64;
    }
    let lines = points.into_iter().enumerate().map(|(at, [up, down])| {
        let (key, shown) = if at < kept { (sums[at].0, name(sums[at].0)) } else { ("", format!("{} more", sums.len() - kept)) };
        obj! { "key" => key, "name" => shown, "up" => up, "down" => down }
    });
    Json::Array(lines.collect())
}

/// Everything about the traffic of a window: lines for the chart, who talks to what, protocols and warnings.
pub fn traffic(path: &Path, peers: &Peers, ask: &Ask) -> Json {
    let now = unix_now();
    let start = ask.start(now);
    let (clause, mut values) = ask.clause(start);
    // A name that a DNS packet asks for is not the name of the DNS server.
    let sql = format!(
        "SELECT CAST((created_at - ?) / ? AS INTEGER), src_ip, dst_ip, proto, COALESCE(min(src_port, dst_port), 0), \
         CASE WHEN domain_source='dns' THEN '' ELSE COALESCE(domain,'') END, COALESCE(tls_version,''), COUNT(*), TOTAL(length), MAX(created_at), MIN(created_at) \
         FROM (SELECT created_at, src_ip, dst_ip, src_port, dst_port, proto, domain, domain_source, tls_version, length FROM packets \
         WHERE {clause} ORDER BY created_at DESC LIMIT {MAX_PACKETS}) GROUP BY 1,2,3,4,5,6,7"
    );
    values.splice(0..0, params![start, ask.step as f64].to_vec());
    let rows = match run(path, &sql, &values) {
        Ok(rows) => rows,
        Err(message) => return unavailable(message),
    };
    let slots = (ask.seconds / ask.step) as usize;
    let mut oldest = now;
    let cells: Vec<Cell> = rows
        .iter()
        .map(|row| {
            let (src, dst) = (word(row, 1), word(row, 2));
            let sent = peers.is_sent(src, dst);
            let (device, remote) = if sent { (src, dst) } else { (dst, src) };
            oldest = oldest.min(real(row, 10));
            Cell {
                // A clock that moved leaves packets "in the future": they count in the last point.
                slot: (whole(row, 0).max(0) as usize).min(slots - 1),
                device: device.into(), remote: remote.into(), name: word(row, 5).into(), protocol: word(row, 3).into(), port: whole(row, 4),
                version: word(row, 6).into(), sent, packets: whole(row, 7), bytes: real(row, 8), last: real(row, 9),
            }
        })
        .collect();
    let mut total = Sum::default();
    let (mut devices, mut protocols) = (HashMap::<&str, (Sum, BTreeSet<&str>)>::new(), HashMap::<&str, (Sum, BTreeSet<&str>, BTreeSet<&str>)>::new());
    let mut links = HashMap::<(&str, &str, i64, &str), (Sum, &str)>::new();
    for cell in &cells {
        total.add(cell);
        let device = devices.entry(&cell.device).or_default();
        device.0.add(cell);
        device.1.insert(cell.destination());
        let protocol = protocols.entry(&cell.protocol).or_default();
        protocol.0.add(cell);
        protocol.1.insert(&cell.device);
        protocol.2.insert(cell.destination());
        let link = links.entry((&cell.device, cell.destination(), cell.port, &cell.protocol)).or_insert((Sum::default(), &cell.remote));
        link.0.add(cell);
    }
    let destinations = cells.iter().map(Cell::destination).collect::<BTreeSet<_>>().len() as i64;
    let peer = |ip: &str| peers.name(ip).to_string();
    let as_is = |key: &str| key.to_string();
    let series = obj! {
        "device" => lines(&cells, slots, |cell| &cell.device, peer), "destination" => lines(&cells, slots, Cell::destination, as_is),
        "protocol" => lines(&cells, slots, |cell| &cell.protocol, as_is),
    };
    let found = findings(&cells, peers);
    let links_total = links.len();
    let links = biggest(links.iter().map(|(key, (sum, remote))| ((*key, *remote), sum.clone()))).into_iter().take(MAX_LINKS);
    let links = links.map(|(((device, destination, port, protocol), remote), sum)| {
        let mut out = obj! {
            "device" => device, "deviceName" => peers.name(device), "destination" => destination, "ip" => remote, "port" => port, "protocol" => protocol,
            "isPeer" => peers.names.contains_key(remote), "isServer" => peers.servers.contains(remote),
        };
        sum.write(&mut out);
        out
    });
    let devices = biggest(devices.iter().map(|(ip, (sum, _))| (*ip, sum.clone()))).into_iter().map(|(ip, sum)| {
        let mut out = obj! { "ip" => ip, "name" => peers.name(ip), "destinations" => devices[ip].1.len() as i64 };
        sum.write(&mut out);
        out
    });
    let protocols = biggest(protocols.iter().map(|(name, (sum, ..))| (*name, sum.clone()))).into_iter().map(|(name, sum)| {
        let mut out = obj! { "name" => name, "devices" => protocols[name].1.len() as i64, "destinations" => protocols[name].2.len() as i64 };
        sum.write(&mut out);
        out
    });
    let mut totals = obj! { "destinations" => destinations };
    total.write(&mut totals);
    let is_cut = total.packets >= MAX_PACKETS;
    obj! {
        "available" => true, "now" => now, "start" => start, "step" => ask.step, "slots" => slots as i64, "totals" => totals, "series" => series,
        "devices" => devices.collect::<Vec<_>>(), "links" => links.collect::<Vec<_>>(), "linksTotal" => links_total as i64,
        "protocols" => protocols.collect::<Vec<_>>(), "findings" => found, "cutAt" => is_cut.then_some(oldest),
    }
}

// --------------------------------------------------------------- Warnings

/// Protocols whose content anyone on the way can read: the name, and what is at stake.
const CLEAR: [(&str, &str); 15] = [
    ("http", "Pages, forms and cookies"), ("ftp", "Passwords and files"), ("telnet", "Passwords and commands"), ("pop3", "Mail and its password, unless it changes to TLS"),
    ("imap", "Mail and its password, unless it changes to TLS"), ("smtp", "Mail, unless it changes to TLS"), ("irc", "Messages"), ("nntp", "Messages"),
    ("redis", "Data and its password"), ("ldap", "Directory data and passwords"), ("snmp", "Device data and its community name"), ("tftp", "Files"),
    ("mqtt", "Sensor data and passwords"), ("syslog", "Logs"), ("sip", "Who calls whom"),
];
/// Protocols made for a local network.
const LOCAL: [&str; 11] = ["smb", "nbns", "ldap", "kerberos", "snmp", "radius", "modbus", "dnp3", "tftp", "redis", "rdp"];
const DOH: [&str; 8] =
    ["dns.google", "cloudflare-dns.com", "dns.quad9.net", "doh.opendns.com", "dns.adguard-dns.com", "dns.nextdns.io", "doh.cleanbrowsing.org", "mozilla.cloudflare-dns.com"];

/// What deserves a look in these packets. Facts of the capture, not proof of an attack.
fn findings(cells: &[Cell], peers: &Peers) -> Json {
    struct Found {
        protocol: String,
        title: String,
        detail: String,
        query: String,
        devices: BTreeSet<String>,
        targets: BTreeSet<String>,
        packets: i64,
    }
    let mut found: BTreeMap<(u8, String), Found> = BTreeMap::new();
    for cell in cells.iter().filter(|cell| cell.sent) {
        let is_public = !peers.servers.contains(&cell.remote) && !peers.names.contains_key(&cell.remote) && cell.remote.parse().is_ok_and(|ip| !is_private(ip));
        // Plain TCP of two services that the dissector does not read.
        let protocol = match (cell.protocol.as_str(), cell.port) {
            ("tcp", 23) => "telnet",
            ("tcp", 3389) => "rdp",
            (name, _) => name,
        };
        let mut note = |rank: u8, id: &str, title: String, detail: String, query: String| {
            let entry = found.entry((rank, format!("{id}:{protocol}"))).or_insert_with(|| Found {
                protocol: protocol.into(), title, detail, query, devices: BTreeSet::new(), targets: BTreeSet::new(), packets: 0,
            });
            entry.devices.insert(peers.name(&cell.device).into());
            entry.targets.insert(cell.destination().into());
            entry.packets += cell.packets;
        };
        let query = match protocol {
            "telnet" => "proto:tcp port:23".to_string(),
            "rdp" => "proto:tcp port:3389".into(),
            name => format!("proto:{name}"),
        };
        if matches!(cell.version.as_str(), "SSL 3.0" | "TLS 1.0" | "TLS 1.1") {
            note(0, "old-tls", format!("A device offers at most {}", cell.version), "These versions were withdrawn in 2021 (RFC 8996). Update the program that connects.".into(), query.clone());
        }
        if is_public && LOCAL.contains(&protocol) {
            note(0, "leak", format!("{} leaves for the Internet", protocol.to_uppercase()), "It is meant for a local network, and often carries names or credentials. A policy rule can stop it.".into(), query.clone());
        } else if let Some((_, what)) = CLEAR.iter().find(|(name, _)| *name == protocol && is_public) {
            note(1, "clear", format!("{} without encryption", protocol.to_uppercase()), format!("{what} can be read between this server and the destination."), query.clone());
        }
        if cell.port == 53 && is_public {
            note(1, "resolver", "A device asks another DNS server".into(), "The block lists and rules of this server do not apply. \"enforce\" in dns.json stops it.".into(), "port:53".into());
        }
        if cell.port == 853 {
            note(2, "dot", "DNS over TLS to another server".into(), "The block lists and rules of this server do not apply. \"enforce\" in dns.json stops it.".into(), "port:853".into());
        }
        if DOH.iter().any(|name| cell.name == *name) {
            note(2, "doh", "DNS over HTTPS to another server".into(), "The block lists and rules of this server do not see these questions, and a port rule cannot stop them.".into(), format!("host:{}", cell.name));
        }
    }
    let list = found.iter().map(|((rank, id), found)| {
        obj! {
            "id" => id.as_str(), "severity" => ["high", "medium", "low"][usize::from(*rank)], "protocol" => found.protocol.as_str(), "title" => found.title.as_str(),
            "detail" => found.detail.as_str(), "devices" => names(&found.devices), "targets" => names(&found.targets), "targetsTotal" => found.targets.len() as i64,
            "packets" => found.packets, "query" => found.query.as_str(),
        }
    });
    Json::Array(list.collect())
}

// -------------------------------------------------------------------- DNS

fn count_list(counts: HashMap<String, i64>, most: usize) -> Json {
    let mut list: Vec<(String, i64)> = counts.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    Json::Array(list.into_iter().take(most).map(|(name, count)| obj! { "name" => name, "count" => count }).collect())
}

#[derive(Default)]
struct Asked {
    queries: i64,
    failed: i64,
    devices: BTreeSet<String>,
    types: BTreeSet<String>,
    answer: String,
    last: f64,
}

struct Lookup {
    at: f64,
    device: String,
    resolver: String,
    name: String,
    kind: String,
    result: String,
    /// Time until the answer, when both packets are in the window.
    took: Option<f64>,
}

/// The DNS questions of the devices, each with its answer, from the packets on port 53.
pub fn dns(path: &Path, peers: &Peers, ask: &Ask) -> Json {
    let now = unix_now();
    let (start, slots) = (ask.start(now), (ask.seconds / ask.step) as usize);
    let (mut clause, mut values) = ask.clone().of(&["dns"]).clause(start);
    if !ask.search.is_empty() {
        clause += " AND instr(COALESCE(domain,''), ?) > 0";
        values.push(ask.search.as_str().into());
    }
    let sql = format!(
        "SELECT created_at, src_ip, dst_ip, src_port, dst_port, COALESCE(domain,''), COALESCE(dns_answer,''), summary FROM packets WHERE {clause} \
         ORDER BY created_at DESC LIMIT {MAX_LOOKUPS}"
    );
    let rows = match run(path, &sql, &values) {
        Ok(rows) => rows,
        Err(message) => return unavailable(message),
    };
    let mut lookups: Vec<Lookup> = Vec::new();
    let mut waiting: HashMap<(String, i64, String, String), usize> = HashMap::new();
    for row in rows.iter().rev() {
        let (at, name, summary) = (real(row, 0), word(row, 5), word(row, 7));
        // "DNS A example.com", and " → result" in the answers.
        let Some(rest) = summary.strip_prefix("DNS ").filter(|_| !name.is_empty()) else { continue };
        let (question, result) = rest.split_once(" → ").map_or((rest, None), |(question, result)| (question, Some(result)));
        let kind = question.split(' ').next().unwrap_or("");
        let is_answer = result.is_some();
        let (device, port, resolver) = if is_answer { (word(row, 2), whole(row, 4), word(row, 1)) } else { (word(row, 1), whole(row, 3), word(row, 2)) };
        let key = (device.to_string(), port, name.to_string(), kind.to_string());
        if let Some(known) = result.and_then(|_| waiting.remove(&key)) {
            let lookup: &mut Lookup = &mut lookups[known];
            (lookup.result, lookup.took) = (result.unwrap_or("").into(), Some((at - lookup.at).max(0.0)));
            continue;
        }
        if !is_answer {
            waiting.insert(key, lookups.len());
        }
        lookups.push(Lookup { at, device: device.into(), resolver: resolver.into(), name: name.into(), kind: kind.into(), result: result.unwrap_or("").into(), took: None });
    }
    let is_failed = |result: &str| matches!(result, "NXDOMAIN" | "SERVFAIL" | "REFUSED" | "error");
    let (mut asked, mut devices) = (HashMap::<&str, Asked>::new(), HashMap::<&str, (i64, i64)>::new());
    let (mut kinds, mut results, mut resolvers) = (HashMap::new(), HashMap::new(), HashMap::<&str, (i64, i64)>::new());
    // Questions in each point of the chart: answered, failed and without an answer.
    let mut points = [vec![0i64; slots], vec![0i64; slots], vec![0i64; slots]];
    let mut times: Vec<f64> = lookups.iter().filter_map(|lookup| lookup.took).collect();
    for lookup in &lookups {
        let failed = i64::from(is_failed(&lookup.result));
        let line = if failed > 0 { 1 } else if lookup.result.is_empty() { 2 } else { 0 };
        points[line][(((lookup.at - start) / ask.step as f64).max(0.0) as usize).min(slots - 1)] += 1;
        let entry = asked.entry(&lookup.name).or_default();
        entry.queries += 1;
        entry.failed += failed;
        entry.devices.insert(peers.name(&lookup.device).into());
        entry.types.insert(lookup.kind.clone());
        entry.last = lookup.at;
        if !lookup.result.is_empty() {
            entry.answer.clone_from(&lookup.result);
        }
        let device = devices.entry(&lookup.device).or_default();
        *device = (device.0 + 1, device.1 + failed);
        let resolver = resolvers.entry(&lookup.resolver).or_default();
        *resolver = (resolver.0 + 1, resolver.1 + i64::from(lookup.result.is_empty()));
        *kinds.entry(lookup.kind.clone()).or_default() += 1;
        let outcome = match lookup.result.as_str() {
            "" => "no answer seen",
            result if is_failed(result) || result == "no addresses" => result,
            _ => "answered",
        };
        *results.entry(outcome.to_string()).or_default() += 1;
    }
    times.sort_by(f64::total_cmp);
    let at = |share: f64| times.get(((times.len() as f64 * share) as usize).min(times.len().saturating_sub(1))).map(|time| time * 1000.0);
    let failed: i64 = devices.values().map(|(_, failed)| failed).sum();
    let mut top: Vec<(&&str, &Asked)> = asked.iter().collect();
    top.sort_by(|a, b| b.1.queries.cmp(&a.1.queries).then_with(|| a.0.cmp(b.0)));
    let top = top.into_iter().take(100).map(|(name, entry)| {
        obj! {
            "name" => *name, "queries" => entry.queries, "failed" => entry.failed, "devices" => names(&entry.devices), "types" => names(&entry.types),
            "answer" => entry.answer.as_str(), "last" => entry.last,
        }
    });
    let history = lookups.iter().rev().take(300).map(|lookup| {
        obj! {
            "at" => lookup.at, "device" => lookup.device.as_str(), "deviceName" => peers.name(&lookup.device), "resolver" => lookup.resolver.as_str(),
            "name" => lookup.name.as_str(), "type" => lookup.kind.as_str(), "result" => lookup.result.as_str(), "ms" => lookup.took.map(|took| took * 1000.0),
            "failed" => is_failed(&lookup.result),
        }
    });
    let mut devices: Vec<(&str, (i64, i64))> = devices.into_iter().collect();
    devices.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    let devices = devices.into_iter().map(|(ip, (queries, failed))| obj! { "ip" => ip, "name" => peers.name(ip), "queries" => queries, "failed" => failed });
    let mut resolvers: Vec<(&str, (i64, i64))> = resolvers.into_iter().collect();
    resolvers.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    let resolvers = resolvers.into_iter().take(20).map(|(ip, (queries, silent))| {
        obj! { "ip" => ip, "queries" => queries, "unanswered" => silent, "isServer" => peers.servers.contains(ip) }
    });
    let [answered, refused, silent] = points;
    let line = |key: &str, name: &str, count: Vec<i64>| obj! { "key" => key, "name" => name, "down" => count, "up" => Json::array() };
    obj! {
        "start" => start, "step" => ask.step, "slots" => slots as i64,
        "series" => vec![line("answered", "Answered", answered), line("failed", "Failed", refused), line("silent", "No answer seen", silent)],
        "available" => true, "now" => now, "history" => history.collect::<Vec<_>>(), "names" => top.collect::<Vec<_>>(), "devices" => devices.collect::<Vec<_>>(),
        "resolvers" => resolvers.collect::<Vec<_>>(), "types" => count_list(kinds, 12), "results" => count_list(results, 12),
        "totals" => obj! { "queries" => lookups.len() as i64, "names" => asked.len() as i64, "failed" => failed, "msMedian" => at(0.5), "ms95" => at(0.95) },
        "cut" => rows.len() as i64 >= MAX_LOOKUPS,
    }
}

// --------------------------------------------------------------- HTTP, TLS

/// Requests that crossed the VPN without encryption, newest first.
pub fn plain_http(path: &Path, peers: &Peers, ask: &Ask) -> Json {
    let (clause, values) = ask.clone().of(&["http"]).clause(unix_now() - ask.seconds as f64);
    let sql = format!(
        "SELECT id, created_at, src_ip, dst_ip, dst_port, http_method, COALESCE(http_host,''), summary FROM packets WHERE {clause} \
         AND http_method IS NOT NULL ORDER BY created_at DESC LIMIT 5000"
    );
    let Ok(rows) = run(path, &sql, &values) else { return Json::array() };
    let mut hosts: HashMap<String, (i64, BTreeSet<String>, f64, String)> = HashMap::new();
    for row in &rows {
        let host = Some(word(row, 6)).filter(|host| !host.is_empty()).unwrap_or(word(row, 3));
        let entry = hosts.entry(host.into()).or_insert_with(|| (0, BTreeSet::new(), real(row, 1), word(row, 7).trim_start_matches("HTTP ").into()));
        entry.0 += 1;
        entry.1.insert(peers.name(word(row, 2)).into());
    }
    let mut hosts: Vec<_> = hosts.into_iter().collect();
    hosts.sort_by(|a, b| b.1 .0.cmp(&a.1 .0).then_with(|| a.0.cmp(&b.0)));
    let hosts = hosts.into_iter().take(50).map(|(host, (requests, devices, last, latest))| {
        obj! { "host" => host, "requests" => requests, "devices" => names(&devices), "last" => last, "latest" => latest }
    });
    Json::Array(hosts.collect())
}

#[derive(Default)]
struct Site {
    hellos: i64,
    quic: i64,
    versions: BTreeSet<String>,
    alpn: BTreeSet<String>,
    devices: BTreeSet<String>,
    last: f64,
}

/// Names, versions and fingerprints of the TLS and QUIC connections that the devices opened.
pub fn tls(path: &Path, peers: &Peers, ask: &Ask) -> Json {
    let now = unix_now();
    let (mut clause, mut values) = ask.clone().of(&["tls", "quic"]).clause(now - ask.seconds as f64);
    if !ask.search.is_empty() {
        clause += " AND instr(COALESCE(domain,''), ?) > 0";
        values.push(ask.search.as_str().into());
    }
    let sql = format!(
        "SELECT src_ip, dst_ip, proto, COALESCE(domain,''), COALESCE(tls_version,''), COALESCE(tls_alpn,''), COALESCE(tls_ja4,''), COUNT(*), MAX(created_at) FROM \
         (SELECT created_at, src_ip, dst_ip, proto, domain, tls_version, tls_alpn, tls_ja4 FROM packets WHERE {clause} \
         AND (tls_version IS NOT NULL OR (proto='quic' AND summary='QUIC handshake')) ORDER BY created_at DESC LIMIT {MAX_LOOKUPS}) GROUP BY 1,2,3,4,5,6,7"
    );
    let rows = match run(path, &sql, &values) {
        Ok(rows) => rows,
        Err(message) => return unavailable(message),
    };
    let mut sites: HashMap<String, Site> = HashMap::new();
    let (mut versions, mut alpn) = (HashMap::new(), HashMap::new());
    let mut programs: HashMap<String, (i64, BTreeSet<String>, BTreeSet<String>, f64)> = HashMap::new();
    for row in &rows {
        let (src, dst, is_quic, count) = (word(row, 0), word(row, 1), word(row, 2) == "quic", whole(row, 7));
        let sent = peers.is_sent(src, dst);
        if is_quic && !sent {
            continue; // the other half of the same handshakes
        }
        let (device, remote) = if sent { (src, dst) } else { (dst, src) };
        let name = Some(word(row, 3)).filter(|name| !name.is_empty()).unwrap_or(remote);
        let site = sites.entry(name.into()).or_default();
        *(if is_quic { &mut site.quic } else { &mut site.hellos }) += count;
        site.devices.insert(peers.name(device).into());
        site.last = site.last.max(real(row, 8));
        let version = if is_quic { "QUIC" } else { word(row, 4) };
        site.versions.insert(version.into());
        *versions.entry(version.to_string()).or_default() += count;
        for protocol in word(row, 5).split(',').filter(|protocol| !protocol.is_empty()) {
            site.alpn.insert(protocol.into());
            *alpn.entry(protocol.to_string()).or_default() += count;
        }
        if !word(row, 6).is_empty() {
            let program = programs.entry(word(row, 6).into()).or_default();
            program.0 += count;
            program.1.insert(peers.name(device).into());
            program.2.insert(name.into());
            program.3 = program.3.max(real(row, 8));
        }
    }
    let total = sites.len() as i64;
    let mut sites: Vec<(String, Site)> = sites.into_iter().collect();
    sites.sort_by(|a, b| (b.1.hellos + b.1.quic).cmp(&(a.1.hellos + a.1.quic)).then_with(|| a.0.cmp(&b.0)));
    let sites = sites.into_iter().take(150).map(|(name, site)| {
        obj! {
            "name" => name, "hellos" => site.hellos, "quic" => site.quic, "versions" => names(&site.versions), "alpn" => names(&site.alpn),
            "devices" => names(&site.devices), "last" => site.last,
        }
    });
    let mut programs: Vec<_> = programs.into_iter().collect();
    programs.sort_by(|a, b| b.1 .0.cmp(&a.1 .0).then_with(|| a.0.cmp(&b.0)));
    let programs = programs.into_iter().take(50).map(|(ja4, (count, devices, sites, last))| {
        obj! { "ja4" => ja4, "hellos" => count, "devices" => names(&devices), "sites" => names(&sites), "sitesTotal" => sites.len() as i64, "last" => last }
    });
    obj! {
        "available" => true, "now" => now, "sites" => sites.collect::<Vec<_>>(), "sitesTotal" => total, "versions" => count_list(versions, 8),
        "alpn" => count_list(alpn, 8), "programs" => programs.collect::<Vec<_>>(),
    }
}

// --------------------------------------------------------- Other protocols

/// The latest packets of some protocols and what they say most.
pub fn messages(path: &Path, peers: &Peers, ask: &Ask) -> Json {
    let now = unix_now();
    let (mut clause, mut values) = ask.clause(now - ask.seconds as f64);
    if !ask.search.is_empty() {
        clause += " AND instr(lower(summary), ?) > 0";
        values.push(ask.search.as_str().into());
    }
    let sql = format!(
        "SELECT id, created_at, src_ip, dst_ip, src_port, dst_port, proto, length, summary, COALESCE(domain,'') FROM packets WHERE {clause} \
         ORDER BY created_at DESC LIMIT 5000"
    );
    let rows = match run(path, &sql, &values) {
        Ok(rows) => rows,
        Err(message) => return unavailable(message),
    };
    // A summary that only repeats the addresses says nothing about the protocol.
    let says = rows.iter().map(|row| word(row, 8)).filter(|summary| !summary.contains(" → ") || summary.starts_with("DNS "));
    let mut counts = HashMap::new();
    says.for_each(|summary| *counts.entry(summary.to_string()).or_default() += 1);
    let latest = rows.iter().take(150).map(|row| {
        let (src, dst) = (word(row, 2), word(row, 3));
        let sent = peers.is_sent(src, dst);
        let (device, remote, port) = if sent { (src, dst, whole(row, 5)) } else { (dst, src, whole(row, 4)) };
        obj! {
            "id" => whole(row, 0), "at" => real(row, 1), "device" => device, "deviceName" => peers.name(device), "remote" => remote, "port" => port, "sent" => sent,
            "protocol" => word(row, 6), "length" => whole(row, 7), "summary" => word(row, 8), "name" => word(row, 9),
        }
    });
    obj! { "available" => true, "now" => now, "latest" => latest.collect::<Vec<_>>(), "messages" => count_list(counts, 20), "read" => rows.len() as i64 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capture::tests::with_payload;
    use crate::capture::Capture;
    use crate::files::{flag, home, int, num, packet_db, write_json};
    use crate::packet::tests::{build, build_udp};
    use crate::packet::{TCP, UDP};
    use crate::testkit::Sandbox;
    use crate::tls_hello::tests::hello;
    use crate::tunnel::dns::encode_name;

    const PHONE: &str = "10.77.0.2";
    const DNS: &str = "10.77.0.1";
    const WEB: &str = "93.184.216.34";

    /// A question, or its answer with a code and one address.
    fn dns_message(name: &str, answer: Option<(u8, Option<[u8; 4]>)>) -> Vec<u8> {
        let (flags, count) = answer.map_or(([1, 0], 0), |(code, ip)| ([0x81, 0x80 | code], u8::from(ip.is_some())));
        let mut out = [&[0, 1][..], &flags, &[0, 1, 0, count, 0, 0, 0, 0], &encode_name(name), &[0, 1, 0, 1]].concat();
        if let Some(ip) = answer.and_then(|(_, ip)| ip) {
            out.extend([&[0xc0, 12, 0, 1, 0, 1, 0, 0, 0, 60, 0, 4][..], &ip].concat());
        }
        out
    }

    fn ask(query: &[(&str, &str)]) -> Ask {
        Ask::read(&query.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect::<Vec<_>>()).unwrap()
    }

    fn store(packets: Vec<(f64, Vec<u8>)>) -> Peers {
        let peers = vec![obj! { "name" => "phone", "ip" => PHONE, "ip6" => "FD00::2" }, obj! { "name" => "laptop", "ip" => "10.77.0.3" }];
        write_json(&home().join("server.json"), &obj! { "server_ip" => DNS, "peers" => peers }).unwrap();
        let (capture, now) = (Capture::start().unwrap(), unix_now());
        for (ago, packet) in packets {
            assert!(capture.push(&(now - ago, packet.as_slice().into())));
        }
        Peers::load()
    }

    fn by<'a>(list: &'a Json, key: &str, value: &str) -> &'a Json {
        list.as_array().unwrap().iter().find(|row| text(row, key) == value).unwrap_or_else(|| panic!("no {value}: {list:?}"))
    }

    #[test]
    fn traffic_is_added_up_by_device_destination_and_protocol() {
        let _sandbox = Sandbox::new();
        let open = with_payload(build(PHONE, WEB, TCP, 40000, 443), &hello("example.com", &["h2"], &[0x0304]));
        let size = open.len() as i64;
        let peers = store(vec![
            (20.0, open),
            (10.0, build(WEB, PHONE, TCP, 443, 40000)),
            (9.0, build("10.77.0.3", "8.8.8.8", UDP, 5000, 53)),
            (8.0, build("10.77.0.3", PHONE, UDP, 5000, 9)),
            (9000.0, build("10.77.0.3", "9.9.9.9", UDP, 1, 2)),
        ]);
        let seen = traffic(&packet_db(), &peers, &ask(&[]));
        assert!(flag(&seen, "available"), "{seen:?}");
        let phone = by(seen.get("devices").unwrap(), "name", "phone");
        assert_eq!((int(phone, "up", 0), int(phone, "down", 0), int(phone, "destinations", 0)), (size, 40, 1));
        let link = &items(&seen, "links")[0];
        assert_eq!((text(link, "destination"), text(link, "ip"), int(link, "port", 0), text(link, "protocol")), ("example.com", WEB, 443, "tls"));
        // What goes from one device to another counts for the one that sends.
        let between = by(seen.get("links").unwrap(), "ip", PHONE);
        assert!(text(between, "deviceName") == "laptop" && flag(between, "isPeer"));
        let series = by(seen.get("series").and_then(|series| series.get("destination")).unwrap(), "key", "example.com");
        let up: Vec<i64> = items(series, "up").iter().filter_map(Json::as_i64).collect();
        assert_eq!((up.len() as i64, up.iter().sum::<i64>()), (int(&seen, "slots", 0), size));
        let at = num(&seen, "start") + up.iter().position(|bytes| *bytes > 0).unwrap() as f64 * 2.0;
        assert!((at - (unix_now() - 20.0)).abs() < 4.0, "the point is the one of its time");

        let only = traffic(&packet_db(), &peers, &ask(&[("device", "10.77.0.3"), ("protocol", "dns")]));
        assert_eq!((items(&only, "devices").len(), int(only.get("totals").unwrap(), "packets", 0)), (1, 1));
        let resolver = by(seen.get("findings").unwrap(), "query", "port:53");
        assert_eq!((text(resolver, "severity"), resolver.get("devices").unwrap().dump()), ("medium", r#"["laptop"]"#.into()));
        assert!(!flag(&traffic(&home().join("none.db"), &peers, &ask(&[])), "available"));
    }

    #[test]
    fn many_destinations_share_the_last_line() {
        let _sandbox = Sandbox::new();
        let peers = store((1..=20).map(|n| (5.0, build(PHONE, &format!("8.8.4.{n}"), TCP, 4000, 443))).collect());
        let seen = traffic(&packet_db(), &peers, &ask(&[("seconds", "120")]));
        let lines = seen.get("series").map(|series| items(series, "destination").to_vec()).unwrap();
        assert_eq!((lines.len(), text(&lines[LINES], "key"), text(&lines[LINES], "name")), (LINES + 1, "", "13 more"));
        let total: i64 = lines.iter().flat_map(|line| items(line, "up").to_vec()).filter_map(|bytes| bytes.as_i64()).sum();
        assert_eq!(total, 20 * 40);
    }

    #[test]
    fn questions_meet_their_answers() {
        let _sandbox = Sandbox::new();
        let query = |ago, port, name: &str| (ago, build_udp(PHONE, DNS, port, 53, &dns_message(name, None)));
        let answer = |ago, port, name: &str, code, ip| (ago, build_udp(DNS, PHONE, 53, port, &dns_message(name, Some((code, ip)))));
        let peers = store(vec![
            query(10.0, 5000, "good.example"), answer(9.95, 5000, "good.example", 0, Some([1, 2, 3, 4])),
            query(8.0, 5001, "bad.example"), answer(7.9, 5001, "bad.example", 3, None),
            query(6.0, 5002, "good.example"),
        ]);
        let seen = dns(&packet_db(), &peers, &ask(&[]));
        let totals = seen.get("totals").unwrap();
        assert_eq!((int(totals, "queries", 0), int(totals, "names", 0), int(totals, "failed", 0)), (3, 2, 1), "{seen:?}");
        let history = items(&seen, "history");
        assert_eq!((text(&history[0], "result"), text(&history[1], "result"), text(&history[2], "result")), ("", "NXDOMAIN", "1.2.3.4"));
        assert!(text(&history[2], "deviceName") == "phone" && (30.0..80.0).contains(&num(&history[2], "ms")) && flag(&history[1], "failed"));
        let counts = |key| items(by(seen.get("series").unwrap(), "key", key), "down").iter().filter_map(Json::as_i64).sum::<i64>();
        assert_eq!((counts("answered"), counts("failed"), counts("silent")), (1, 1, 1));
        let good = by(seen.get("names").unwrap(), "name", "good.example");
        assert_eq!((int(good, "queries", 0), text(good, "answer")), (2, "1.2.3.4"));
        let resolver = &items(&seen, "resolvers")[0];
        assert!(flag(resolver, "isServer") && int(resolver, "unanswered", 0) == 1);
        let found = dns(&packet_db(), &peers, &ask(&[("search", "BAD")]));
        assert_eq!(items(&found, "history").len(), 1);
    }

    #[test]
    fn protocols_tell_what_they_are_about() {
        let _sandbox = Sandbox::new();
        let peers = store(vec![
            (9.0, with_payload(build(PHONE, WEB, TCP, 40000, 443), &hello("new.example", &["h2"], &[0x0304]))),
            (8.0, with_payload(build(PHONE, WEB, TCP, 40001, 443), &hello("old.example", &[], &[0x0301]))),
            (7.0, with_payload(build(PHONE, WEB, TCP, 40002, 80), b"GET /a HTTP/1.1\r\nHost: plain.example\r\n\r\n")),
            (6.0, with_payload(build(PHONE, WEB, TCP, 40003, 22), b"SSH-2.0-OpenSSH_9.9\r\n")),
            (5.0, build(PHONE, WEB, TCP, 40004, 445)),
            (4.0, build(PHONE, "10.0.0.9", TCP, 40005, 23)),
        ]);
        let seen = tls(&packet_db(), &peers, &ask(&[]));
        let site = by(seen.get("sites").unwrap(), "name", "new.example");
        assert_eq!((site.get("versions").unwrap().dump(), site.get("alpn").unwrap().dump()), (r#"["TLS 1.3"]"#.into(), r#"["h2"]"#.into()));
        assert_eq!((items(&seen, "programs").len(), int(&seen, "sitesTotal", 0)), (2, 2));
        let plain = plain_http(&packet_db(), &peers, &ask(&[]));
        assert_eq!((text(by(&plain, "host", "plain.example"), "latest"), items(&seen, "versions").len()), ("GET /a HTTP/1.1", 2));
        let ssh = messages(&packet_db(), &peers, &ask(&[("protocol", "ssh")]));
        assert_eq!((text(&items(&ssh, "messages")[0], "name"), text(&items(&ssh, "latest")[0], "deviceName")), ("SSH-2.0-OpenSSH_9.9", "phone"));

        let warnings = traffic(&packet_db(), &peers, &ask(&[]));
        let warnings = warnings.get("findings").unwrap();
        assert!(text(by(warnings, "id", "old-tls:tls"), "title").contains("TLS 1.0") && text(by(warnings, "id", "clear:http"), "severity") == "medium");
        assert!(!warnings.dump().contains("telnet"), "a private destination is not the Internet: {warnings:?}");
    }

    #[test]
    fn bad_questions_are_refused() {
        for (key, value) in [("seconds", "7"), ("device", "x"), ("protocol", "a b"), ("other", "1"), ("search", &"x".repeat(300))] {
            assert!(Ask::read(&[(key.into(), value.into())]).is_err(), "{key}");
        }
        assert_eq!(ask(&[("seconds", "3600"), ("search", "")]).step, 20);
    }
}

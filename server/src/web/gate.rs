//! Which network interfaces may reach each service of this computer (the panel, the browser proxy, the VPN
//! listener), and which addresses a browser may call the panel by.
//!
//! The services listen on every IPv4 address; this decides per connection or datagram. A client belongs to the
//! interface its answers leave through (the main routing table), so a device on one network cannot come in through
//! the address that the computer has on another. The loopback, and this computer itself, are always allowed.

use std::ffi::CStr;
use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use wsbuilder::{obj, Json};

use crate::files::{items, text};
use crate::Res;

/// The interfaces and routes of the computer change rarely; reading them again every few seconds is enough.
const FRESH: Duration = Duration::from_secs(3);
const MAX_CHOSEN: usize = 64;
/// What the loopback is called in this module; it is always allowed.
pub const LOOPBACK: &str = "lo";

#[derive(Debug, Clone, Default, PartialEq)]
pub enum Choice {
    #[default]
    All,
    Only(Vec<String>),
}

impl Choice {
    /// From `web.json`: `"all"` or a list of interface names. Anything else means all, as before any choice.
    pub fn read(value: Option<&Json>) -> Choice {
        match value {
            Some(Json::Array(names)) => Choice::Only(names.iter().filter_map(Json::as_str).map(String::from).collect()),
            _ => Choice::All,
        }
    }

    /// Checks what the panel sends before it is saved.
    pub fn parse(value: &Json) -> Res<Choice> {
        let wrong = || format!("interfaces is \"all\" or a list of up to {MAX_CHOSEN} interface names, such as [\"eth0\"].");
        match value {
            Json::Str(all) if all == "all" => Ok(Choice::All),
            Json::Array(names) if names.len() <= MAX_CHOSEN => {
                let mut chosen = Vec::new();
                for name in names {
                    let name = name.as_str().filter(|name| is_name(name)).ok_or_else(wrong)?;
                    if name != LOOPBACK && !chosen.iter().any(|known| known == name) {
                        chosen.push(name.to_string());
                    }
                }
                Ok(Choice::Only(chosen))
            }
            _ => Err(wrong()),
        }
    }

    pub fn to_json(&self) -> Json {
        match self {
            Choice::All => "all".into(),
            Choice::Only(names) => Json::Array(names.iter().map(|name| name.as_str().into()).collect()),
        }
    }

    pub fn allows(&self, interface: &str) -> bool {
        interface == LOOPBACK || matches!(self, Choice::All) || matches!(self, Choice::Only(names) if names.iter().any(|name| name == interface))
    }
}

/// Names as Linux accepts them: at most 15 bytes, no slash or space.
fn is_name(name: &str) -> bool {
    (1..=15).contains(&name.len()) && name.bytes().all(|byte| byte.is_ascii_alphanumeric() || b"._-@:".contains(&byte))
}

#[derive(Debug, Clone, PartialEq)]
pub struct Address {
    pub interface: String,
    pub ip: Ipv4Addr,
}

#[derive(Debug, Clone, PartialEq)]
struct Route {
    interface: String,
    destination: u32,
    mask: u32,
    metric: u32,
}

/// What the computer looks like now.
#[derive(Debug, Clone, Default)]
pub struct Table {
    pub addresses: Vec<Address>,
    /// IPv6 addresses of this computer: no service listens on them, but the proxy must know them as its own.
    pub addresses6: Vec<IpAddr>,
    routes: Vec<Route>,
    hostname: String,
}

impl Table {
    pub fn read() -> Table {
        let routes = std::fs::read_to_string("/proc/net/route").map(|text| parse_routes(&text)).unwrap_or_default();
        let (addresses, addresses6) = addresses();
        Table { addresses, addresses6, routes, hostname: hostname() }
    }

    /// The name that Avahi gives to this computer on its networks, when it runs.
    pub fn local_name(&self) -> Option<String> {
        let is_announced = !self.hostname.is_empty() && !self.hostname.contains('.') && std::path::Path::new("/run/avahi-daemon/socket").exists();
        is_announced.then(|| format!("{}.local", self.hostname.to_ascii_lowercase()))
    }

    /// Whether this address leads to this computer.
    pub fn is_own(&self, ip: IpAddr) -> bool {
        let ip = match ip {
            IpAddr::V6(v6) => v6.to_ipv4_mapped().map_or(ip, IpAddr::V4),
            v4 => v4,
        };
        ip.is_loopback() || ip.is_unspecified() || self.addresses.iter().any(|address| IpAddr::V4(address.ip) == ip) || self.addresses6.contains(&ip)
    }

    /// The interface that answers this client; `lo` for this computer.
    pub fn interface_of(&self, client: IpAddr) -> Option<String> {
        let client = match client {
            IpAddr::V4(client) => client,
            IpAddr::V6(client) => match client.to_ipv4_mapped() {
                Some(client) => client,
                None => return client.is_loopback().then(|| LOOPBACK.into()),
            },
        };
        if client.is_loopback() || self.addresses.iter().any(|address| address.ip == client) {
            return Some(LOOPBACK.into());
        }
        let value = u32::from(client);
        let best = self.routes.iter().filter(|route| value & route.mask == route.destination).max_by(|a, b| {
            a.mask.count_ones().cmp(&b.mask.count_ones()).then(b.metric.cmp(&a.metric))
        });
        best.map(|route| route.interface.clone())
    }

    /// Whether a browser may call the panel by this name: an address of this computer, `localhost` or its own name.
    /// Names of other sites are refused, so that a page cannot point its own name at this computer.
    pub fn is_own_host(&self, host: &str, port: u16) -> bool {
        let Some((name, given)) = host.rsplit_once(':') else { return false };
        if given.parse::<u16>().ok() != Some(port) {
            return false;
        }
        if let Ok(ip) = name.parse::<Ipv4Addr>() {
            return ip.is_loopback() || self.addresses.iter().any(|address| address.ip == ip);
        }
        let name = name.to_ascii_lowercase();
        let own = self.hostname.to_ascii_lowercase();
        name == "localhost" || !own.is_empty() && (name == own || name == format!("{own}.local"))
    }
}

/// Lines of `/proc/net/route`; the numbers are in the byte order of the computer.
fn parse_routes(text: &str) -> Vec<Route> {
    let number = |field: &str| u32::from_str_radix(field, 16).ok().map(|value| u32::from(Ipv4Addr::from(value.to_ne_bytes())));
    text.lines()
        .skip(1)
        .filter_map(|line| {
            let fields: Vec<&str> = line.split_whitespace().collect();
            let is_up = fields.get(3).and_then(|flags| u32::from_str_radix(flags, 16).ok()).is_some_and(|flags| flags & 1 != 0);
            if fields.len() < 8 || !is_up {
                return None;
            }
            let (destination, mask) = (number(fields[1])?, number(fields[7])?);
            Some(Route { interface: fields[0].into(), destination: destination & mask, mask, metric: fields[6].parse().ok()? })
        })
        .collect()
}

/// IPv4 addresses of the interfaces that are up, and their IPv6 addresses.
fn addresses() -> (Vec<Address>, Vec<IpAddr>) {
    let (mut found, mut found6) = (Vec::new(), Vec::new());
    let mut head: *mut libc::ifaddrs = std::ptr::null_mut();
    // SAFETY: getifaddrs fills `head`, which freeifaddrs releases below.
    if unsafe { libc::getifaddrs(&mut head) } != 0 {
        return (found, found6);
    }
    let mut cursor = head;
    while !cursor.is_null() {
        // SAFETY: a node of the list from getifaddrs, valid until freeifaddrs.
        let node = unsafe { &*cursor };
        cursor = node.ifa_next;
        if node.ifa_addr.is_null() || node.ifa_flags & libc::IFF_UP as u32 == 0 {
            continue;
        }
        // SAFETY: a non-null address of the node; its family says which structure it is.
        let family = libc::c_int::from(unsafe { (*node.ifa_addr).sa_family });
        if family == libc::AF_INET6 {
            // SAFETY: AF_INET6 addresses are sockaddr_in6.
            let bytes = unsafe { (*(node.ifa_addr as *const libc::sockaddr_in6)).sin6_addr.s6_addr };
            found6.push(IpAddr::from(bytes));
            continue;
        }
        if family != libc::AF_INET {
            continue;
        }
        // SAFETY: AF_INET addresses are sockaddr_in, and the name is a C string.
        let (ip, name) = unsafe { ((*(node.ifa_addr as *const libc::sockaddr_in)).sin_addr.s_addr, CStr::from_ptr(node.ifa_name)) };
        found.push(Address { interface: name.to_string_lossy().into_owned(), ip: Ipv4Addr::from(u32::from_be(ip)) });
    }
    // SAFETY: the list from getifaddrs, released once.
    unsafe { libc::freeifaddrs(head) };
    (found, found6)
}

fn hostname() -> String {
    let mut buffer = [0u8; 256];
    // SAFETY: the buffer is writable and its length is given.
    if unsafe { libc::gethostname(buffer.as_mut_ptr().cast(), buffer.len()) } != 0 {
        return String::new();
    }
    CStr::from_bytes_until_nul(&buffer).map(|name| name.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Addresses to open the panel from other devices: one per address of an allowed interface.
pub fn links(table: &Table, choice: &Choice, port: u16) -> Vec<(String, String)> {
    let allowed = |address: &&Address| !address.ip.is_loopback() && address.interface != LOOPBACK && choice.allows(&address.interface);
    table.addresses.iter().filter(allowed).map(|address| (format!("http://{}:{port}", address.ip), address.interface.clone())).collect()
}

/// Whether `ip` is a public address that is not this computer: model downloads and browsers of other computers
/// reach only these. The loopback, private
/// networks (the VPN among them), link-local, CGNAT, multicast and reserved ranges are refused, so that a download
/// cannot reach a service of the host or of the local network.
pub fn is_public(ip: IpAddr) -> bool {
    is_public_among(ip, &vpn4hound_common::net::own_addresses())
}

/// The same, for a computer with these addresses. An IPv4 address written as IPv6 (`::ffff:a.b.c.d`) is the same
/// address, so it is turned back into IPv4 before any check.
fn is_public_among(ip: IpAddr, own: &[IpAddr]) -> bool {
    let ip = match ip {
        IpAddr::V6(v6) => v6.to_ipv4_mapped().map_or(ip, IpAddr::V4),
        v4 => v4,
    };
    let v4 = |ip: Ipv4Addr| {
        let [a, b, c, _] = ip.octets();
        !(ip.is_unspecified() || ip.is_loopback() || ip.is_private() || ip.is_link_local() || ip.is_broadcast() || ip.is_multicast()
            || ip.is_documentation() || a == 0 || a >= 240 || (a == 100 && (64..128).contains(&b)) || (a == 192 && b == 0 && c == 0)
            || (a == 198 && (18..20).contains(&b)))
    };
    let public = match ip {
        IpAddr::V4(ip) => v4(ip),
        IpAddr::V6(ip) => match ip.to_ipv4_mapped() {
            Some(mapped) => v4(mapped),
            // Only global unicast (2000::/3), without Teredo (2001::/32), documentation (2001:db8::/32) and 6to4 (2002::/16),
            // which can carry an IPv4 address inside.
            None => {
                let [first, second, ..] = ip.segments();
                first & 0xe000 == 0x2000 && !(first == 0x2001 && (second == 0 || second == 0xdb8)) && first != 0x2002
            }
        },
    };
    let mapped = |own: &IpAddr| match own {
        IpAddr::V6(v6) => v6.to_ipv4_mapped().map_or(*own, IpAddr::V4),
        v4 => *v4,
    };
    public && !own.iter().map(mapped).any(|own| own == ip)
}

/// Every interface with an address, whether this choice allows it, and the chosen ones that are gone.
pub fn describe(table: &Table, choice: &Choice) -> Json {
    let mut rows: Vec<Json> = Vec::new();
    for address in table.addresses.iter().filter(|address| address.interface != LOOPBACK) {
        let ip = Json::from(address.ip.to_string());
        match rows.iter_mut().find(|row| text(row, "name") == address.interface) {
            Some(row) => {
                let mut known = items(row, "addresses").to_vec();
                known.push(ip);
                row.set("addresses", Json::Array(known));
            }
            None => rows.push(obj! { "name" => address.interface.as_str(), "addresses" => vec![ip], "allowed" => choice.allows(&address.interface) }),
        }
    }
    // Chosen interfaces that are down or gone stay visible, so that they can be removed.
    if let Choice::Only(names) = choice {
        for name in names.iter().filter(|name| !table.addresses.iter().any(|address| &address.interface == *name)) {
            rows.push(obj! { "name" => name.as_str(), "addresses" => Json::array(), "allowed" => true, "missing" => true });
        }
    }
    obj! { "choice" => choice.to_json(), "interfaces" => rows }
}

#[derive(Default)]
struct Inner {
    choice: Choice,
    table: Option<(Instant, Table)>,
    /// What the current choice says of each client seen since the table was read.
    verdicts: HashMap<IpAddr, bool>,
}

impl Inner {
    fn table(&mut self) -> &Table {
        if !self.table.as_ref().is_some_and(|(read, _)| read.elapsed() < FRESH) {
            self.table = Some((Instant::now(), Table::read()));
            self.verdicts.clear();
        }
        &self.table.as_ref().expect("just read").1
    }
}

/// The view of one service: its choice, and a table read again when it is a few seconds old.
#[derive(Default)]
pub struct Gate {
    inner: Mutex<Inner>,
}

impl Gate {
    pub fn new(choice: Choice) -> Gate {
        Gate { inner: Mutex::new(Inner { choice, ..Inner::default() }) }
    }

    fn inner(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn set(&self, choice: Choice) {
        let mut inner = self.inner();
        if inner.choice != choice {
            inner.choice = choice;
            inner.verdicts.clear();
        }
    }

    pub fn choice(&self) -> Choice {
        self.inner().choice.clone()
    }

    pub fn table(&self) -> Table {
        self.inner().table().clone()
    }

    /// Whether a choice lets this client in; otherwise the interface it comes through.
    pub fn admits(&self, choice: &Choice, client: SocketAddr) -> Result<(), String> {
        if *choice == Choice::All {
            return Ok(());
        }
        match self.inner().table().interface_of(client.ip()) {
            Some(interface) if choice.allows(&interface) => Ok(()),
            Some(interface) => Err(interface),
            None => Err("an unknown interface".into()),
        }
    }

    /// The same for the current choice, remembered per client: cheap enough for every datagram.
    pub fn allows(&self, client: SocketAddr) -> bool {
        let mut inner = self.inner();
        if inner.choice == Choice::All {
            return true;
        }
        let ip = client.ip();
        inner.table();
        if let Some(verdict) = inner.verdicts.get(&ip) {
            return *verdict;
        }
        if inner.verdicts.len() >= 4096 {
            inner.verdicts.clear();
        }
        let verdict = inner.table().interface_of(ip).is_some_and(|interface| inner.choice.allows(&interface));
        inner.verdicts.insert(ip, verdict);
        verdict
    }

    /// Whether this client is this computer.
    pub fn is_local(&self, client: SocketAddr) -> bool {
        self.inner().table().interface_of(client.ip()).as_deref() == Some(LOOPBACK)
    }

    pub fn describe(&self) -> Json {
        let mut inner = self.inner();
        let choice = inner.choice.clone();
        describe(inner.table(), &choice)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROUTES: &str = "Iface\tDestination\tGateway \tFlags\tRefCnt\tUse\tMetric\tMask\t\tMTU\tWindow\tIRTT\n\
        eth0\t00000000\t0101A8C0\t0003\t0\t0\t100\t00000000\t0\t0\t0\n\
        eth0\t0001A8C0\t00000000\t0001\t0\t0\t100\t00FFFFFF\t0\t0\t0\n\
        wlan0\t0001A8C0\t00000000\t0001\t0\t0\t600\t00FFFFFF\t0\t0\t0\n\
        docker0\t000011AC\t00000000\t0001\t0\t0\t0\t0000FFFF\t0\t0\t0\n\
        tun9\t00004D0A\t00000000\t0000\t0\t0\t0\t00FFFFFF\t0\t0\t0\n";

    fn table() -> Table {
        let address = |interface: &str, ip: &str| Address { interface: interface.into(), ip: ip.parse().unwrap() };
        let mut table = Table { addresses: vec![address("lo", "127.0.0.1"), address("eth0", "192.168.1.5"), address("docker0", "172.17.0.1")], ..Table::default() };
        table.routes = parse_routes(ROUTES);
        table.hostname = "Debian".into();
        table
    }

    #[test]
    fn clients_belong_to_the_interface_that_answers_them() {
        if u32::from_ne_bytes([1, 0, 0, 0]) != 1 {
            return; // the fixture is written as a little-endian computer prints it
        }
        let table = table();
        let of = |ip: &str| table.interface_of(ip.parse().unwrap());
        assert_eq!(table.routes.len(), 4, "routes that are down are ignored");
        for (ip, expected) in [
            ("192.168.1.40", "eth0"), ("172.17.0.2", "docker0"), ("8.8.8.8", "eth0"), ("127.0.0.9", "lo"), ("192.168.1.5", "lo"), ("10.77.0.2", "eth0"),
            ("::1", "lo"), ("::ffff:172.17.0.3", "docker0"),
        ] {
            assert_eq!(of(ip).as_deref(), Some(expected), "{ip}");
        }
        assert_eq!(Table::default().interface_of("8.8.8.8".parse().unwrap()), None);
        let only_docker = Choice::Only(vec!["docker0".into()]);
        assert!(only_docker.allows("lo") && only_docker.allows("docker0") && !only_docker.allows("eth0") && Choice::All.allows("wlan9"));
    }

    #[test]
    fn browsers_call_the_panel_by_its_own_names_only() {
        let table = table();
        for (host, expected) in [
            ("127.0.0.1:8765", true), ("192.168.1.5:8765", true), ("localhost:8765", true), ("debian:8765", true), ("DEBIAN.local:8765", true),
            ("192.168.1.6:8765", false), ("192.168.1.5:80", false), ("evil.example:8765", false), ("192.168.1.5", false), ("", false),
        ] {
            assert_eq!(table.is_own_host(host, 8765), expected, "{host}");
        }
    }

    #[test]
    fn own_public_addresses_are_refused_in_any_form() {
        let own: Vec<IpAddr> = vec!["93.184.216.34".parse().unwrap()];
        for form in ["93.184.216.34", "::ffff:93.184.216.34", "::ffff:5db8:d822"] {
            assert!(!is_public_among(form.parse().unwrap(), &own), "{form}");
        }
        assert!(is_public_among("::ffff:1.1.1.1".parse().unwrap(), &own) && is_public_among("1.1.1.1".parse().unwrap(), &own));
        assert!(!is_public_among("::ffff:10.0.0.1".parse().unwrap(), &[]));
    }

    #[test]
    fn choices_are_checked() {
        assert_eq!(Choice::parse(&"all".into()).unwrap(), Choice::All);
        assert_eq!(Choice::parse(&Json::parse(r#"["eth0", "lo", "eth0", "wlp2s0"]"#).unwrap()).unwrap(), Choice::Only(vec!["eth0".into(), "wlp2s0".into()]));
        for bad in [r#""some""#, r#"["eth 0"]"#, r#"["a/b"]"#, r#"[""]"#, r#"["0123456789abcdef"]"#, "[1]", "{}", "1"] {
            assert!(Choice::parse(&Json::parse(bad).unwrap()).is_err(), "{bad}");
        }
        assert_eq!(Choice::read(None), Choice::All);
        assert_eq!(Choice::read(Some(&Choice::Only(vec!["eth0".into()]).to_json())), Choice::Only(vec!["eth0".into()]));
        let links = links(&table(), &Choice::Only(vec!["docker0".into()]), 9);
        assert_eq!(links, vec![("http://172.17.0.1:9".to_string(), "docker0".to_string())]);
        assert!(!Table::read().addresses.is_empty(), "this computer has at least its loopback");
        let table = table();
        assert!(table.is_own("192.168.1.5".parse().unwrap()) && table.is_own("::1".parse().unwrap()) && table.is_own("0.0.0.0".parse().unwrap()));
        assert!(!table.is_own("192.168.1.6".parse().unwrap()) && table.is_own("::ffff:127.0.0.1".parse().unwrap()));
        let rows = describe(&table, &Choice::Only(vec!["eth0".into(), "gone0".into()]));
        let names: Vec<&str> = items(&rows, "interfaces").iter().map(|row| text(row, "name")).collect();
        assert_eq!(names, ["eth0", "docker0", "gone0"]);
        assert_eq!(items(&rows, "interfaces")[1].get("allowed"), Some(&Json::Bool(false)));
    }
}

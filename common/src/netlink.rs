//! Minimal rtnetlink client: links, addresses, routes and policy rules, without running `ip`.
//! Structures and constants follow linux/netlink.h, rtnetlink.h, if_addr.h and fib_rules.h.

use std::ffi::CString;
use std::io;
use std::net::IpAddr;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::sync::atomic::{AtomicU32, Ordering};

use crate::net::Cidr;

const REQUEST: u16 = 0x1;
const ACK: u16 = 0x4;
const DUMP: u16 = 0x300;
const CREATE_EXCL: u16 = 0x400 | 0x200;
const ERROR: u16 = 2;
const DONE: u16 = 3;
pub const MAIN: u32 = 254;
const SPORT_RANGE: u16 = 23; // FRA_SPORT_RANGE

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    V4,
    V6,
}

impl Family {
    pub fn of(ip: IpAddr) -> Family {
        if ip.is_ipv4() { Family::V4 } else { Family::V6 }
    }

    pub fn number(self) -> i64 {
        if self == Family::V4 { 4 } else { 6 }
    }

    fn af(self) -> u8 {
        (if self == Family::V4 { libc::AF_INET } else { libc::AF_INET6 }) as u8
    }
}

fn octets(ip: IpAddr) -> Vec<u8> {
    match ip {
        IpAddr::V4(ip) => ip.octets().to_vec(),
        IpAddr::V6(ip) => ip.octets().to_vec(),
    }
}

fn attr(out: &mut Vec<u8>, kind: u16, data: &[u8]) {
    out.extend_from_slice(&(4 + data.len() as u16).to_ne_bytes());
    out.extend_from_slice(&kind.to_ne_bytes());
    out.extend_from_slice(data);
    out.resize(out.len().next_multiple_of(4), 0);
}

fn find_u32(mut data: &[u8], wanted: u16) -> Option<u32> {
    while data.len() >= 4 {
        let length = u16::from_ne_bytes([data[0], data[1]]) as usize;
        let kind = u16::from_ne_bytes([data[2], data[3]]) & 0x3fff;
        if length < 4 || length > data.len() {
            return None;
        }
        if kind == wanted && length >= 8 {
            return Some(u32::from_ne_bytes(data[4..8].try_into().unwrap()));
        }
        data = &data[length.next_multiple_of(4).min(data.len())..];
    }
    None
}

/// rtmsg and fib_rule_hdr share this 12-byte layout.
fn header(family: Family, dst_len: u8, table: u32, protocol: u8, scope: u8, kind: u8) -> Vec<u8> {
    let table = if table < 256 { table as u8 } else { 0 };
    vec![family.af(), dst_len, 0, 0, table, protocol, scope, kind, 0, 0, 0, 0]
}

fn index(name: &str) -> io::Result<u32> {
    let name = CString::new(name).map_err(|_| io::Error::from_raw_os_error(libc::EINVAL))?;
    // SAFETY: `name` is a valid NUL-terminated string.
    match unsafe { libc::if_nametoindex(name.as_ptr()) } {
        0 => Err(io::Error::last_os_error()),
        found => Ok(found),
    }
}

fn check(result: libc::ssize_t) -> io::Result<usize> {
    usize::try_from(result).map_err(|_| io::Error::last_os_error())
}

/// Sends one request; returns the reply bodies of a dump, or nothing once acknowledged.
fn request(kind: u16, flags: u16, payload: &[u8]) -> io::Result<Vec<Vec<u8>>> {
    static SEQUENCE: AtomicU32 = AtomicU32::new(1);
    let sequence = SEQUENCE.fetch_add(1, Ordering::Relaxed);
    // SAFETY: plain socket(2); the descriptor is owned right away.
    let raw = unsafe { libc::socket(libc::AF_NETLINK, libc::SOCK_RAW | libc::SOCK_CLOEXEC, libc::NETLINK_ROUTE) };
    if raw < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: `raw` is a fresh descriptor nobody else owns.
    let socket = unsafe { OwnedFd::from_raw_fd(raw) };
    let mut message = Vec::with_capacity(16 + payload.len());
    message.extend_from_slice(&(16 + payload.len() as u32).to_ne_bytes());
    message.extend_from_slice(&kind.to_ne_bytes());
    message.extend_from_slice(&(REQUEST | flags).to_ne_bytes());
    message.extend_from_slice(&sequence.to_ne_bytes());
    message.extend_from_slice(&[0; 4]);
    message.extend_from_slice(payload);
    // SAFETY: the buffer is valid for its length.
    check(unsafe { libc::send(socket.as_raw_fd(), message.as_ptr().cast(), message.len(), 0) })?;
    let mut buffer = vec![0u8; 1 << 16];
    let mut replies = Vec::new();
    loop {
        // SAFETY: the buffer is valid for its length.
        let size = match check(unsafe { libc::recv(socket.as_raw_fd(), buffer.as_mut_ptr().cast(), buffer.len(), 0) }) {
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            other => other?,
        };
        let mut data = &buffer[..size];
        while data.len() >= 16 {
            let length = u32::from_ne_bytes(data[..4].try_into().unwrap()) as usize;
            let reply = u16::from_ne_bytes([data[4], data[5]]);
            let reply_sequence = u32::from_ne_bytes(data[8..12].try_into().unwrap());
            if length < 16 || length > data.len() {
                return Err(io::Error::new(io::ErrorKind::InvalidData, "malformed netlink reply"));
            }
            let body = &data[16..length];
            data = &data[length.next_multiple_of(4).min(data.len())..];
            if reply_sequence != sequence {
                continue;
            }
            match reply {
                ERROR => {
                    let code = -i32::from_ne_bytes(body.get(..4).and_then(|b| b.try_into().ok()).unwrap_or([0xff; 4]));
                    return match code {
                        0 => Ok(replies),
                        libc::EPERM | libc::EACCES => Err(io::Error::new(
                            io::ErrorKind::PermissionDenied,
                            "Network configuration needs CAP_NET_ADMIN (run as root)",
                        )),
                        code => Err(io::Error::from_raw_os_error(code)),
                    };
                }
                DONE => return Ok(replies),
                _ => replies.push(body.to_vec()),
            }
        }
    }
}

pub fn set_link_up(name: &str, mtu: Option<u32>) -> io::Result<()> {
    let mut payload = vec![0u8; 4]; // AF_UNSPEC, device type 0
    payload.extend_from_slice(&index(name)?.to_ne_bytes());
    payload.extend_from_slice(&(libc::IFF_UP as u32).to_ne_bytes());
    payload.extend_from_slice(&(libc::IFF_UP as u32).to_ne_bytes()); // change only IFF_UP
    if let Some(mtu) = mtu {
        attr(&mut payload, libc::IFLA_MTU, &mtu.to_ne_bytes());
    }
    request(libc::RTM_NEWLINK, ACK, &payload).map(drop)
}

pub fn add_address(name: &str, address: Cidr) -> io::Result<()> {
    let mut payload = vec![Family::of(address.ip).af(), address.prefix, 0, 0];
    payload.extend_from_slice(&index(name)?.to_ne_bytes());
    attr(&mut payload, libc::IFA_LOCAL, &octets(address.ip));
    attr(&mut payload, libc::IFA_ADDRESS, &octets(address.ip));
    request(libc::RTM_NEWADDR, ACK | CREATE_EXCL, &payload).map(drop)
}

/// `ip -4|-6 route add|del default dev DEV table TABLE [metric METRIC]`; 0 leaves the metric to the kernel.
pub fn default_route(add: bool, family: Family, dev: &str, table: u32, metric: u32) -> io::Result<()> {
    // Adding: protocol boot, scope link, unicast. Deleting: wildcards.
    let (protocol, scope, kind) = if add { (3, 253, 1) } else { (0, 255, 0) };
    let mut payload = header(family, 0, table, protocol, scope, kind);
    attr(&mut payload, libc::RTA_TABLE, &table.to_ne_bytes());
    attr(&mut payload, libc::RTA_OIF, &index(dev)?.to_ne_bytes());
    if metric != 0 {
        attr(&mut payload, libc::RTA_PRIORITY, &metric.to_ne_bytes());
    }
    let (message, flags) = if add { (libc::RTM_NEWROUTE, ACK | CREATE_EXCL) } else { (libc::RTM_DELROUTE, ACK) };
    request(message, flags, &payload).map(drop)
}

/// A policy rule for packets of this computer (`iif lo`). Without a table, it prohibits.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rule {
    pub family: Family,
    pub priority: u32,
    pub table: Option<u32>,
    pub from: Option<Cidr>,
    pub to: Option<Cidr>,
    /// Only this protocol (`IPPROTO_TCP`…) from these source ports, both included.
    pub sport: Option<(u8, u16, u16)>,
    /// Ignores the default route of the table.
    pub skip_default: bool,
}

impl Rule {
    pub fn new(family: Family, priority: u32, table: Option<u32>) -> Rule {
        Rule { family, priority, table, from: None, to: None, sport: None, skip_default: false }
    }

    /// `ip rule add|del`.
    pub fn set(&self, add: bool) -> io::Result<()> {
        let action = if self.table.is_some() { 1 } else { 8 }; // FR_ACT_TO_TBL, FR_ACT_PROHIBIT
        let mut payload = header(self.family, self.to.map_or(0, |net| net.prefix), self.table.unwrap_or(0), 0, 0, action);
        payload[2] = self.from.map_or(0, |net| net.prefix); // src_len
        attr(&mut payload, 6, &self.priority.to_ne_bytes()); // FRA_PRIORITY
        attr(&mut payload, 3, b"lo\0"); // FRA_IIFNAME
        for (kind, net) in [(1, self.to), (2, self.from)] {
            if let Some(net) = net {
                attr(&mut payload, kind, &octets(net.ip)); // FRA_DST, FRA_SRC
            }
        }
        if let Some(table) = self.table {
            attr(&mut payload, 15, &table.to_ne_bytes()); // FRA_TABLE
        }
        if self.skip_default {
            attr(&mut payload, 14, &0u32.to_ne_bytes()); // FRA_SUPPRESS_PREFIXLEN
        }
        if let Some((protocol, first, last)) = self.sport {
            attr(&mut payload, 22, &[protocol]); // FRA_IP_PROTO
            attr(&mut payload, SPORT_RANGE, &[first.to_ne_bytes(), last.to_ne_bytes()].concat());
        }
        let (message, flags) = if add { (libc::RTM_NEWRULE, ACK | CREATE_EXCL) } else { (libc::RTM_DELRULE, ACK) };
        request(message, flags, &payload)?;
        if add && !self.kept_ports()? {
            self.set(false)?;
            return Err(io::Error::new(io::ErrorKind::Unsupported, "this kernel has no routing rules by port (Linux 4.17)"));
        }
        Ok(())
    }

    /// Kernels before 4.17 ignore the ports, which would make the rule match everything.
    fn kept_ports(&self) -> io::Result<bool> {
        let Some((_, first, last)) = self.sport else { return Ok(true) };
        let [a, b, c, d] = [first.to_ne_bytes(), last.to_ne_bytes()].concat()[..] else { unreachable!() };
        let range = Some(u32::from_ne_bytes([a, b, c, d]));
        let found = request(libc::RTM_GETRULE, DUMP, &header(self.family, 0, 0, 0, 0, 0))?;
        let mut ours = found.iter().filter(|body| body.len() >= 12 && find_u32(&body[12..], 6) == Some(self.priority));
        Ok(ours.any(|body| find_u32(&body[12..], SPORT_RANGE) == range))
    }
}

/// `(priority, table)` of every policy rule of the family.
pub fn rules(family: Family) -> io::Result<Vec<(u32, u32)>> {
    let found = request(libc::RTM_GETRULE, DUMP, &header(family, 0, 0, 0, 0, 0))?;
    Ok(found
        .iter()
        .filter(|body| body.len() >= 12)
        .map(|body| (find_u32(&body[12..], 6).unwrap_or(0), find_u32(&body[12..], 15).unwrap_or(body[4].into())))
        .collect())
}

/// Number of routes in `table` for one family.
pub fn route_count(family: Family, table: u32) -> io::Result<usize> {
    let found = request(libc::RTM_GETROUTE, DUMP, &header(family, 0, 0, 0, 0, 0))?;
    Ok(found
        .iter()
        .filter(|body| body.len() >= 12)
        .filter(|body| find_u32(&body[12..], libc::RTA_TABLE).unwrap_or(body[4].into()) == table)
        .count())
}

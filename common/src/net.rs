//! IP address and interface name checks.

use std::fmt;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// `address/prefix`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cidr {
    pub ip: IpAddr,
    pub prefix: u8,
}

impl Cidr {
    /// Parses `ip/prefix`; without a prefix it is a single host.
    pub fn parse(text: &str) -> Option<Cidr> {
        let (ip, prefix) = match text.split_once('/') {
            Some((ip, prefix)) if !prefix.is_empty() && prefix.bytes().all(|b| b.is_ascii_digit()) => {
                (ip.parse::<IpAddr>().ok()?, Some(prefix.parse::<u8>().ok()?))
            }
            Some(_) => return None,
            None => (text.parse().ok()?, None),
        };
        let max = if ip.is_ipv4() { 32 } else { 128 };
        let prefix = prefix.unwrap_or(max);
        (prefix <= max).then_some(Cidr { ip, prefix })
    }

    pub fn is_ipv4(&self) -> bool {
        self.ip.is_ipv4()
    }

    /// First and last address of the network.
    pub fn bounds(&self) -> (IpAddr, IpAddr) {
        match self.ip {
            IpAddr::V4(ip) => {
                let host = u32::MAX.checked_shr(self.prefix.into()).unwrap_or(0);
                (Ipv4Addr::from(u32::from(ip) & !host).into(), Ipv4Addr::from(u32::from(ip) | host).into())
            }
            IpAddr::V6(ip) => {
                let host = u128::MAX.checked_shr(self.prefix.into()).unwrap_or(0);
                (Ipv6Addr::from(u128::from(ip) & !host).into(), Ipv6Addr::from(u128::from(ip) | host).into())
            }
        }
    }

    pub fn network(&self) -> IpAddr {
        self.bounds().0
    }

    pub fn contains(&self, ip: IpAddr) -> bool {
        let (first, last) = self.bounds();
        ip.is_ipv4() == self.is_ipv4() && first <= ip && ip <= last
    }
}

impl fmt::Display for Cidr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.ip, self.prefix)
    }
}

/// True for an address a remote host can own: not unspecified, loopback, multicast, link-local or reserved.
pub fn is_usable(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => {
            !(ip.is_unspecified() || ip.is_loopback() || ip.is_multicast() || ip.is_link_local() || ip.octets()[0] >= 240)
        }
        // Only global unicast (2000::/3), unique local (fc00::/7) and the old site-local block (fec0::/10).
        IpAddr::V6(ip) => {
            let head = ip.segments()[0];
            head & 0xe000 == 0x2000 || head & 0xfe00 == 0xfc00 || head & 0xffc0 == 0xfec0
        }
    }
}

/// True for an address of the public Internet: not of a private, shared, link-local, loopback, multicast or
/// reserved range.
pub fn is_internet(ip: IpAddr) -> bool {
    match ip.to_canonical() {
        IpAddr::V4(ip) => {
            let [a, b, ..] = ip.octets();
            is_usable(ip.into()) && !ip.is_private() && a != 0 && !(a == 100 && b & 0xc0 == 64)
        }
        IpAddr::V6(ip) => ip.segments()[0] & 0xe000 == 0x2000,
    }
}

/// Every address of the interfaces of this computer.
pub fn own_addresses() -> Vec<IpAddr> {
    let mut found = Vec::new();
    // SAFETY: the list is valid until freeifaddrs, and each address is read with the type of its family.
    unsafe {
        let mut list: *mut libc::ifaddrs = std::ptr::null_mut();
        if libc::getifaddrs(&mut list) != 0 {
            return found;
        }
        let mut next = list;
        while let Some(entry) = next.as_ref() {
            match entry.ifa_addr.as_ref().map(|address| i32::from(address.sa_family)) {
                Some(libc::AF_INET) => found.push(IpAddr::from((*entry.ifa_addr.cast::<libc::sockaddr_in>()).sin_addr.s_addr.to_ne_bytes())),
                Some(libc::AF_INET6) => found.push(IpAddr::from((*entry.ifa_addr.cast::<libc::sockaddr_in6>()).sin6_addr.s6_addr)),
                _ => {}
            }
            next = entry.ifa_next;
        }
        libc::freeifaddrs(list);
    }
    found
}

/// Interface of the best IPv4 default route of this computer, from `/proc/net/route`.
pub fn default_interface(routes: &str) -> Option<&str> {
    let default = |line| {
        let fields: Vec<&str> = str::split_whitespace(line).collect();
        let is_up = u32::from_str_radix(fields.get(3)?, 16).ok()? & 0x201 == 1; // RTF_UP without RTF_REJECT
        (fields[1] == "00000000" && *fields.get(7)? == "00000000" && is_up).then_some((fields[6].parse::<u32>().ok()?, fields[0]))
    };
    routes.lines().filter_map(default).min_by_key(|(metric, _)| *metric).map(|(_, name)| name)
}

/// A Linux interface name this project accepts (no path tricks, at most 15 bytes).
pub fn is_interface_name(name: &str) -> bool {
    (1..=15).contains(&name.len())
        && !name.starts_with('.')
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
}

/// Splits `host:port` or `[ipv6]:port`.
pub fn split_endpoint(text: &str) -> Option<(&str, u16)> {
    let (host, port) = text.rsplit_once(':')?;
    if port.is_empty() || !port.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let port = port.parse().ok().filter(|port| *port != 0)?;
    if let Some(inner) = host.strip_prefix('[').and_then(|h| h.strip_suffix(']')) {
        return inner.parse::<Ipv6Addr>().ok().map(|_| (inner, port));
    }
    let named = !host.is_empty() && host.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'));
    (named && host != "0.0.0.0").then_some((host, port))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cidr_bounds() {
        let net = Cidr::parse("10.77.0.2/24").unwrap();
        assert_eq!(net.bounds(), ("10.77.0.0".parse().unwrap(), "10.77.0.255".parse().unwrap()));
        assert!(net.contains("10.77.0.9".parse().unwrap()) && !net.contains("10.78.0.9".parse().unwrap()));
        assert!(!net.contains("::1".parse().unwrap()));
        assert_eq!(Cidr::parse("0.0.0.0/0").unwrap().bounds().1.to_string(), "255.255.255.255");
        assert_eq!(Cidr::parse("fd00::5/64").unwrap().network().to_string(), "fd00::");
        assert_eq!(Cidr::parse("1.2.3.4").unwrap().prefix, 32);
        for bad in ["", "1.2.3.4/", "1.2.3.4/33", "1.2.3.4/+8", "x/8", "1.2.3/8"] {
            assert!(Cidr::parse(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn usable_addresses() {
        for ok in ["1.1.1.1", "10.0.0.1", "2606:4700::1111", "fd00::1"] {
            assert!(is_usable(ok.parse().unwrap()), "{ok}");
        }
        for bad in ["0.0.0.0", "127.0.0.53", "224.0.0.251", "255.255.255.255", "169.254.1.1", "::", "::1", "fe80::1", "ff02::1", "4000::1"] {
            assert!(!is_usable(bad.parse().unwrap()), "{bad}");
        }
    }

    #[test]
    fn endpoints_and_names() {
        assert_eq!(split_endpoint("vpn.example.com:51821"), Some(("vpn.example.com", 51821)));
        assert_eq!(split_endpoint("[2001:db8::1]:1"), Some(("2001:db8::1", 1)));
        for bad in ["0.0.0.0:1", "host", "host:", "host:0", "host:65536", "host:+1", "2001:db8::1:5", "[1.2.3.4]:5", ":5", "a b:1"] {
            assert_eq!(split_endpoint(bad), None, "{bad}");
        }
        assert!(is_interface_name("vpn4h0") && is_interface_name("a.b-c_d"));
        for bad in ["", "..", "../escape", "a/b", "sixteen-letters!", "abcdefghijklmnop", "a b"] {
            assert!(!is_interface_name(bad), "{bad}");
        }
    }

    #[test]
    fn internet_and_own_addresses() {
        for far in ["8.8.8.8", "100.128.0.1", "2606:4700::1111"] {
            assert!(is_internet(far.parse().unwrap()), "{far}");
        }
        for near in ["10.0.0.1", "172.16.0.1", "192.168.0.1", "100.64.0.1", "169.254.169.254", "127.0.0.1", "0.1.2.3", "224.0.0.1", "255.255.255.255", "fd00::1", "fe80::1", "::1", "::ffff:10.0.0.1"] {
            assert!(!is_internet(near.parse().unwrap()), "{near}");
        }
        let _ = own_addresses(); // may be empty in a new network namespace
    }

    #[test]
    fn the_best_default_route_is_chosen() {
        let head = "Iface\tDestination\tGateway \tFlags\tRefCnt\tUse\tMetric\tMask\t\tMTU\tWindow\tIRTT\n";
        let wifi = "wlan0\t00000000\t010200C0\t0003\t0\t0\t600\t00000000\t0\t0\t0\n";
        let cable = "eth0\t00000000\t010200C0\t0003\t0\t0\t100\t00000000\t0\t0\t0\n";
        let rest = "eth1\t000200C0\t00000000\t0001\t0\t0\t0\t00FFFFFF\t0\t0\t0\n*\t00000000\t0\t0201\t0\t0\t0\t00000000\t0\t0\t0\nx\n";
        assert_eq!(default_interface(&[head, rest, wifi, cable].concat()), Some("eth0"));
        assert_eq!(default_interface(&[head, wifi].concat()), Some("wlan0"));
        assert_eq!(default_interface(&[head, rest].concat()), None);
    }
}

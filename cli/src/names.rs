//! A small DNS client. Each caller decides the way its questions leave.

use std::io;
use std::net::{IpAddr, UdpSocket};
use std::time::Duration;

use vpn4hound_common::crypto::random;

/// Contacted when nothing else is known.
pub const PUBLIC: [IpAddr; 2] = [IpAddr::V4(std::net::Ipv4Addr::new(1, 1, 1, 1)), IpAddr::V4(std::net::Ipv4Addr::new(9, 9, 9, 9))];

/// The servers of a `resolv.conf`.
pub fn nameservers(resolv_conf: &str) -> Vec<IpAddr> {
    resolv_conf.lines().filter_map(|line| line.trim().strip_prefix("nameserver")?.split_whitespace().next()?.parse().ok()).collect()
}

fn encode_name(host: &str) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    for label in host.strip_suffix('.').unwrap_or(host).split('.') {
        if label.is_empty() || label.len() > 63 || !label.is_ascii() {
            return None;
        }
        out.push(label.len() as u8);
        out.extend_from_slice(label.as_bytes());
    }
    out.push(0);
    (out.len() <= 255).then_some(out)
}

fn skip_name(data: &[u8], mut offset: usize) -> Option<usize> {
    for _ in 0..128 {
        match *data.get(offset)? {
            0 => return Some(offset + 1),
            length if length & 0xc0 == 0xc0 => return Some(offset + 2),
            length => offset += usize::from(length) + 1,
        }
    }
    None
}

/// Addresses of type `kind` (1 = A, 28 = AAAA) in a valid answer to `query`; `None` if it is malformed.
fn parse_answer(query: &[u8], data: &[u8], kind: u16) -> Option<Vec<IpAddr>> {
    let word = |at: usize| Some(u16::from_be_bytes([*data.get(at)?, *data.get(at + 1)?]));
    if data.get(..2)? != &query[..2] || data.len() < 12 || data[2] & 0x80 == 0 || data[3] & 15 != 0 {
        return None;
    }
    let mut offset = 12;
    for _ in 0..word(4)? {
        offset = skip_name(data, offset)? + 4;
    }
    let mut addresses = Vec::new();
    for _ in 0..word(6)? {
        offset = skip_name(data, offset)?;
        let (found, class, size) = (word(offset)?, word(offset + 2)?, usize::from(word(offset + 8)?));
        offset += 10;
        let value = data.get(offset..offset + size)?;
        if found == kind && class == 1 {
            if let Ok(raw) = <[u8; 4]>::try_from(value) {
                addresses.push(raw.into());
            } else if let Ok(raw) = <[u8; 16]>::try_from(value) {
                addresses.push(raw.into());
            }
        }
        offset += size;
    }
    Some(addresses)
}

/// Asks one server from a new socket, which `prepare` may tie to an interface.
pub fn ask(resolver: IpAddr, query: &[u8], timeout: Duration, prepare: impl Fn(&UdpSocket) -> io::Result<()>) -> io::Result<Vec<u8>> {
    let any: IpAddr = if resolver.is_ipv4() { [0u8; 4].into() } else { [0u8; 16].into() };
    let socket = UdpSocket::bind((any, 0))?;
    prepare(&socket)?;
    socket.set_read_timeout(Some(timeout))?;
    socket.connect((resolver, 53))?;
    socket.send(query)?;
    let mut data = vec![0u8; 4096];
    let size = socket.recv(&mut data)?;
    data.truncate(size);
    Ok(data)
}

/// Addresses of `host` from the first server that has any: IPv4 before IPv6.
pub fn resolve(host: &str, resolvers: &[IpAddr], ask: impl Fn(IpAddr, &[u8]) -> io::Result<Vec<u8>>) -> io::Result<Vec<IpAddr>> {
    if let Ok(ip) = host.parse() {
        return Ok(vec![ip]);
    }
    let name = encode_name(host).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "invalid DNS name"))?;
    for kind in [1u16, 28] {
        let mut query = random::<2>().to_vec();
        query.extend_from_slice(b"\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00");
        query.extend_from_slice(&name);
        query.extend_from_slice(&kind.to_be_bytes());
        query.extend_from_slice(&[0, 1]);
        for resolver in resolvers {
            let found = ask(*resolver, &query).ok().and_then(|data| parse_answer(&query, &data, kind));
            if let Some(found) = found.filter(|found| !found.is_empty()) {
                return Ok(found);
            }
        }
    }
    Err(io::Error::new(io::ErrorKind::NotFound, "DNS lookup failed"))
}

/// Addresses of `host` in a hosts file.
pub fn in_hosts(text: &str, host: &str) -> Vec<IpAddr> {
    let entry = |line: &str| {
        let mut words = line.split('#').next()?.split_whitespace();
        let ip = words.next()?.parse().ok()?;
        words.any(|name| name.eq_ignore_ascii_case(host)).then_some(ip)
    };
    text.lines().filter_map(entry).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(query: &[u8], records: &[(u16, &[u8])]) -> Vec<u8> {
        let mut data = query.to_vec();
        data[2..4].copy_from_slice(b"\x81\x80");
        data[7] = records.len() as u8;
        for (kind, value) in records {
            data.extend_from_slice(b"\xc0\x0c");
            data.extend_from_slice(&kind.to_be_bytes());
            data.extend_from_slice(b"\0\x01\0\0\0\x3c\0");
            data.push(value.len() as u8);
            data.extend_from_slice(value);
        }
        data
    }

    #[test]
    fn names_are_resolved_by_the_vpn_resolvers() {
        let (bad, good): (IpAddr, IpAddr) = ("192.0.2.1".parse().unwrap(), "192.0.2.2".parse().unwrap());
        let v4 = |resolver: IpAddr, query: &[u8]| {
            assert!(query[12..].starts_with(b"\x04echo\x04test\0"));
            if resolver == bad { Err(io::ErrorKind::TimedOut.into()) } else { Ok(answer(query, &[(5, b"\0"), (1, &[10, 77, 0, 1]), (1, &[10, 77, 0, 9])])) }
        };
        assert_eq!(resolve("echo.test.", &[bad, good], v4).unwrap(), ["10.77.0.1".parse::<IpAddr>().unwrap(), [10, 77, 0, 9].into()]);
        let v6 = |_, query: &[u8]| {
            let is_aaaa = query[query.len() - 3] == 28;
            Ok(answer(query, if is_aaaa { &[(28, &[0xfd; 16])] } else { &[] }))
        };
        assert!(resolve("echo.test", &[good], v6).unwrap()[0].is_ipv6());
        assert_eq!(resolve("10.1.2.3", &[], v4).unwrap()[0].to_string(), "10.1.2.3");
        for name in ["", "a..b", "ñ.example", &"a".repeat(64), &["abc"; 80].join(".")] {
            assert!(resolve(name, &[good], v4).is_err(), "{name}");
        }
    }

    #[test]
    fn hostile_answers_are_ignored() {
        let mut query = b"ab\x01\0\0\x01\0\0\0\0\0\0\x01x\0\0\x01\0\x01".to_vec();
        let good = answer(&query, &[(1, &[1, 2, 3, 4])]);
        assert!(parse_answer(&query, &good, 1).is_some());
        for size in 0..good.len() {
            assert_eq!(parse_answer(&query, &good[..size], 1), None, "{size}");
        }
        query[0] = b'z';
        assert_eq!(parse_answer(&query, &good, 1), None); // another transaction
        let mut failure = good.clone();
        failure[3] = 0x83;
        assert_eq!(parse_answer(b"ab", &failure, 1), None);
    }

    #[test]
    fn hosts_entries_are_found_by_any_of_their_names() {
        let text = "127.0.0.1 localhost\n192.0.2.7\tvpn.example VPN # home\n#192.0.2.8 vpn\n2001:db8::1 vpn\nx vpn\n";
        assert_eq!(in_hosts(text, "vpn").iter().map(IpAddr::to_string).collect::<Vec<_>>(), ["192.0.2.7", "2001:db8::1"]);
        assert!(in_hosts(text, "home").is_empty());
    }
}

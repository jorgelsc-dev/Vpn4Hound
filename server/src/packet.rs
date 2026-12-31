//! Bounded parsing of the IPv4/IPv6 packets that cross the tunnel. Extension header chains are limited, so
//! hostile packets cannot make it loop.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

pub const ICMP: u8 = 1;
pub const TCP: u8 = 6;
pub const UDP: u8 = 17;
pub const ICMP6: u8 = 58;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Packet {
    pub src: IpAddr,
    pub dst: IpAddr,
    pub protocol: u8,
    /// Where the transport header starts; `None` when this packet does not carry one that can be trusted.
    pub transport: Option<usize>,
    /// Where the packet ends, without link padding.
    pub end: usize,
}

pub fn u16_at(data: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes(data.get(at..at + 2)?.try_into().ok()?))
}

/// Metadata of a complete packet, or `None`.
pub fn parse(packet: &[u8]) -> Option<Packet> {
    match packet.first()? >> 4 {
        4 => ipv4(packet),
        6 => ipv6(packet),
        _ => None,
    }
}

fn ipv4(packet: &[u8]) -> Option<Packet> {
    let header = usize::from(packet[0] & 0x0f) * 4;
    let total = usize::from(u16_at(packet, 2)?);
    if packet.len() < 20 || header < 20 || total < header || total > packet.len() {
        return None;
    }
    let address = |at: usize| IpAddr::V4(Ipv4Addr::from(<[u8; 4]>::try_from(&packet[at..at + 4]).unwrap()));
    let first_fragment = u16_at(packet, 6)? & 0x1fff == 0;
    Some(Packet { src: address(12), dst: address(16), protocol: packet[9], transport: first_fragment.then_some(header), end: total })
}

fn ipv6(packet: &[u8]) -> Option<Packet> {
    let end = 40 + usize::from(u16_at(packet, 4)?);
    if end > packet.len() {
        return None;
    }
    let address = |at: usize| IpAddr::V6(Ipv6Addr::from(<[u8; 16]>::try_from(&packet[at..at + 16]).unwrap()));
    let result = |protocol, transport| Some(Packet { src: address(8), dst: address(24), protocol, transport, end });
    let (mut next, mut offset, mut fragmented) = (packet[6], 40, false);
    // Eight headers and 256 bytes are enough for real traffic.
    for _ in 0..8 {
        if !matches!(next, 0 | 43 | 44 | 51 | 60) {
            return result(next, (next != 59 && !fragmented).then_some(offset));
        }
        if offset + 8 > end {
            return None;
        }
        let length = match next {
            44 => {
                fragmented = true;
                if u16_at(packet, offset + 2)? >> 3 != 0 {
                    return result(packet[offset], None);
                }
                8
            }
            51 => (usize::from(packet[offset + 1]) + 2) * 4,
            _ => (usize::from(packet[offset + 1]) + 1) * 8,
        };
        next = packet[offset];
        offset += length;
        if offset > end || offset > 40 + 256 {
            return None;
        }
    }
    None
}

/// Source and destination port, when the packet carries them.
pub fn ports(packet: &[u8], info: &Packet) -> Option<(u16, u16)> {
    let at = info.transport.filter(|_| matches!(info.protocol, TCP | UDP))?;
    let data = &packet[..info.end];
    Some((u16_at(data, at)?, u16_at(data, at + 2)?))
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A minimal IPv4 packet with a 20-byte transport header.
    pub fn build(src: &str, dst: &str, protocol: u8, sport: u16, dport: u16) -> Vec<u8> {
        let mut out = vec![0x45, 0, 0, 40, 0, 0, 0, 0, 64, protocol, 0, 0];
        out.extend(src.parse::<Ipv4Addr>().unwrap().octets());
        out.extend(dst.parse::<Ipv4Addr>().unwrap().octets());
        out.extend(sport.to_be_bytes());
        out.extend(dport.to_be_bytes());
        out.resize(40, 0);
        out
    }

    /// An IPv4 UDP packet carrying `payload`.
    pub fn build_udp(src: &str, dst: &str, sport: u16, dport: u16, payload: &[u8]) -> Vec<u8> {
        let total = (28 + payload.len()) as u16;
        let mut out = vec![0x45, 0];
        out.extend(total.to_be_bytes());
        out.extend([0, 0, 0, 0, 64, UDP, 0, 0]);
        out.extend(src.parse::<Ipv4Addr>().unwrap().octets());
        out.extend(dst.parse::<Ipv4Addr>().unwrap().octets());
        out.extend(sport.to_be_bytes());
        out.extend(dport.to_be_bytes());
        out.extend((8 + payload.len() as u16).to_be_bytes());
        out.extend([0, 0]);
        out.extend(payload);
        out
    }

    pub fn build6(src: &str, dst: &str, next: u8, payload: &[u8]) -> Vec<u8> {
        let mut out = vec![0x60, 0, 0, 0];
        out.extend((payload.len() as u16).to_be_bytes());
        out.extend([next, 64]);
        out.extend(src.parse::<Ipv6Addr>().unwrap().octets());
        out.extend(dst.parse::<Ipv6Addr>().unwrap().octets());
        out.extend(payload);
        out
    }

    #[test]
    fn ipv4_headers() {
        let packet = build("10.77.0.2", "8.8.8.8", TCP, 40000, 443);
        let info = parse(&packet).unwrap();
        assert_eq!((info.src.to_string().as_str(), info.protocol, info.transport), ("10.77.0.2", TCP, Some(20)));
        assert_eq!(ports(&packet, &info), Some((40000, 443)));
        for (at, value) in [(0, 0x44), (0, 0x4f), (3, 41), (3, 10)] {
            let mut bad = packet.clone();
            bad[at] = value;
            assert!(parse(&bad).is_none() || value == 0x4f, "{at} {value}");
        }
        let mut fragment = packet;
        fragment[7] = 100;
        assert_eq!(parse(&fragment).unwrap().transport, None);
        for junk in [&b""[..], b"\x45", b"\x60\0\0", b"garbage"] {
            assert!(parse(junk).is_none());
        }
    }

    #[test]
    fn ipv6_extension_headers_are_walked_with_a_limit() {
        let tcp = [&[0x9c, 0x40, 0x01, 0xbb][..], &[0; 16]].concat();
        let hop = [&[TCP, 0, 0, 0, 0, 0, 0, 0][..], &tcp].concat();
        let packet = build6("fd00:77::2", "2606:4700::1111", 0, &hop);
        let info = parse(&packet).unwrap();
        assert_eq!((info.protocol, info.transport, ports(&packet, &info)), (TCP, Some(48), Some((40000, 443))));
        let later = build6("fd00::2", "fd00::3", 44, &[UDP, 0, 0, 8, 0, 0, 0, 0, 1, 2, 3, 4]);
        assert_eq!(parse(&later).unwrap().transport, None);
        assert!(parse(&packet[..packet.len() - 1]).is_none());
        assert!(parse(&build6("fd00::2", "fd00::3", 0, &[0; 80])).is_none()); // endless chain
        assert!(parse(&build6("fd00::2", "fd00::3", 0, &[TCP, 200, 0, 0, 0, 0, 0, 0])).is_none());
    }
}

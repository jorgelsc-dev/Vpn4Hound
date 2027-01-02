//! Answers to a device whose connection a rule refuses, so that its programs fail at once instead of waiting.

use std::net::IpAddr;

use crate::packet::{Packet, ICMP, ICMP6, TCP, UDP};
use crate::tunnel::dns::read_name;

fn sum(data: &[u8]) -> u32 {
    data.chunks(2).map(|pair| u32::from(pair[0]) << 8 | u32::from(*pair.get(1).unwrap_or(&0))).sum()
}

fn fold(mut sum: u32) -> u16 {
    while sum > 0xffff {
        sum = (sum & 0xffff) + (sum >> 16);
    }
    !(sum as u16)
}

fn octets(ip: IpAddr) -> Vec<u8> {
    match ip {
        IpAddr::V4(ip) => ip.octets().to_vec(),
        IpAddr::V6(ip) => ip.octets().to_vec(),
    }
}

/// An IP packet around `body`, whose checksum is at `checksum`.
fn wrap(src: IpAddr, dst: IpAddr, protocol: u8, mut body: Vec<u8>, checksum: usize) -> Vec<u8> {
    let addresses = [octets(src), octets(dst)].concat();
    // ICMP of IPv4 is the only one that does not cover the addresses.
    let pseudo = if protocol == ICMP { 0 } else { sum(&addresses) + u32::from(protocol) + body.len() as u32 };
    let value = fold(pseudo + sum(&body));
    let value = if value == 0 && protocol == UDP { 0xffff } else { value };
    body[checksum..checksum + 2].copy_from_slice(&value.to_be_bytes());
    let mut out = if src.is_ipv4() {
        let mut head = [&[0x45, 0][..], &(20 + body.len() as u16).to_be_bytes(), &[0, 0, 0x40, 0, 64, protocol, 0, 0], &addresses].concat();
        let value = fold(sum(&head)).to_be_bytes();
        head[10..12].copy_from_slice(&value);
        head
    } else {
        [&[0x60, 0, 0, 0][..], &(body.len() as u16).to_be_bytes(), &[protocol, 64], &addresses].concat()
    };
    out.extend(body);
    out
}

fn reset(src: IpAddr, dst: IpAddr, ports: (u16, u16), sequence: u32, acknowledged: u32) -> Vec<u8> {
    let body = [&ports.0.to_be_bytes()[..], &ports.1.to_be_bytes(), &sequence.to_be_bytes(), &acknowledged.to_be_bytes(), &[0x50, 0x14, 0, 0, 0, 0, 0, 0]].concat();
    wrap(src, dst, TCP, body, 16)
}

/// Ends a TCP connection on both sides: for the device, and for the far side if it may know of the connection.
fn resets(packet: &[u8], info: &Packet, ports: (u16, u16)) -> Option<(Vec<u8>, Option<Vec<u8>>)> {
    let segment = &packet[info.transport?..info.end];
    let number = |at: usize| Some(u32::from_be_bytes(segment.get(at..at + 4)?.try_into().ok()?));
    let flags = *segment.get(13)?;
    if flags & 0x04 != 0 {
        return None;
    }
    let length = segment.len().saturating_sub(usize::from(segment[12] >> 4) * 4);
    let (sequence, acknowledged) = (number(4)?, number(8)?);
    let next = sequence.wrapping_add(length as u32 + u32::from(flags & 0x02 != 0) + u32::from(flags & 0x01));
    let device = reset(info.dst, info.src, (ports.1, ports.0), if flags & 0x10 != 0 { acknowledged } else { 0 }, next);
    let far = (flags & 0x10 != 0).then(|| reset(info.src, info.dst, ports, sequence, acknowledged));
    Some((device, far))
}

/// What to answer to a refused packet: for the device, and for the far side.
pub fn refuse(packet: &[u8], info: &Packet, ports: Option<(u16, u16)>) -> (Option<Vec<u8>>, Option<Vec<u8>>) {
    if info.protocol == TCP {
        return ports.and_then(|ports| resets(packet, info, ports)).map_or((None, None), |(device, far)| (Some(device), far));
    }
    if info.protocol != UDP || info.transport.is_none() {
        return (None, None);
    }
    // "Administratively prohibited", with the start of the packet.
    let (protocol, kind, code) = if info.src.is_ipv4() { (ICMP, 3, 13) } else { (ICMP6, 1, 1) };
    let body = [&[kind, code, 0, 0, 0, 0, 0, 0][..], &packet[..info.end.min(520)]].concat();
    (Some(wrap(info.dst, info.src, protocol, body, 2)), None)
}

/// The answer without records to a DNS question over UDP.
pub fn dns(packet: &[u8], info: &Packet, ports: (u16, u16), rcode: u8) -> Option<Vec<u8>> {
    let message = packet.get(info.transport? + 8..info.end)?;
    let (_, end) = read_name(message, 12)?;
    let question = message.get(12..end + 4)?;
    let flags = [0x80 | message[2] & 0x79, 0x80 | rcode];
    let answer = [&message[..2], &flags, &[0, 1, 0, 0, 0, 0, 0, 0], question].concat();
    let body = [&ports.1.to_be_bytes()[..], &ports.0.to_be_bytes(), &(8 + answer.len() as u16).to_be_bytes(), &[0, 0], &answer].concat();
    Some(wrap(info.dst, info.src, UDP, body, 6))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::packet::{self, tests::*};
    use crate::policy::names::question;

    /// The checksum of a correct message, with its own checksum in place, folds to zero.
    fn is_sound(raw: &[u8]) -> bool {
        let info = packet::parse(raw).unwrap();
        let body = &raw[info.transport.unwrap()..];
        let pseudo = if info.protocol == ICMP { 0 } else { sum(&octets(info.src)) + sum(&octets(info.dst)) + u32::from(info.protocol) + body.len() as u32 };
        fold(pseudo + sum(body)) == 0 && (info.src.is_ipv6() || fold(sum(&raw[..20])) == 0)
    }

    #[test]
    fn connections_end_on_both_sides() {
        let mut syn = build("10.77.0.2", "8.8.8.8", TCP, 40000, 443);
        (syn[27], syn[32], syn[33]) = (9, 0x50, 2);
        let info = packet::parse(&syn).unwrap();
        let (device, far) = refuse(&syn, &info, Some((40000, 443)));
        let device = device.unwrap();
        assert!(is_sound(&device) && far.is_none());
        let back = packet::parse(&device).unwrap();
        assert_eq!((back.src, back.dst, packet::ports(&device, &back), device[31], device[33]), (info.dst, info.src, Some((443, 40000)), 10, 0x14));
        let mut data = syn.clone();
        (data[33], data[31]) = (0x18, 77);
        let (device, far) = refuse(&data, &info, Some((40000, 443)));
        assert_eq!((device.unwrap()[27], is_sound(&far.unwrap())), (77, true));
        data[33] = 4;
        assert_eq!(refuse(&data, &info, Some((40000, 443))), (None, None), "a reset is never answered");
    }

    #[test]
    fn datagrams_and_questions_get_an_answer() {
        let query = [&b"\x12\x34\x01\0\0\x01\0\0\0\0\0\x01"[..], b"\x04host\x07example\0\0\x01\0\x01", b"\0\0\x29\x10\0\0\0\0\0\0\0"].concat();
        let raw = build_udp("10.77.0.2", "10.77.0.1", 5000, 53, &query);
        let info = packet::parse(&raw).unwrap();
        let answer = dns(&raw, &info, (5000, 53), 3).unwrap();
        assert!(is_sound(&answer));
        assert_eq!((&answer[28..32], answer.len()), (&b"\x12\x34\x81\x83"[..], 28 + 12 + 18));
        assert_eq!(question(&query), Some(("host.example".into(), 1)));
        assert!(is_sound(&refuse(&raw, &info, Some((5000, 53))).0.unwrap()));
        let udp = [&[0x13, 0x88, 1, 187, 0, 12, 0, 0][..], b"data"].concat();
        let six = build6("fd00::2", "2606:4700::1111", UDP, &udp);
        let info = packet::parse(&six).unwrap();
        assert!(is_sound(&refuse(&six, &info, Some((5000, 443))).0.unwrap()));
    }
}

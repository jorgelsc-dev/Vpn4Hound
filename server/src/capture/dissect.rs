//! What each packet says about itself: protocol, host names and a one-line summary.

use std::borrow::Cow;
use std::fmt::Write;
use std::net::IpAddr;

use crate::bounded::Bounded;
use crate::packet::{self, u16_at, ICMP, ICMP6, TCP, UDP};
use crate::tls_hello::{self, Hello, Peek};
use crate::tunnel::dns::{read_answer, read_name};

const MAX_FLOWS: usize = 8192;
/// Longest start of a connection kept to find its host name.
const MAX_START: usize = 16 * 1024;

pub struct Record<'a> {
    pub time: f64,
    pub src: IpAddr,
    pub dst: IpAddr,
    pub ports: Option<(u16, u16)>,
    pub protocol: Cow<'static, str>,
    pub length: usize,
    pub ttl: u8,
    pub tcp_flags: String,
    pub icmp_type: Option<u8>,
    pub domain: String,
    pub domain_source: &'static str,
    pub http_method: String,
    pub http_host: String,
    pub tls_version: &'static str,
    pub tls_alpn: String,
    pub tls_ja4: String,
    pub dns_answer: String,
    pub summary: String,
    pub payload: &'a [u8],
}

/// One direction of a connection.
type Way = (u8, (IpAddr, u16), (IpAddr, u16));

/// The start of a connection that did not fit in one packet.
#[derive(Default)]
struct Start {
    next: u32,
    data: Vec<u8>,
}

/// Remembers the names of recent connections and addresses, so later packets carry them too.
pub struct Dissector {
    flows: Bounded<Way, (String, &'static str)>,
    starts: Bounded<Way, Start>,
    addresses: Bounded<IpAddr, String>,
}

impl Default for Dissector {
    fn default() -> Dissector {
        Dissector { flows: Bounded::new(MAX_FLOWS), starts: Bounded::new(256), addresses: Bounded::new(MAX_FLOWS) }
    }
}

fn flags_name(flags: u8) -> String {
    let names = ["FIN", "SYN", "RST", "PSH", "ACK", "URG"];
    names.iter().enumerate().filter(|(bit, _)| flags >> bit & 1 == 1).map(|(_, name)| *name).collect::<Vec<_>>().join(",")
}

/// First line and `Host` of an HTTP/1 message.
fn http(data: &[u8]) -> Option<(&str, &str)> {
    const STARTS: [&[u8]; 10] =
        [b"GET ", b"POST ", b"PUT ", b"HEAD ", b"DELETE ", b"PATCH ", b"OPTIONS ", b"CONNECT ", b"TRACE ", b"HTTP/1."];
    STARTS.iter().find(|start| data.starts_with(start))?;
    let end = data.iter().position(|byte| !matches!(byte, b'\t' | b'\r' | b'\n' | 32..=126)).unwrap_or(data.len());
    let text = std::str::from_utf8(&data[..end]).ok()?;
    let mut lines = text.split("\r\n");
    let first = lines.next()?;
    let host = lines.take_while(|line| !line.is_empty()).find_map(|line| {
        let (name, value) = line.split_once(':')?;
        name.eq_ignore_ascii_case("host").then(|| value.trim())
    });
    Some((first, host.unwrap_or("")))
}

fn record_type(kind: u8) -> &'static str {
    match kind {
        1 => "A",
        2 => "NS",
        5 => "CNAME",
        6 => "SOA",
        12 => "PTR",
        15 => "MX",
        16 => "TXT",
        28 => "AAAA",
        33 => "SRV",
        65 => "HTTPS",
        _ => "other",
    }
}

fn is_quic(data: &[u8]) -> bool {
    // Long header, fixed bit, and version 1 or 2.
    data.first().is_some_and(|byte| byte & 0xc0 == 0xc0) && matches!(data.get(1..5), Some([0, 0, 0, 1] | [0x6b, 0x33, 0x43, 0xcf]))
}

impl Dissector {
    pub fn read<'a>(&mut self, time: f64, data: &'a [u8]) -> Option<Record<'a>> {
        let info = packet::parse(data)?;
        let data = &data[..info.end];
        let (src, dst) = (info.src, info.dst);
        let ports = packet::ports(data, &info);
        let protocol: Cow<str> = match info.protocol {
            TCP => "tcp".into(),
            UDP => "udp".into(),
            ICMP => "icmp".into(),
            ICMP6 => "icmp6".into(),
            other => format!("ip-{other}").into(),
        };
        let mut record = Record {
            time, src, dst, ports, protocol, length: data.len(), ttl: data[if src.is_ipv4() { 8 } else { 7 }], tcp_flags: String::new(),
            icmp_type: None, domain: String::new(), domain_source: "", http_method: String::new(), http_host: String::new(),
            tls_version: "", tls_alpn: String::new(), tls_ja4: String::new(), dns_answer: String::new(), summary: String::new(), payload: &[],
        };
        let Some(at) = info.transport else {
            record.payload = data.get(if src.is_ipv4() { usize::from(data[0] & 15) * 4 } else { 40 }..).unwrap_or(&[]);
            record.summary = format!("{} fragment {src} → {dst}", record.protocol.to_uppercase());
            return Some(record);
        };
        match (info.protocol, ports) {
            (TCP, Some(ports)) => self.tcp(&mut record, data, at, ports),
            (UDP, Some(ports)) => self.udp(&mut record, data.get(at + 8..).unwrap_or(&[]), ports),
            (ICMP | ICMP6, _) => {
                record.icmp_type = data.get(at).copied();
                record.payload = data.get(at + 8..).unwrap_or(&[]);
                let (kind, code) = (record.icmp_type.unwrap_or(0), data.get(at + 1).unwrap_or(&0));
                record.summary = match (info.protocol, kind) {
                    (ICMP, 8) | (ICMP6, 128) => "Echo request".into(),
                    (ICMP, 0) | (ICMP6, 129) => "Echo reply".into(),
                    (ICMP, 3) | (ICMP6, 1) => format!("Destination unreachable (code {code})"),
                    (ICMP, 11) | (ICMP6, 3) => "Time exceeded".into(),
                    (ICMP6, 2) => "Packet too big".into(),
                    _ => format!("Type {kind} code {code}"),
                };
            }
            _ => record.payload = data.get(at..).unwrap_or(&[]),
        }
        if record.domain.is_empty() {
            self.name_from_history(&mut record, info.protocol);
        }
        if record.summary.is_empty() {
            let side = |ip: IpAddr, port: Option<u16>| port.map_or(ip.to_string(), |port| std::net::SocketAddr::new(ip, port).to_string());
            let (from, to) = (side(src, ports.map(|p| p.0)), side(dst, ports.map(|p| p.1)));
            record.summary = format!("{} {from} → {to}", record.protocol.to_uppercase());
            if !record.tcp_flags.is_empty() {
                let _ = write!(record.summary, " [{}]", record.tcp_flags);
            }
        }
        Some(record)
    }

    fn name_from_history(&self, record: &mut Record, protocol: u8) {
        let ways = record.ports.map(|(from, to)| {
            let (src, dst) = ((record.src, from), (record.dst, to));
            [(protocol, src, dst), (protocol, dst, src)]
        });
        if let Some((name, _)) = ways.iter().flatten().find_map(|way| self.flows.get(way)) {
            (record.domain, record.domain_source) = (name.clone(), "flow");
        } else if let Some(name) = [record.dst, record.src].iter().find_map(|ip| self.addresses.get(ip)) {
            (record.domain, record.domain_source) = (name.clone(), "dns_answer");
        }
    }

    fn tcp<'a>(&mut self, record: &mut Record<'a>, data: &'a [u8], at: usize, ports: (u16, u16)) {
        let flags = data.get(at + 13).copied().unwrap_or(0);
        record.tcp_flags = flags_name(flags);
        let header = usize::from(data.get(at + 12).copied().unwrap_or(0) >> 4) * 4;
        record.payload = data.get(at + header.max(20)..).unwrap_or(&[]);
        let payload = record.payload;
        let way = (TCP, (record.src, ports.0), (record.dst, ports.1));
        let sequence = data.get(at + 4..at + 8).map_or(0, |raw| u32::from_be_bytes(raw.try_into().unwrap_or_default()));
        if payload.is_empty() {
            return;
        }
        if let Some((first, host)) = http(payload) {
            record.protocol = "http".into();
            record.summary = format!("HTTP {}", first.chars().take(300).collect::<String>());
            if !first.starts_with("HTTP/") {
                record.http_method = first.split(' ').next().unwrap_or("").into();
            }
            if !host.is_empty() && host.len() <= 255 {
                record.http_host = host.into();
                let name = host.rsplit_once(':').filter(|(_, port)| port.bytes().all(|b| b.is_ascii_digit())).map_or(host, |(name, _)| name);
                self.name_flow(record, way, name.to_ascii_lowercase(), "http_host");
            }
            return;
        }
        if payload.starts_with(b"SSH-") {
            record.protocol = "ssh".into();
            let banner = payload.split(|byte| matches!(byte, b'\r' | b'\n')).next().unwrap_or(&[]);
            record.summary = String::from_utf8_lossy(&banner[..banner.len().min(120)]).into_owned();
            return;
        }
        match self.hello(way, sequence, payload) {
            Peek::Complete(hello) => {
                record.protocol = "tls".into();
                self.describe_hello(record, way, *hello);
            }
            Peek::Partial if payload.len() >= 3 => {
                record.protocol = "tls".into();
                record.summary = "TLS ClientHello (part)".into();
            }
            _ if matches!(payload, [20..=23, 3, 0..=4, ..]) => {
                record.protocol = "tls".into();
                record.summary = match (payload[0], payload.get(5)) {
                    (22, Some(2)) => "TLS ServerHello",
                    (22, _) => "TLS handshake",
                    (21, _) => "TLS alert",
                    (20, _) => "TLS change cipher spec",
                    _ => "TLS encrypted data",
                }
                .into();
            }
            // Middle of a record of a connection already known to be TLS.
            _ if ports.0 == 443 || ports.1 == 443 => record.protocol = "tls".into(),
            _ => {}
        }
    }

    /// A ClientHello with post-quantum keys takes two packets: joins them if they arrive in order.
    fn hello(&mut self, way: Way, sequence: u32, payload: &[u8]) -> Peek {
        let start = self.starts.entry(way);
        if start.data.is_empty() || sequence != start.next || start.data.len() > MAX_START {
            let peek = tls_hello::read(payload);
            let keep = peek == Peek::Partial;
            *start = Start { next: sequence.wrapping_add(payload.len() as u32), data: if keep { payload.to_vec() } else { Vec::new() } };
            return peek;
        }
        start.data.extend_from_slice(payload);
        start.next = sequence.wrapping_add(payload.len() as u32);
        let peek = tls_hello::read(&start.data);
        if peek != Peek::Partial {
            start.data = Vec::new();
        }
        peek
    }

    fn describe_hello(&mut self, record: &mut Record, way: Way, hello: Hello) {
        record.summary = format!("TLS ClientHello {}", hello.server_name).trim_end().into();
        (record.tls_version, record.tls_ja4, record.tls_alpn) = (hello.version_name(), hello.ja4(), hello.alpn.join(","));
        if !hello.server_name.is_empty() {
            self.name_flow(record, way, hello.server_name, "tls_sni");
        }
    }

    fn name_flow(&mut self, record: &mut Record, way: Way, name: String, source: &'static str) {
        self.flows.insert(way, (name.clone(), source));
        (record.domain, record.domain_source) = (name, source);
    }

    fn udp<'a>(&mut self, record: &mut Record<'a>, payload: &'a [u8], (from, to): (u16, u16)) {
        record.payload = payload;
        let uses = |port| from == port || to == port;
        let name = match () {
            () if uses(53) => "dns",
            () if uses(5353) => "mdns",
            () if uses(5355) => "llmnr",
            () if uses(123) && payload.len() >= 48 => "ntp",
            () if is_quic(payload) || uses(443) => "quic",
            () if payload.get(4..8) == Some(&[0x21, 0x12, 0xa4, 0x42]) => "stun",
            () => return,
        };
        record.protocol = name.into();
        match name {
            "dns" | "mdns" | "llmnr" => {
                if self.dns(record, payload).is_none() {
                    record.summary = format!("{} (malformed)", name.to_uppercase());
                }
            }
            "quic" if is_quic(payload) => record.summary = "QUIC handshake".into(),
            _ => {}
        }
    }

    fn dns(&mut self, record: &mut Record, payload: &[u8]) -> Option<()> {
        let flags = u16_at(payload, 2)?;
        if u16_at(payload, 4)? == 0 {
            record.summary = "DNS answer".into();
            return Some(());
        }
        let (name, end) = read_name(payload, 12)?;
        let kind = u8::try_from(u16_at(payload, end)?).unwrap_or(0);
        record.summary = format!("DNS {} {name}", record_type(kind));
        record.domain_source = "dns";
        if flags & 0x8000 != 0 {
            let answer = read_answer(payload)?;
            for ip in &answer.addresses {
                self.addresses.insert(*ip, name.clone());
            }
            record.dns_answer = answer.addresses.iter().take(16).map(IpAddr::to_string).collect::<Vec<_>>().join(", ");
            let result = match answer.rcode {
                0 if record.dns_answer.is_empty() => "no addresses",
                0 => &record.dns_answer,
                2 => "SERVFAIL",
                3 => "NXDOMAIN",
                5 => "REFUSED",
                _ => "error",
            };
            let _ = write!(record.summary, " → {result}");
        }
        record.domain = name;
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capture::tests::with_payload;
    use crate::packet::tests::build;
    use crate::tls_hello::tests::hello;

    fn dns_reply() -> Vec<u8> {
        let mut out = vec![0, 1, 0x81, 0x80, 0, 1, 0, 1, 0, 0, 0, 0];
        out.extend(b"\x03api\x07example\0\0\x01\0\x01\xc0\x0c\0\x01\0\x01\0\0\0\x3c\0\x04\x05\x06\x07\x08");
        out
    }

    fn udp(src: &str, dst: &str, ports: (u16, u16), payload: &[u8]) -> Vec<u8> {
        let mut packet = build(src, dst, UDP, ports.0, ports.1);
        packet.truncate(28);
        packet.extend(payload);
        let size = (packet.len() as u16).to_be_bytes();
        packet[2..4].copy_from_slice(&size);
        packet
    }

    #[test]
    fn names_reach_the_packets_that_do_not_carry_them() {
        let mut dissector = Dissector::default();
        let reply = udp("1.1.1.1", "10.77.0.2", (53, 5000), &dns_reply());
        let record = dissector.read(1.0, &reply).unwrap();
        assert_eq!((record.protocol.as_ref(), record.summary.as_str()), ("dns", "DNS A api.example → 5.6.7.8"));
        let quic = udp("10.77.0.2", "5.6.7.8", (5000, 443), &[0xc3, 0, 0, 0, 1, 8]);
        let record = dissector.read(1.0, &quic).unwrap();
        assert_eq!((record.protocol.as_ref(), record.domain.as_str(), record.domain_source), ("quic", "api.example", "dns_answer"));
        let request = with_payload(build("10.77.0.2", "9.9.9.9", TCP, 4000, 8080), b"GET /a HTTP/1.1\r\nHost: Shop.example:8080\r\n\r\n");
        let record = dissector.read(1.0, &request).unwrap();
        assert_eq!((record.http_method.as_str(), record.http_host.as_str(), record.domain.as_str()), ("GET", "Shop.example:8080", "shop.example"));
        let ack = build("9.9.9.9", "10.77.0.2", TCP, 8080, 4000);
        let record = dissector.read(1.0, &ack).unwrap();
        assert_eq!((record.domain.as_str(), record.domain_source), ("shop.example", "flow"));
    }

    #[test]
    fn a_client_hello_in_two_packets_is_joined() {
        let mut dissector = Dissector::default();
        let raw = hello("split.example", &["h2"], &[0x0304]);
        let (a, b) = raw.split_at(60);
        let part = |sequence: u32, data: &[u8]| {
            let mut packet = with_payload(build("10.77.0.2", "9.9.9.9", TCP, 4000, 8443), data);
            packet[24..28].copy_from_slice(&sequence.to_be_bytes());
            packet
        };
        assert_eq!(dissector.read(1.0, &part(u32::MAX - 10, a)).unwrap().summary, "TLS ClientHello (part)");
        let second = part((u32::MAX - 10).wrapping_add(60), b);
        let record = dissector.read(1.0, &second).unwrap();
        assert_eq!((record.domain.as_str(), record.tls_version, record.tls_alpn.as_str()), ("split.example", "TLS 1.3", "h2"));
        // Out of order: nothing is joined.
        let mut dissector = Dissector::default();
        dissector.read(1.0, &part(100, a)).unwrap();
        assert_eq!(dissector.read(1.0, &part(500, b)).unwrap().domain, "");
    }

    #[test]
    fn hostile_packets_only_lose_detail() {
        let mut dissector = Dissector::default();
        let base = udp("1.1.1.1", "10.77.0.2", (53, 5000), &dns_reply());
        let tcp = with_payload(build("10.77.0.2", "9.9.9.9", TCP, 4000, 443), &hello("a.example", &["h2"], &[0x0304]));
        for packet in [base, tcp] {
            for at in 0..packet.len() {
                for value in [0, 0x0f, 0xc0, 0xff] {
                    let mut bad = packet.clone();
                    bad[at] = value;
                    let _ = dissector.read(1.0, &bad);
                    let size = (at as u16).to_be_bytes();
                    let mut short = packet[..at.max(1)].to_vec();
                    if short.len() > 4 {
                        short[2..4].copy_from_slice(&size);
                    }
                    let _ = dissector.read(1.0, &short);
                }
            }
        }
        assert!(http(b"GET /\xff\xfe").is_some());
    }
}

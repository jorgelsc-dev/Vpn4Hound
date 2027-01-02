//! Reads the unencrypted start of a TLS connection: who it is for, what it offers, and its JA4 fingerprint.

use wsbuilder::crypto::{hex, sha256};

use crate::packet::u16_at;

/// Records that hold the first message are at most this long.
const MAX_HELLO: usize = 64 * 1024;

#[derive(Debug, Default, PartialEq)]
pub struct Hello {
    pub server_name: String,
    pub alpn: Vec<String>,
    pub versions: Vec<u16>,
    ciphers: Vec<u16>,
    extensions: Vec<u16>,
    signatures: Vec<u16>,
}

#[derive(Debug, PartialEq)]
pub enum Peek {
    Complete(Box<Hello>),
    /// So far it looks like one.
    Partial,
    Other,
}

/// Placeholder values that browsers send to keep servers tolerant (RFC 8701).
fn is_grease(value: u16) -> bool {
    value & 0x0f0f == 0x0a0a && value >> 8 == value & 0xff
}

/// Splits a field with a length of `width` bytes from the front of `data`.
fn field<'a>(data: &mut &'a [u8], width: usize) -> Option<&'a [u8]> {
    let length = data.get(..width)?.iter().fold(0, |sum, byte| sum << 8 | usize::from(*byte));
    let value = data.get(width..width + length)?;
    *data = &data[width + length..];
    Some(value)
}

fn numbers(data: &[u8]) -> Vec<u16> {
    data.as_chunks().0.iter().map(|pair| u16::from_be_bytes(*pair)).filter(|value| !is_grease(*value)).collect()
}

/// Looks for a ClientHello at the start of a stream, also when it is split in several records.
pub fn read(data: &[u8]) -> Peek {
    let mut message = Vec::new();
    let mut rest = data;
    loop {
        // Handshake record, version 3.x, and a ClientHello inside.
        let looks_right = [(0, 22), (1, 3)].iter().all(|(at, byte)| rest.get(*at).is_none_or(|found| found == byte));
        if !looks_right || message.first().is_some_and(|kind| *kind != 1) {
            return Peek::Other;
        }
        match read_message(&message) {
            Peek::Partial => {}
            found => return found,
        }
        let Some(length) = u16_at(rest, 3).map(usize::from) else { return Peek::Partial };
        let end = rest.len().min(5 + length);
        message.extend_from_slice(&rest[5..end]);
        if end < 5 + length {
            return if message.first().is_some_and(|kind| *kind != 1) { Peek::Other } else { Peek::Partial };
        }
        rest = &rest[end..];
    }
}

/// Reads a ClientHello without its records, as QUIC carries it.
pub fn read_message(message: &[u8]) -> Peek {
    if message.first().is_some_and(|kind| *kind != 1) {
        return Peek::Other;
    }
    let Some(size) = message.get(1..4).map(|size| 4 + size.iter().fold(0, |sum, byte| sum << 8 | usize::from(*byte))) else { return Peek::Partial };
    match message.get(4..size) {
        _ if size > MAX_HELLO => Peek::Other,
        Some(body) => parse(body).map_or(Peek::Other, |hello| Peek::Complete(Box::new(hello))),
        None => Peek::Partial,
    }
}

fn parse(body: &[u8]) -> Option<Hello> {
    let mut hello = Hello { versions: vec![u16_at(body, 0)?], ..Hello::default() };
    let mut data = body.get(34..)?;
    field(&mut data, 1)?;
    hello.ciphers = numbers(field(&mut data, 2)?);
    field(&mut data, 1)?;
    let mut extensions = if data.is_empty() { data } else { field(&mut data, 2)? };
    while let Some(kind) = u16_at(extensions, 0) {
        extensions = &extensions[2..];
        let mut value = field(&mut extensions, 2)?;
        if !is_grease(kind) {
            hello.extensions.push(kind);
        }
        match kind {
            0 => {
                let mut names = field(&mut value, 2)?;
                while names.len() > 1 && names[0] != 0 {
                    names = &names[1..];
                    field(&mut names, 2)?;
                }
                names = names.get(1..)?;
                hello.server_name = host_name(field(&mut names, 2)?)?;
            }
            13 => hello.signatures = numbers(field(&mut value, 2)?),
            16 => {
                let mut names = field(&mut value, 2)?;
                while !names.is_empty() {
                    hello.alpn.push(String::from_utf8_lossy(field(&mut names, 1)?).into_owned());
                }
            }
            43 => hello.versions = numbers(field(&mut value, 1)?),
            _ => {}
        }
    }
    Some(hello)
}

/// Lowercase host name, or `None` if it holds anything a host name cannot.
fn host_name(raw: &[u8]) -> Option<String> {
    let name = std::str::from_utf8(raw).ok()?.trim_end_matches('.').to_ascii_lowercase();
    let valid = (1..=253).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_'));
    valid.then_some(name)
}

fn digest(values: Vec<String>, suffix: &str) -> String {
    if values.is_empty() {
        return "0".repeat(12);
    }
    hex(&sha256((values.join(",") + suffix).as_bytes()))[..12].to_string()
}

impl Hello {
    pub fn version(&self) -> u16 {
        self.versions.iter().copied().max().unwrap_or(0)
    }

    pub fn version_name(&self) -> &'static str {
        match self.version() {
            0x0304 => "TLS 1.3",
            0x0303 => "TLS 1.2",
            0x0302 => "TLS 1.1",
            0x0301 => "TLS 1.0",
            _ => "TLS",
        }
    }

    /// JA4 of the client software. Unlike JA3 it does not change when a browser shuffles its extensions.
    pub fn ja4(&self) -> String {
        let version = match self.version() {
            0x0304 => "13",
            0x0303 => "12",
            0x0302 => "11",
            0x0301 => "10",
            0x0300 => "s3",
            _ => "00",
        };
        let sni = if self.extensions.contains(&0) { 'd' } else { 'i' };
        let edge = |alpn: &String| Some((alpn.chars().next()?, alpn.chars().last()?)).filter(|(a, b)| a.is_ascii_alphanumeric() && b.is_ascii_alphanumeric());
        let (first, last) = self.alpn.first().and_then(edge).unwrap_or(('0', '0'));
        let sorted = |values: &[u16], skip: &[u16]| {
            let mut values: Vec<u16> = values.iter().copied().filter(|value| !skip.contains(value)).collect();
            values.sort_unstable();
            values.iter().map(|value| format!("{value:04x}")).collect::<Vec<_>>()
        };
        let signatures: Vec<String> = self.signatures.iter().map(|value| format!("{value:04x}")).collect();
        let suffix = if signatures.is_empty() { String::new() } else { format!("_{}", signatures.join(",")) };
        format!(
            "t{version}{sni}{:02}{:02}{first}{last}_{}_{}",
            self.ciphers.len().min(99),
            self.extensions.len().min(99),
            digest(sorted(&self.ciphers, &[]), ""),
            digest(sorted(&self.extensions, &[0, 16]), &suffix),
        )
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    fn sized(width: usize, data: &[u8]) -> Vec<u8> {
        [&(data.len() as u32).to_be_bytes()[4 - width..], data].concat()
    }

    /// The first record of a connection to `host`.
    pub fn hello(host: &str, alpn: &[&str], versions: &[u16]) -> Vec<u8> {
        let words = |values: &[u16]| values.iter().flat_map(|value| value.to_be_bytes()).collect::<Vec<u8>>();
        let mut extensions = Vec::new();
        let mut add = |kind: u16, value: Vec<u8>| extensions.extend([kind.to_be_bytes().to_vec(), sized(2, &value)].concat());
        add(0x0a0a, vec![]);
        add(0, sized(2, &[&[0], &sized(2, host.as_bytes())[..]].concat()));
        add(16, sized(2, &alpn.iter().flat_map(|name| sized(1, name.as_bytes())).collect::<Vec<u8>>()));
        add(13, sized(2, &words(&[0x0403, 0x0804])));
        if !versions.is_empty() {
            add(43, sized(1, &words(versions)));
        }
        let body = [&[3, 3][..], &[9; 32], &sized(1, &[]), &sized(2, &words(&[0x1a1a, 0x1302, 0x1301])), &sized(1, &[0]), &sized(2, &extensions)].concat();
        let message = [&[1][..], &sized(3, &body)].concat();
        [&[22, 3, 1][..], &sized(2, &message)].concat()
    }

    #[test]
    fn complete_partial_and_foreign_streams() {
        let raw = hello("Example.COM.", &["h2", "http/1.1"], &[0x0304, 0x0303]);
        let Peek::Complete(found) = read(&raw) else { panic!() };
        assert_eq!((found.server_name.as_str(), found.alpn.len(), found.version_name()), ("example.com", 2, "TLS 1.3"));
        for cut in 0..raw.len() {
            assert_eq!(read(&raw[..cut]), Peek::Partial, "{cut}");
        }
        // The same message split in two records.
        let (a, b) = raw[5..].split_at(30);
        let split = [&[22, 3, 1, 0, 30][..], a, &[22, 3, 1], &sized(2, b)].concat();
        assert_eq!(read(&split), Peek::Complete(found));
        for other in [&b"GET / HTTP/1.1\r\n"[..], b"\x17\x03\x03\0\x05hello", b"\x16\x03\x01\0\x05\x02\0\0\0\0", b"\x16\x03\x01\0\x04\x01\xff\xff\xff"] {
            assert_eq!(read(other), Peek::Other);
        }
        for host in ["", "a b", "x\0y"] {
            assert_eq!(read(&hello(host, &[], &[])), Peek::Other, "{host:?}");
        }
        assert!(matches!(read(&hello("old.example", &[], &[])), Peek::Complete(found) if found.version_name() == "TLS 1.2"));
    }

    #[test]
    fn ja4_ignores_the_order_of_ciphers_and_extensions() {
        let Peek::Complete(mut found) = read(&hello("example.com", &["h2"], &[0x0304])) else { panic!() };
        let print = found.ja4();
        assert!(print.starts_with("t13d0204h2_") && print.len() == 36, "{print}");
        assert_eq!(&print[11..23], &hex(&sha256(b"1301,1302"))[..12]);
        assert_eq!(&print[24..], &hex(&sha256(b"000d,002b_0403,0804"))[..12]);
        found.extensions.reverse();
        found.ciphers.reverse();
        assert_eq!(found.ja4(), print);
    }
}

//! Reads where a connection goes from its first bytes: the host of a TLS or QUIC ClientHello, the host and address of
//! an HTTP request, or the name in a DNS question. Pieces are put in order first, so splitting a message hides nothing.

use wsbuilder::quic::crypto::{initial_secrets, remove_header_protection, PacketKeys};
use wsbuilder::quic::frames::{parse_frames, Frame};
use wsbuilder::quic::packet::{is_long_header, parse_long_header, PACKET_INITIAL};

use crate::packet::u16_at;
use crate::tls_hello::{self, Peek};
use crate::tunnel::dns::read_name;

/// Bytes of a connection read at most to find its name.
const MAX_START: usize = 16 * 1024;
/// Datagrams of a QUIC connection read at most.
const MAX_DATAGRAMS: u8 = 12;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    Other,
    Dns,
    Http,
    Tls,
    Quic,
}

/// What the start of a connection says.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seen {
    pub kind: Kind,
    pub name: Option<String>,
    pub method: String,
    /// Host and path of an HTTP request, without the scheme.
    pub url: String,
    /// It should have a name, but it could not be read.
    pub unreadable: bool,
}

/// Bytes that arrive in any order, up to `most`. The first copy of a byte wins.
pub struct Pieces {
    most: usize,
    data: Vec<u8>,
    filled: Vec<bool>,
    ready: usize,
}

impl Default for Pieces {
    fn default() -> Pieces {
        Pieces::new(MAX_START)
    }
}

impl Pieces {
    pub fn new(most: usize) -> Pieces {
        Pieces { most, data: vec![], filled: vec![], ready: 0 }
    }

    pub fn add(&mut self, at: usize, bytes: &[u8]) {
        let end = at.saturating_add(bytes.len()).min(self.most);
        if at >= end {
            return;
        }
        if self.data.len() < end {
            self.data.resize(end, 0);
            self.filled.resize(end, false);
        }
        for (index, byte) in (at..end).zip(bytes) {
            if !self.filled[index] {
                (self.data[index], self.filled[index]) = (*byte, true);
            }
        }
        while self.filled.get(self.ready) == Some(&true) {
            self.ready += 1;
        }
    }

    /// The bytes from the start without holes.
    pub fn start(&self) -> &[u8] {
        &self.data[..self.ready]
    }

    pub fn is_full(&self) -> bool {
        self.ready >= self.most
    }

    /// Forgets the first `count` bytes, which are ready.
    fn skip(&mut self, count: usize) {
        self.data.drain(..count);
        self.filled.drain(..count);
        self.ready -= count;
    }

    pub fn held(&self) -> usize {
        2 * self.data.len()
    }
}

/// A host without its port, in lowercase.
pub fn host(text: &str) -> Option<String> {
    let text = text.trim();
    let bare = match text.strip_prefix('[') {
        Some(rest) => rest.split(']').next()?,
        None => text.split(':').next()?,
    };
    let bare = bare.trim_end_matches('.').to_ascii_lowercase();
    (!bare.is_empty() && bare.len() <= 253).then_some(bare)
}

/// A request that another decoder read.
pub fn request(method: &str, url: &str) -> Seen {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    let at = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let name = host(rest[..at].rsplit('@').next().unwrap_or(""));
    Seen { kind: Kind::Http, method: method.to_ascii_uppercase(), url: format!("{}{}", name.as_deref().unwrap_or(""), &rest[at..]), name, unreadable: false }
}

/// Whether the start of a connection is, or could still be, a request.
pub fn could_be_request(data: &[u8]) -> (bool, bool) {
    let start = request_line(&data[blank(data)..]);
    (start == Start::Request, start == Start::Maybe)
}

/// Whether text is the start of an HTTP request. Servers also take methods of their own, lines that end in LF alone
/// and blank lines before the request, so those count too.
#[derive(Debug, PartialEq)]
enum Start {
    Request,
    /// It could still become one.
    Maybe,
    No,
}

fn request_line(data: &[u8]) -> Start {
    let line = data.split(|byte| *byte == b'\n').next().unwrap_or(data);
    let method = line.iter().take_while(|byte| byte.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(byte)).count();
    let ends = line.len() < data.len();
    match line.get(method) {
        _ if method > 32 => Start::No,
        None if ends => Start::No,
        None => Start::Maybe,
        Some(b' ' | b'\t') if method > 0 => {
            let version = line.trim_ascii_end().rsplit(|byte| matches!(byte, b' ' | b'\t')).next().unwrap_or(b"");
            if ends && version.get(..5).is_some_and(|word| word.eq_ignore_ascii_case(b"HTTP/")) {
                Start::Request
            } else if ends {
                Start::No
            } else {
                Start::Maybe
            }
        }
        _ => Start::No,
    }
}

fn blank(data: &[u8]) -> usize {
    data.iter().take_while(|byte| matches!(byte, b'\r' | b'\n')).count()
}

/// Where the head of a request ends, with its blank line.
fn head_end(data: &[u8]) -> Option<usize> {
    (0..data.len()).find_map(|at| match &data[at..] {
        [b'\n', b'\n', ..] => Some(at + 2),
        [b'\n', b'\r', b'\n', ..] => Some(at + 3),
        _ => None,
    })
}

/// What the head of a request says.
fn http(head: &[u8]) -> Seen {
    let head = String::from_utf8_lossy(head);
    let mut lines = head.split('\n').map(str::trim_end);
    let mut first = lines.next().unwrap_or("").split_ascii_whitespace();
    let (method, target, version) = (first.next().unwrap_or(""), first.next().unwrap_or(""), first.next().unwrap_or(""));
    let hosts: Vec<Option<String>> = lines.filter_map(|line| line.split_once(':')).filter(|(name, _)| name.trim().eq_ignore_ascii_case("host")).map(|(_, value)| host(value)).collect();
    // A request to a proxy carries the whole address, or the host alone to open a tunnel.
    let (authority, path) = if method.eq_ignore_ascii_case("CONNECT") {
        (host(target), "")
    } else if let Some((_, rest)) = target.split_once("://") {
        let at = rest.find(['/', '?', '#']).unwrap_or(rest.len());
        (host(rest[..at].rsplit('@').next().unwrap_or("")), &rest[at..])
    } else {
        (None, target)
    };
    let name = authority.or_else(|| hosts.first().cloned().flatten());
    // Servers do not agree on which one wins, so there is no telling where it goes.
    let is_ambiguous = !method.eq_ignore_ascii_case("CONNECT") && hosts.iter().any(|host| *host != name);
    let is_old = version.get(5..6) != Some("1"); // HTTP/2 without TLS keeps its names in binary frames
    Seen { kind: Kind::Http, unreadable: is_ambiguous || is_old, method: method.to_ascii_uppercase(), url: format!("{}{path}", name.as_deref().unwrap_or("")), name }
}

/// How long the body after a head is; 0 if it does not say, and for bodies in chunks, which end in a line.
fn body_length(head: &[u8]) -> usize {
    let head = String::from_utf8_lossy(head).to_ascii_lowercase();
    let value = |name: &str| head.lines().filter_map(|line| line.split_once(':')).find(|(field, _)| field.trim() == name).map(|(_, value)| value.trim());
    if value("transfer-encoding").is_some() { 0 } else { value("content-length").and_then(|length| length.parse().ok()).unwrap_or(0) }
}

/// The name and the kind of the record that a DNS message asks for.
pub fn question(message: &[u8]) -> Option<(String, u16)> {
    let is_question = message.get(2)? & 0x80 == 0 && u16_at(message, 4)? >= 1;
    let (name, end) = read_name(message, 12).filter(|_| is_question)?;
    Some((name, u16_at(message, end)?))
}

pub fn of_question(name: String) -> Seen {
    Seen { kind: Kind::Dns, url: name.clone(), name: Some(name), ..Seen::default() }
}

/// Reads one connection until it knows.
#[derive(Default)]
pub struct Reader {
    /// Sequence number of the first byte of the device.
    base: Option<u32>,
    stream: Pieces,
    /// Bytes left of the body of the last HTTP request, if it said how many.
    body: usize,
    hello: Pieces,
    keys: Option<Box<PacketKeys>>,
    datagrams: u8,
}

impl Reader {
    pub fn from_syn(sequence: u32) -> Reader {
        Reader { base: Some(sequence.wrapping_add(1)), ..Reader::default() }
    }

    /// Whether a QUIC connection started here.
    pub fn has_keys(&self) -> bool {
        self.keys.is_some()
    }

    /// Memory that it holds.
    pub fn held(&self) -> usize {
        self.stream.held() + self.hello.held()
    }

    /// Where a segment is in the stream: `None` if it is from before its start.
    fn place(&mut self, sequence: u32) -> Option<usize> {
        let at = sequence.wrapping_sub(*self.base.get_or_insert(sequence));
        (at < 1 << 31).then_some(at as usize)
    }

    /// Bytes of a TCP connection. `None` is not known yet.
    pub fn tcp(&mut self, sequence: u32, data: &[u8], port: u16) -> Option<Seen> {
        match self.place(sequence) {
            Some(at) => self.stream.add(at, data),
            // Repeats something from before; the part that goes on is new.
            None => {
                let before = self.base.unwrap_or(sequence).wrapping_sub(sequence) as usize;
                self.stream.add(0, data.get(before..).unwrap_or(&[]));
            }
        }
        let (start, is_last) = (self.stream.start(), self.stream.is_full());
        let unknown = || is_last.then(|| Seen { unreadable: true, ..Seen::default() });
        if start.is_empty() {
            return unknown();
        }
        if port == 53 {
            // Whole messages, so that the next one can be told apart.
            let Some(size) = u16_at(start, 0).map(|size| 2 + usize::from(size)).filter(|size| start.len() >= *size) else { return unknown() };
            let seen = question(&start[2..size]).map_or_else(|| Seen { kind: Kind::Dns, unreadable: true, ..Seen::default() }, |(name, _)| of_question(name));
            self.forget(size);
            return Some(seen);
        }
        match tls_hello::read(start) {
            Peek::Complete(hello) => return Some(Seen { kind: Kind::Tls, name: Some(hello.server_name).filter(|name| !name.is_empty()), ..Seen::default() }),
            Peek::Partial => return unknown(),
            Peek::Other => {}
        }
        let text = &start[blank(start)..];
        match request_line(text) {
            Start::No if !text.is_empty() => Some(Seen::default()),
            Start::Request => match head_end(text) {
                Some(end) => {
                    let (seen, body, used) = (http(&text[..end]), body_length(&text[..end]), start.len() - text.len() + end);
                    self.forget(used);
                    self.body = body;
                    Some(seen)
                }
                None => is_last.then(|| Seen { unreadable: true, ..http(text) }),
            },
            _ => unknown(),
        }
    }

    fn forget(&mut self, count: usize) {
        self.stream.skip(count);
        self.body = self.body.saturating_sub(count);
        self.base = self.base.map(|base| base.wrapping_add(count as u32));
    }

    /// Adds a segment after the start is known. `None` is one so far ahead of a lost one that it must be sent again:
    /// up to `ahead` bytes more than a start may have, or each loss would stop a long upload.
    fn follow(&mut self, sequence: u32, data: &[u8], ahead: usize) -> Option<()> {
        self.stream.most = MAX_START + self.stream.ready + ahead;
        match self.place(sequence) {
            Some(at) if at + data.len() > self.stream.most => return None,
            Some(at) => self.stream.add(at, data),
            None => {
                let before = self.base.unwrap_or(sequence).wrapping_sub(sequence) as usize;
                self.stream.add(0, data.get(before..).unwrap_or(&[]));
            }
        }
        Some(())
    }

    /// The questions that follow the first one in the same connection to a DNS server.
    pub fn next_questions(&mut self, sequence: u32, data: &[u8], ahead: usize) -> Option<Vec<Seen>> {
        self.follow(sequence, data, ahead)?;
        let (mut found, mut at) = (Vec::new(), 0);
        let start = self.stream.start();
        while let Some(size) = u16_at(start, at).map(|size| 2 + usize::from(size)) {
            let Some(message) = start.get(at + 2..at + size) else {
                if size > MAX_START && start.len() - at >= MAX_START {
                    found.push(Seen { unreadable: true, ..Seen::default() });
                    at = start.len();
                }
                break;
            };
            found.push(question(message).map_or_else(|| Seen { unreadable: true, ..Seen::default() }, |(name, _)| of_question(name)));
            at += size;
        }
        self.forget(at);
        Some(found)
    }

    /// The HTTP requests that follow the first one in the same connection, also those in its own packet.
    pub fn next_requests(&mut self, sequence: u32, data: &[u8], ahead: usize) -> Option<Vec<Seen>> {
        self.follow(sequence, data, ahead)?;
        let (mut found, mut body) = (Vec::new(), self.body);
        let whole = self.stream.start();
        // What is read, and up to where there is no blank line: nothing is read twice, as there may be a lot after a loss.
        let (mut at, mut searched) = (0, 0);
        // Each line may be the first one of a request, and so may what follows a body. Those of a body count too: servers
        // that ignore the length of a body would take them as requests.
        while at < whole.len() {
            let start = &whole[at..];
            let line = start.iter().position(|byte| *byte == b'\n').map_or(start.len(), |end| end + 1);
            if body > 0 && line >= body {
                at += body; // the rest of the line is not of the body
                body = 0;
                continue;
            }
            let mut used = line;
            match request_line(start) {
                Start::Request => {
                    let (from, head) = (searched.max(at) - at, &start[..start.len().min(MAX_START)]);
                    match head.get(from..).and_then(head_end).map(|end| from + end) {
                        Some(end) => {
                            found.push(http(&start[..end]));
                            (used, body) = (end, body_length(&start[..end]));
                            at += used;
                            continue;
                        }
                        None if start.len() < MAX_START => break,
                        None => {
                            found.push(Seen { unreadable: true, ..http(head) });
                            searched = at + head.len() - 2; // one may start in the last two bytes
                        }
                    }
                }
                Start::Maybe if start.len() < MAX_START / 2 => break,
                _ => {}
            }
            at += used;
            body = body.saturating_sub(used);
        }
        self.forget(at);
        self.body = body;
        Some(found)
    }

    /// A datagram that the device sent to `port`.
    pub fn udp(&mut self, datagram: &[u8], port: u16) -> Option<Seen> {
        if !datagram.first().is_some_and(|first| is_long_header(*first) && first & 0x40 != 0) || datagram.len() < 7 {
            return Some(Seen::default());
        }
        let unreadable = || Some(Seen { kind: if port == 443 { Kind::Quic } else { Kind::Other }, unreadable: port == 443, ..Seen::default() });
        self.datagrams += 1;
        // Only version 1 is deployed; another one on this port is a way around the rules, or needs a new reader.
        if datagram[1..5] != [0, 0, 0, 1] || self.datagrams > MAX_DATAGRAMS {
            return unreadable();
        }
        let mut at = 0;
        while at < datagram.len() && is_long_header(datagram[at]) {
            let Ok(header) = parse_long_header(datagram, at) else { break };
            let end = at + header.packet_length.max(1);
            if header.packet_type == PACKET_INITIAL && header.version == 1 {
                let packet = &datagram[at..end.min(datagram.len())];
                let offset = header.payload_offset - at;
                // The keys come from the first address of the connection; after a Retry, from the new one.
                let opened = self.keys.as_ref().and_then(|keys| open(keys, packet, offset)).or_else(|| {
                    let keys = PacketKeys::initial(&initial_secrets(&header.destination_cid).0);
                    let opened = open(&keys, packet, offset)?;
                    self.keys = Some(Box::new(keys));
                    Some(opened)
                });
                for frame in opened.and_then(|payload| parse_frames(&payload).ok()).unwrap_or_default() {
                    if let Frame::Crypto { offset, data } = frame {
                        self.hello.add(usize::try_from(offset).unwrap_or(usize::MAX), &data);
                    }
                }
            }
            at = end;
        }
        match tls_hello::read_message(self.hello.start()) {
            Peek::Complete(hello) => Some(Seen { kind: Kind::Quic, name: Some(hello.server_name).filter(|name| !name.is_empty()), ..Seen::default() }),
            Peek::Partial => None,
            Peek::Other => unreadable(),
        }
    }
}

fn open(keys: &PacketKeys, packet: &[u8], offset: usize) -> Option<Vec<u8>> {
    let mut packet = packet.to_vec();
    let (number, length) = remove_header_protection(keys, &mut packet, offset).ok()?;
    let (header, sealed) = packet.split_at_checked(offset + length)?;
    keys.open(number, header, sealed)
}

#[cfg(test)]
pub mod tests {
    use wsbuilder::quic::crypto::apply_header_protection;
    use wsbuilder::quic::frames::serialize_frames;
    use wsbuilder::quic::packet::build_long_header;

    use super::*;

    /// A ClientHello for `name`, without its record.
    pub fn hello(name: &str) -> Vec<u8> {
        let sni = [&[0, 0][..], &(name.len() as u16 + 5).to_be_bytes(), &(name.len() as u16 + 3).to_be_bytes(), &[0], &(name.len() as u16).to_be_bytes(), name.as_bytes()].concat();
        let extensions = if name.is_empty() { vec![] } else { sni };
        let body = [&[3, 3][..], &[7; 32], &[0], &[0, 2, 0x13, 1], &[1, 0], &(extensions.len() as u16).to_be_bytes(), &extensions].concat();
        [&[1, 0][..], &(body.len() as u16).to_be_bytes(), &body].concat()
    }

    pub fn record(name: &str) -> Vec<u8> {
        let hello = hello(name);
        [&[22, 3, 1][..], &(hello.len() as u16).to_be_bytes(), &hello].concat()
    }

    /// A QUIC Initial of the client with `frames`.
    pub fn initial(cid: &[u8], number: u64, frames: &[Frame]) -> Vec<u8> {
        let keys = PacketKeys::initial(&initial_secrets(&[8; 8]).0);
        let mut payload = serialize_frames(frames);
        payload.resize(payload.len().max(1200), 0);
        let mut packet = build_long_header(PACKET_INITIAL, 1, cid, &[4; 8], number, 4, payload.len() + 16, b"");
        let offset = packet.len() - 4;
        let sealed = keys.seal(number, &packet, &payload);
        packet.extend(sealed);
        apply_header_protection(&keys, &mut packet, offset, 4);
        packet
    }

    #[test]
    fn a_name_is_found_however_the_stream_is_cut() {
        let record = record("video.example");
        for size in [1, 7, 30, 1000] {
            let mut reader = Reader::from_syn(u32::MAX - 20);
            let pieces: Vec<(usize, &[u8])> = record.chunks(size).enumerate().map(|(index, piece)| (index * size, piece)).collect();
            let mut found = None;
            // The last piece first, and the sequence number wraps around.
            for (at, piece) in pieces.iter().rev() {
                assert!(found.is_none());
                found = reader.tcp((u32::MAX - 19).wrapping_add(*at as u32), piece, 443);
            }
            assert_eq!(found.unwrap().name.as_deref(), Some("video.example"), "pieces of {size}");
        }
        assert_eq!(Reader::default().tcp(5, b"SSH-2.0-x\r\n", 22), Some(Seen::default()));
        assert!(Reader::default().tcp(5, &[22, 3, 1, 255, 255].repeat(4000), 443).is_some(), "it never waits forever");
    }

    #[test]
    fn lenient_servers_do_not_hide_requests() {
        let read = |text: &str| Reader::default().tcp(0, text.as_bytes(), 80).unwrap();
        for text in ["\r\n\nGET /a HTTP/1.1\nHost: x.example\n\n", "FETCH\t/a HTTP/1.1\r\nHost : X.example.\r\n\r\n", "get  /a  http/1.1\r\nhost:x.example\n\r\n"] {
            let seen = read(text);
            assert_eq!((seen.kind, seen.name.as_deref(), seen.url.as_str(), seen.unreadable), (Kind::Http, Some("x.example"), "x.example/a", false), "{text:?}");
        }
        for text in ["GET / HTTP/1.1\r\nHost: a.example\r\nHost: b.example\r\n\r\n", "GET http://a.example/ HTTP/1.1\r\nHost: b.example\r\n\r\n", "PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n"] {
            assert!(read(text).unreadable, "{text:?}");
        }
        assert_eq!(read("EHLO mail.example\r\n"), Seen::default());
        assert_eq!(read("SSH-2.0-OpenSSH_9 Debian\r\n"), Seen::default());
        assert_eq!(read(&"x".repeat(40)), Seen::default());
    }

    #[test]
    fn every_request_of_a_connection_is_seen() {
        let text = "GET /1 HTTP/1.1\r\nHost: a.example\r\n\r\nPOST /2 HTTP/1.1\r\nHost: b.example\r\nContent-Length: 10\r\n\r\nline\nabodyGET /3 HTTP/1.1\r\nHost: c.example\r\n\r\n";
        let last = format!("{text}{}", "GET /4 HTTP/1.1\nHost: d.example\n\n");
        for size in [3, 50, 1000] {
            let (mut reader, mut urls, mut is_first) = (Reader::from_syn(99), vec![], true);
            for (index, piece) in last.as_bytes().chunks(size).enumerate() {
                let sequence = 100 + (index * size) as u32;
                let found = if is_first { reader.tcp(sequence, piece, 80).into_iter().collect() } else { reader.next_requests(sequence, piece, 0).unwrap() };
                if is_first && !found.is_empty() {
                    is_first = false;
                    urls.extend(reader.next_requests(sequence, &[], 0).unwrap().into_iter().map(|seen| seen.url));
                    urls.insert(0, found[0].url.clone());
                } else {
                    urls.extend(found.into_iter().map(|seen| seen.url));
                }
            }
            assert_eq!(urls, ["a.example/1", "b.example/2", "c.example/3", "d.example/4"], "pieces of {size}");
        }
        let mut reader = Reader::from_syn(99);
        reader.tcp(100, b"GET / HTTP/1.1\r\nHost: a\r\n\r\n", 80).unwrap();
        assert!(reader.next_requests(100 + 30_000, b"x", 0).is_none(), "it waits for what is missing");
        for index in 0..40 {
            assert_eq!(reader.next_requests(127 + index * 1000, &[b'x'; 1000], 0), Some(vec![]), "a long body");
        }
        assert!(reader.held() < 40_000);
    }

    #[test]
    fn requests_say_their_host_also_to_a_proxy() {
        let read = |text: &str| Reader::default().tcp(0, text.as_bytes(), 80);
        assert_eq!(read("GET /a HTTP/1.1\r\nHost: X.exam"), None);
        for (text, name, url) in [
            ("GET /a?b=1 HTTP/1.1\r\nA: b\r\nhost: X.example:80\r\n\r\n", "x.example", "x.example/a?b=1"),
            ("CONNECT y.example:443 HTTP/1.1\r\nHost: other\r\n\r\n", "y.example", "y.example"),
            ("GET http://z.example/p HTTP/1.1\r\nHost: other\r\n\r\n", "z.example", "z.example/p"),
        ] {
            let seen = read(text).unwrap();
            assert_eq!((seen.kind, seen.name.as_deref(), seen.url.as_str()), (Kind::Http, Some(name), url));
        }
        let query = [&b"\0\x1e\0\x01\x01\0\0\x01\0\0\0\0\0\0"[..], b"\x04host\x07example\0\0\x01\0\x01"].concat();
        let (mut reader, size) = (Reader::default(), query.len() as u32);
        assert_eq!(reader.tcp(0, &query[..9], 53), None);
        assert_eq!(reader.tcp(9, &query[9..], 53).unwrap().name.as_deref(), Some("host.example"));
        let next = [&query[..], &query, &query[..5]].concat();
        assert_eq!(reader.next_questions(size, &next, 0).unwrap().len(), 2);
    }

    #[test]
    fn quic_names_are_read_across_frames_and_datagrams() {
        let hello = hello("video.example");
        let crypto = |from: usize, to: usize| Frame::Crypto { offset: from as u64, data: hello[from..to].to_vec() };
        let end = hello.len();
        let mut reader = Reader::default();
        // As Chrome does: several frames out of order, and two datagrams. The second one goes to another address.
        assert_eq!(reader.udp(&initial(&[8; 8], 0, &[crypto(40, 50), Frame::Ping, crypto(0, 20)]), 443), None);
        let seen = reader.udp(&initial(&[9; 8], 1, &[crypto(50, end), crypto(20, 40)]), 443).unwrap();
        assert_eq!((seen.kind, seen.name.as_deref()), (Kind::Quic, Some("video.example")));
        let mut other = initial(&[8; 8], 0, &[crypto(0, end)]);
        other[4] = 9;
        assert!(Reader::default().udp(&other, 443).unwrap().unreadable, "an unknown version");
        assert_eq!(Reader::default().udp(b"\x01\x02\x03", 5000), Some(Seen::default()));
        assert_eq!(Reader::default().udp(&[0x40; 50], 443), Some(Seen::default()));
    }
}

//! Passive decoders of the traffic that passes by: HTTP/1, HTTP/2 and WebSocket. They see a copy of the bytes, so
//! a decoder that gives up never changes what is relayed.

use std::collections::{BTreeMap, VecDeque};

use wsbuilder::hpack::Decoder;
use wsbuilder::http2::{could_be_preface, decode_settings, parse_frame_header, strip_padding};

use crate::mitm::exchange::{header, redacted, Exchange, Headers};
use crate::mitm::inflate::deflate;
use crate::policy::names::could_be_request;

pub const PREFACE: &[u8] = b"PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n";
const MAX_HEAD: usize = 64 * 1024;
const MAX_FRAME: usize = 1024 * 1024;
const MAX_STREAMS: usize = 256;
pub const METHODS: [&str; 9] = ["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS", "CONNECT", "TRACE"];

/// Why a decoder stopped.
type Stop = &'static str;
pub type Emit = Box<dyn FnMut(Exchange) + Send>;
/// Says whether a request, by its method and address, may go on.
pub type Ask = Box<dyn FnMut(&str, &str) -> bool + Send>;
const REFUSED: Stop = "refused by a rule";
const CHANGED: Stop = "the connection changed to another protocol";

/// What the decoders share: where results go and how the connection is described.
struct Context {
    emit: Emit,
    host: String,
    tls: bool,
    limit: usize,
    ask: Option<Ask>,
    /// With rules about requests, what cannot be read does not pass.
    must_read: bool,
}

impl Context {
    /// Reports a request that the rules refuse.
    fn judge(&mut self, method: &str, url: &str, exchange: &Exchange) -> Result<(), Stop> {
        if self.ask.as_mut().is_none_or(|ask| ask(method, url)) {
            return Ok(());
        }
        (self.emit)(exchange.clone().finish("Refused by a rule: it never reached the site."));
        Err(REFUSED)
    }
}

fn text(raw: &[u8]) -> String {
    String::from_utf8_lossy(raw).into_owned()
}

// ---------------------------------------------------------------- WebSocket

#[derive(Default)]
struct WsSide {
    buffer: Vec<u8>,
    /// Text or binary, compressed, and the payload so far.
    message: Option<(bool, bool, Vec<u8>, u64)>,
    history: Vec<u8>,
    forgets: bool,
}

struct WebSocket {
    url: String,
    compressed: bool,
    sides: [WsSide; 2],
}

impl WebSocket {
    fn new(url: String, extensions: &str) -> Result<WebSocket, Stop> {
        let mut socket = WebSocket { url, compressed: false, sides: Default::default() };
        let mut options = extensions.split(';').map(|option| option.trim().to_ascii_lowercase());
        match options.next().as_deref() {
            None | Some("") => return Ok(socket),
            Some("permessage-deflate") => socket.compressed = true,
            _ => return Err("unknown WebSocket extension"),
        }
        for option in options {
            match option.split('=').next().unwrap_or("").trim() {
                "client_no_context_takeover" => socket.sides[0].forgets = true,
                "server_no_context_takeover" => socket.sides[1].forgets = true,
                "client_max_window_bits" | "server_max_window_bits" => {}
                _ => return Err("unknown WebSocket compression parameter"),
            }
        }
        Ok(socket)
    }

    fn feed(&mut self, context: &mut Context, from_client: bool, data: &[u8]) -> Result<(), Stop> {
        let side = &mut self.sides[usize::from(!from_client)];
        side.buffer.extend_from_slice(data);
        while let [first, second, ..] = side.buffer[..] {
            let masked = second & 0x80 != 0;
            if masked != from_client || first & 0x30 != 0 {
                return Err("invalid WebSocket frame");
            }
            let extra = match second & 0x7f {
                126 => 2,
                127 => 8,
                _ => 0,
            };
            let Some(length) = side.buffer.get(2..2 + extra) else { return Ok(()) };
            let size = length.iter().fold(0u64, |sum, byte| sum << 8 | u64::from(*byte));
            let size = if extra == 0 { u64::from(second & 0x7f) } else { size };
            if size > MAX_FRAME as u64 {
                return Err("WebSocket frame above the inspection limit");
            }
            let start = 2 + extra + if masked { 4 } else { 0 };
            if side.buffer.len() < start + size as usize {
                return Ok(());
            }
            let frame: Vec<u8> = side.buffer.drain(..start + size as usize).collect();
            let mut payload = frame[start..].to_vec();
            if masked {
                let mask = &frame[start - 4..start];
                payload.iter_mut().enumerate().for_each(|(at, byte)| *byte ^= mask[at % 4]);
            }
            let last = first & 0x80 != 0;
            match first & 15 {
                8..=10 if size <= 125 && last => continue,
                kind @ (1 | 2) if side.message.is_none() => side.message = Some((kind == 1, first & 0x40 != 0, Vec::new(), 0)),
                0 if side.message.is_some() => {}
                _ => return Err("invalid WebSocket frame sequence"),
            }
            let Some((is_text, compressed, content, total)) = &mut side.message else { continue };
            *total += size;
            if *compressed || content.len() < context.limit {
                content.extend_from_slice(&payload);
            }
            if content.len() > MAX_FRAME.max(context.limit) * 2 || *compressed && !self.compressed {
                return Err("WebSocket message above the inspection limit");
            }
            if !last {
                continue;
            }
            let mode = if *is_text { "WebSocket text" } else { "WebSocket binary" };
            let mut exchange = Exchange::new(if from_client { "WS →" } else { "WS ←" }, &self.url, mode, context.limit);
            let body = exchange.body(from_client);
            if *compressed {
                content.extend_from_slice(&[0, 0, 0xff, 0xff]);
                let output = deflate(content, &side.history, MAX_FRAME).ok_or("WebSocket message could not be decompressed")?;
                body.feed(&output.data);
                if !side.forgets {
                    side.history.extend_from_slice(&output.data);
                    let old = side.history.len().saturating_sub(32768);
                    side.history.drain(..old);
                }
            } else {
                body.feed(content);
                body.total = *total;
            }
            side.message = None;
            (context.emit)(exchange.finish(""));
        }
        Ok(())
    }
}

// ------------------------------------------------------------------- HTTP/1

#[derive(Clone, Copy, PartialEq)]
enum State {
    Head,
    Length(u64),
    ChunkSize,
    Chunk(u64),
    Trailers,
    UntilClose,
}

struct Http1Side {
    buffer: Vec<u8>,
    state: State,
}

/// Exchanges still open, oldest first; more than one with pipelining.
struct Http1 {
    sides: [Http1Side; 2],
    open: VecDeque<Exchange>,
    /// The newest exchange still waits for the rest of its request.
    sending: bool,
    socket: Option<WebSocket>,
}

fn find(data: &[u8], pattern: &[u8]) -> Option<usize> {
    data.windows(pattern.len()).position(|window| window == pattern)
}

/// First line and headers. Obsolete folded lines are refused.
pub fn parse_head(head: &[u8]) -> Result<(String, Headers), Stop> {
    let head = text(head);
    let mut lines = head.split("\r\n");
    let first = lines.next().unwrap_or("").to_string();
    let field = |line: &str| {
        let (name, value) = line.split_once(':')?;
        (!name.is_empty() && !name.contains([' ', '\t'])).then(|| (name.to_string(), value.trim().to_string()))
    };
    let headers = lines.map(field).collect::<Option<Headers>>().ok_or("invalid HTTP header")?;
    Ok((first, headers))
}

/// How the body of a message is delimited, when the headers say so. Ambiguous messages are refused.
fn framing(headers: &Headers) -> Result<Option<State>, Stop> {
    let mut found = None;
    for (name, value) in headers {
        let state = if name.eq_ignore_ascii_case("content-length") {
            State::Length(value.parse().map_err(|_| "invalid Content-Length")?)
        } else if name.eq_ignore_ascii_case("transfer-encoding") && value.eq_ignore_ascii_case("chunked") {
            State::ChunkSize
        } else if name.eq_ignore_ascii_case("transfer-encoding") {
            return Err("unknown Transfer-Encoding");
        } else {
            continue;
        };
        if found.is_some_and(|found| found != state) {
            return Err("ambiguous message length");
        }
        found = Some(state);
    }
    Ok(found)
}

impl Http1 {
    fn new() -> Http1 {
        let side = || Http1Side { buffer: Vec::new(), state: State::Head };
        Http1 { sides: [side(), side()], open: VecDeque::new(), sending: false, socket: None }
    }

    fn feed(&mut self, context: &mut Context, from_client: bool, data: &[u8]) -> Result<(), Stop> {
        if let Some(socket) = &mut self.socket {
            return socket.feed(context, from_client, data);
        }
        let side = usize::from(!from_client);
        self.sides[side].buffer.extend_from_slice(data);
        loop {
            let Http1Side { buffer, state } = &mut self.sides[side];
            let mut done = false;
            match *state {
                State::Head => {
                    let Some(end) = find(buffer, b"\r\n\r\n") else {
                        if from_client && context.must_read && (find(buffer, b"\n\n").is_some() || find(buffer, b"\n\r\n").is_some()) {
                            return Err("invalid HTTP request"); // some servers take it
                        }
                        return if buffer.len() > MAX_HEAD { Err("HTTP headers above the inspection limit") } else { Ok(()) };
                    };
                    let head: Vec<u8> = buffer.drain(..end + 4).collect();
                    let (line, headers) = parse_head(&head[..end])?;
                    let next = if from_client { self.request(context, &line, &headers)? } else { self.response(context, &line, &headers)? };
                    if let Some(socket) = &mut self.socket {
                        let [client, server] = &mut self.sides;
                        socket.feed(context, true, &std::mem::take(&mut client.buffer))?;
                        return socket.feed(context, false, &std::mem::take(&mut server.buffer));
                    }
                    self.sides[side].state = next;
                    done = next == State::Length(0);
                }
                State::Length(left) | State::Chunk(left) => {
                    if buffer.is_empty() {
                        return Ok(());
                    }
                    let size = left.min(buffer.len() as u64);
                    let part: Vec<u8> = buffer.drain(..size as usize).collect();
                    let is_chunk = matches!(state, State::Chunk(_));
                    *state = if is_chunk { State::Chunk(left - size) } else { State::Length(left - size) };
                    // A chunk ends with a line break, which is not content.
                    let content = if is_chunk { &part[..part.len().min(left.saturating_sub(2) as usize)] } else { &part };
                    self.content(from_client, content);
                    if left == size {
                        done = !is_chunk;
                        self.sides[side].state = if is_chunk { State::ChunkSize } else { State::Head };
                    }
                }
                State::ChunkSize => {
                    let Some(end) = find(buffer, b"\r\n") else {
                        return if buffer.len() > 1024 { Err("invalid chunk") } else { Ok(()) };
                    };
                    let line = text(&buffer.drain(..end + 2).collect::<Vec<u8>>());
                    let size = line.split(';').next().unwrap_or("").trim();
                    let size = u64::from_str_radix(size, 16).ok().filter(|size| *size < 1 << 48).ok_or("invalid chunk")?;
                    *state = if size == 0 { State::Trailers } else { State::Chunk(size + 2) };
                }
                State::Trailers => {
                    let Some(end) = find(buffer, b"\r\n") else {
                        return if buffer.len() > MAX_HEAD { Err("HTTP trailers above the inspection limit") } else { Ok(()) };
                    };
                    buffer.drain(..end + 2);
                    done = end == 0;
                }
                State::UntilClose => {
                    let part = std::mem::take(buffer);
                    self.content(from_client, &part);
                    return Ok(());
                }
            }
            if done {
                self.sides[side].state = State::Head;
                if from_client {
                    self.sending = false;
                } else if let Some(exchange) = self.open.pop_front() {
                    self.sending &= !self.open.is_empty();
                    (context.emit)(exchange.finish(""));
                }
            }
        }
    }

    fn content(&mut self, from_client: bool, data: &[u8]) {
        let exchange = if !from_client { self.open.front_mut() } else if self.sending { self.open.back_mut() } else { None };
        if let Some(exchange) = exchange {
            exchange.body(from_client).feed(data);
        }
    }

    fn request(&mut self, context: &mut Context, line: &str, headers: &Headers) -> Result<State, Stop> {
        let mut parts = line.split(' ');
        let (Some(method), Some(target), Some("HTTP/1.0" | "HTTP/1.1"), None) = (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return Err("invalid HTTP request");
        };
        if self.open.len() >= MAX_STREAMS {
            return Err("too many HTTP requests at once");
        }
        let host = Some(header(headers, "host")).filter(|host| !host.is_empty()).unwrap_or(&context.host);
        let url = if target.contains("://") { target.into() } else { format!("{}://{host}{target}", if context.tls { "https" } else { "http" }) };
        let mode = if context.tls { "HTTPS decrypted" } else { "HTTP plaintext" };
        let mut exchange = Exchange::new(method, &url, mode, context.limit);
        exchange.request_headers = redacted(headers);
        context.judge(method, &url, &exchange)?;
        self.open.push_back(exchange);
        self.sending = true;
        Ok(framing(headers)?.unwrap_or(State::Length(0)))
    }

    fn response(&mut self, context: &mut Context, line: &str, headers: &Headers) -> Result<State, Stop> {
        let status = line.strip_prefix("HTTP/1.").and_then(|rest| rest.get(2..5)?.parse::<u16>().ok()).ok_or("invalid HTTP response")?;
        let Some(exchange) = self.open.front_mut() else { return Err("HTTP response without a request") };
        if status < 200 && status != 101 {
            return Ok(State::Head); // the real answer follows
        }
        exchange.facts.set("status", i64::from(status));
        exchange.response_headers = redacted(headers);
        let method = crate::files::text(&exchange.facts, "method").to_string();
        if status == 101 || method == "CONNECT" && status < 300 {
            let url = crate::files::text(&exchange.facts, "url").to_string();
            let exchange = self.open.pop_front().expect("checked above");
            (context.emit)(exchange.finish(""));
            if !header(headers, "upgrade").eq_ignore_ascii_case("websocket") {
                return Err(CHANGED);
            }
            self.socket = Some(WebSocket::new(url, header(headers, "sec-websocket-extensions"))?);
        }
        let empty = method == "HEAD" || matches!(status, 101 | 204 | 304);
        Ok(if empty { State::Length(0) } else { framing(headers)?.unwrap_or(State::UntilClose) })
    }

    fn close(&mut self, context: &mut Context) {
        let complete = self.sides[1].state == State::UntilClose;
        for (at, exchange) in self.open.drain(..).enumerate() {
            let note = if at == 0 && complete { "" } else { "The connection ended before the exchange was complete." };
            (context.emit)(exchange.finish(note));
        }
    }
}

// ------------------------------------------------------------------- HTTP/2

struct Http2Side {
    buffer: Vec<u8>,
    decoder: Decoder,
    /// Stream, header block so far, and whether the stream ends with it.
    block: Option<(u32, Vec<u8>, bool)>,
}

struct Http2 {
    sides: [Http2Side; 2],
    preface: bool,
    streams: BTreeMap<u32, Exchange>,
}

impl Http2 {
    fn new() -> Http2 {
        let side = || {
            let decoder = Decoder { max_allowed_size: MAX_HEAD, ..Default::default() };
            Http2Side { buffer: Vec::new(), decoder, block: None }
        };
        Http2 { sides: [side(), side()], preface: false, streams: BTreeMap::new() }
    }

    fn feed(&mut self, context: &mut Context, from_client: bool, data: &[u8]) -> Result<(), Stop> {
        let side = usize::from(!from_client);
        self.sides[side].buffer.extend_from_slice(data);
        if from_client && !self.preface {
            let buffer = &mut self.sides[0].buffer;
            if buffer.len() < PREFACE.len() {
                return Ok(());
            }
            if !buffer.starts_with(PREFACE) {
                return Err("missing HTTP/2 preface");
            }
            buffer.drain(..PREFACE.len());
            self.preface = true;
        }
        while let Some((size, kind, flags, stream)) = parse_frame_header(&self.sides[side].buffer) {
            if size > MAX_FRAME {
                return Err("HTTP/2 frame above the inspection limit");
            }
            if self.sides[side].buffer.len() < 9 + size {
                break;
            }
            let frame: Vec<u8> = self.sides[side].buffer.drain(..9 + size).collect();
            self.frame(context, from_client, kind, flags, stream, &frame[9..])?;
        }
        Ok(())
    }

    fn frame(&mut self, context: &mut Context, from_client: bool, kind: u8, flags: u8, stream: u32, payload: &[u8]) -> Result<(), Stop> {
        const INVALID: Stop = "invalid HTTP/2 frame";
        let (ends_stream, ends_headers) = (flags & 1 != 0, flags & 4 != 0);
        let side = usize::from(!from_client);
        if self.sides[side].block.is_some() != (kind == 9) {
            return Err("invalid HTTP/2 header sequence");
        }
        match kind {
            // DATA
            0 => {
                let data = strip_padding(payload, flags).map_err(|_| INVALID)?;
                if let Some(exchange) = self.streams.get_mut(&stream) {
                    exchange.body(from_client).feed(data);
                    if ends_stream && !from_client {
                        self.finish(context, stream, "");
                    }
                }
            }
            // HEADERS and CONTINUATION
            1 | 9 => {
                let mut part = payload;
                if kind == 1 {
                    part = strip_padding(payload, flags).map_err(|_| INVALID)?;
                    if flags & 0x20 != 0 {
                        part = part.get(5..).ok_or(INVALID)?; // priority
                    }
                    self.sides[side].block = Some((stream, Vec::new(), ends_stream));
                }
                let Some((expected, block, ends)) = self.sides[side].block.as_mut() else { return Err(INVALID) };
                block.extend_from_slice(part);
                if *expected != stream || block.len() > MAX_HEAD {
                    return Err("HTTP/2 headers above the inspection limit");
                }
                if ends_headers {
                    let (block, ends) = (std::mem::take(block), *ends);
                    self.sides[side].block = None;
                    let headers = self.sides[side].decoder.decode(&block, Some(4 * MAX_HEAD)).map_err(|_| "invalid HTTP/2 headers")?;
                    self.headers(context, from_client, stream, &headers, ends)?;
                }
            }
            // RST_STREAM
            3 if self.streams.contains_key(&stream) => self.finish(context, stream, "The HTTP/2 stream was cancelled."),
            // SETTINGS: a table size limits what the other side may use.
            4 if flags & 1 == 0 => {
                let table = decode_settings(payload).map_err(|_| INVALID)?.into_iter().find(|(key, _)| *key == 1);
                if let Some((_, size)) = table {
                    self.sides[1 - side].decoder.max_allowed_size = (size as usize).min(MAX_HEAD);
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn headers(&mut self, context: &mut Context, from_client: bool, stream: u32, headers: &Headers, ends: bool) -> Result<(), Stop> {
        if from_client && !header(headers, ":method").is_empty() {
            if self.streams.len() >= MAX_STREAMS {
                return Err("too many HTTP/2 streams at once");
            }
            let or = |name: &str, default: &str| Some(header(headers, name)).filter(|value| !value.is_empty()).unwrap_or(default).to_string();
            let scheme = or(":scheme", if context.tls { "https" } else { "http" });
            let url = format!("{scheme}://{}{}", or(":authority", &context.host), header(headers, ":path"));
            let mode = if context.tls { "HTTP/2 HTTPS decrypted" } else { "HTTP/2 plaintext" };
            let mut exchange = Exchange::new(header(headers, ":method"), &url, mode, context.limit);
            exchange.request_headers = redacted(headers);
            context.judge(header(headers, ":method"), &url, &exchange)?;
            exchange.request_headers.clear();
            self.streams.insert(stream, exchange);
        }
        let Some(exchange) = self.streams.get_mut(&stream) else { return Ok(()) };
        if from_client {
            exchange.request_headers.extend(redacted(headers));
            return Ok(());
        }
        if let Ok(status) = header(headers, ":status").parse::<i64>() {
            if status < 200 {
                return Ok(());
            }
            exchange.facts.set("status", status);
        }
        exchange.response_headers.extend(redacted(headers));
        if ends {
            self.finish(context, stream, "");
        }
        Ok(())
    }

    fn finish(&mut self, context: &mut Context, stream: u32, note: &str) {
        if let Some(exchange) = self.streams.remove(&stream) {
            (context.emit)(exchange.finish(note));
        }
    }
}

// ----------------------------------------------------------------- Observer

enum Decoding {
    /// Not enough bytes yet to know the protocol.
    Unknown(Vec<u8>),
    Http1(Box<Http1>),
    Http2(Box<Http2>),
    /// Another protocol, or a decoder that gave up.
    Off,
}

/// Recognises the protocol of a connection and reports its exchanges.
pub struct Observer {
    context: Context,
    decoding: Decoding,
    /// Why the decoder gave up, if it did.
    pub error: Option<Stop>,
    /// The connection must end here.
    pub is_refused: bool,
}

impl Observer {
    pub fn new(emit: Emit, host: &str, tls: bool, is_http2: bool, limit: usize) -> Observer {
        let decoding = if is_http2 { Decoding::Http2(Box::new(Http2::new())) } else { Decoding::Unknown(Vec::new()) };
        Observer { context: Context { emit, host: host.into(), tls, limit, ask: None, must_read: false }, decoding, error: None, is_refused: false }
    }

    /// Asks about every request. With `must_read`, one that cannot be read is refused.
    pub fn judged(mut self, ask: Ask, must_read: bool) -> Observer {
        (self.context.ask, self.context.must_read) = (Some(ask), must_read);
        self
    }

    pub fn feed(&mut self, from_client: bool, data: &[u8]) {
        let mut first = Vec::new();
        if let Decoding::Unknown(start) = &mut self.decoding {
            if !from_client {
                return; // the server speaks first: not HTTP
            }
            start.extend_from_slice(data);
            let is_method = start.split(|byte| *byte == b' ').next().is_some_and(|word| METHODS.iter().any(|name| name.as_bytes() == word));
            let could_be_method = start.len() < 8 && METHODS.iter().any(|name| name.as_bytes().starts_with(start));
            if start.starts_with(PREFACE) || is_method && start.contains(&b' ') {
                first = std::mem::take(start);
                self.decoding =
                    if first.starts_with(PREFACE) { Decoding::Http2(Box::new(Http2::new())) } else { Decoding::Http1(Box::new(Http1::new())) };
            } else if could_be_method || start.len() < PREFACE.len() && could_be_preface(start) {
                return;
            } else {
                let (is_request, could_be) = if self.context.must_read { could_be_request(start) } else { (false, false) };
                if could_be && start.len() < MAX_HEAD {
                    return;
                }
                self.is_refused = is_request;
                self.decoding = Decoding::Off;
            }
        }
        let data = if first.is_empty() { data } else { &first };
        let result = match &mut self.decoding {
            Decoding::Http1(decoder) => decoder.feed(&mut self.context, from_client, data),
            Decoding::Http2(decoder) => decoder.feed(&mut self.context, from_client, data),
            _ => return,
        };
        if let Err(reason) = result {
            let has_changed = reason == CHANGED || matches!(&self.decoding, Decoding::Http1(decoder) if decoder.socket.is_some());
            self.is_refused = reason == REFUSED || self.context.must_read && !has_changed;
            self.close();
            self.error = Some(reason);
        }
    }

    /// Reports what was left open.
    pub fn close(&mut self) {
        match std::mem::replace(&mut self.decoding, Decoding::Off) {
            Decoding::Http1(mut decoder) => decoder.close(&mut self.context),
            Decoding::Http2(decoder) => {
                for exchange in decoder.streams.into_values() {
                    (self.context.emit)(exchange.finish("The HTTP/2 stream was incomplete when the connection ended."));
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::files::{int, text};
    use std::sync::{Arc, Mutex};
    use wsbuilder::hpack::Encoder;
    use wsbuilder::http2::Frame;
    use wsbuilder::Json;

    /// Feeds each `(from client, bytes)` split in pieces of `size` and returns the reported exchanges.
    pub fn observe(parts: &[(bool, &[u8])], size: usize, http2: bool) -> (Vec<Json>, Option<Stop>) {
        let found = Arc::new(Mutex::new(Vec::new()));
        let theirs = found.clone();
        let emit = Box::new(move |exchange: Exchange| theirs.lock().unwrap().push(exchange.detail()));
        let mut observer = Observer::new(emit, "fallback", true, http2, 1000);
        for (from_client, data) in parts {
            data.chunks(size).for_each(|piece| observer.feed(*from_client, piece));
        }
        observer.close();
        let error = observer.error;
        drop(observer);
        (Arc::try_unwrap(found).unwrap().into_inner().unwrap(), error)
    }

    fn content(row: &Json, side: &str) -> String {
        text(row.get(side).unwrap(), "text").to_string()
    }

    #[test]
    fn http1_with_every_kind_of_body() {
        let requests: &[u8] = b"POST /a HTTP/1.1\r\nHost: x.example\r\nContent-Length: 3\r\n\r\nabcGET /b HTTP/1.1\r\nHost: x.example\r\nCookie: s\r\n\r\nHEAD /c HTTP/1.1\r\n\r\nGET /d HTTP/1.0\r\n\r\n";
        let answers: &[u8] = b"HTTP/1.1 100 Continue\r\n\r\nHTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n4;x=1\r\nwxyz\r\n1\r\n!\r\n0\r\nT: 1\r\n\r\nHTTP/1.1 304 Not Modified\r\nContent-Length: 9\r\n\r\nHTTP/1.1 200 OK\r\nContent-Length: 9\r\n\r\nHTTP/1.1 200 OK\r\n\r\nuntil the end";
        for size in [1, 7, 10_000] {
            let (rows, error) = observe(&[(true, requests), (false, answers)], size, false);
            assert_eq!((rows.len(), error), (4, None), "pieces of {size}");
            assert_eq!((text(&rows[0], "url"), content(&rows[0], "requestBody"), content(&rows[0], "responseBody")), ("https://x.example/a", "abc".into(), "wxyz!".into()));
            assert_eq!((int(&rows[1], "status", 0), int(&rows[1], "downBytes", -1)), (304, 0));
            assert!(!rows[1].dump().contains("\"s\""));
            assert_eq!((text(&rows[2], "method"), text(&rows[2], "url")), ("HEAD", "https://fallback/c"));
            assert_eq!((content(&rows[3], "responseBody"), text(&rows[3], "note")), ("until the end".into(), ""));
        }
        let (rows, _) = observe(&[(true, requests)], 1000, false);
        assert!(rows.len() == 4 && text(&rows[0], "note").contains("ended before"));
    }

    #[test]
    fn unclear_messages_stop_the_decoder() {
        for bad in [
            "GET / HTTP/1.1\r\nContent-Length: 1\r\nTransfer-Encoding: chunked\r\n\r\n", "GET / HTTP/1.1\r\nContent-Length: 1\r\nContent-Length: 2\r\n\r\n",
            "GET / HTTP/1.1\r\nA\r\n\r\n", "GET /\r\n\r\n", "GET / HTTP/1.1\r\nTransfer-Encoding: x\r\n\r\n", "POST / HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\nzz\r\n",
        ] {
            assert!(observe(&[(true, bad.as_bytes())], 1000, false).1.is_some(), "{bad}");
        }
        assert_eq!(observe(&[(true, b"SSH-2.0-x\r\n"), (false, b"y")], 3, false), (vec![], None));
        let long = [b"GET / HTTP/1.1\r\nA: ".to_vec(), vec![b'a'; MAX_HEAD]].concat();
        assert!(observe(&[(true, &long)], 4096, false).1.is_some());
    }

    #[test]
    fn rules_see_every_request_or_end_the_connection() {
        let refused = |parts: &[(bool, &[u8])], size: usize, http2: bool, must_read: bool| {
            let ask = Box::new(|method: &str, url: &str| method != "POST" && !url.contains("secret"));
            let mut observer = Observer::new(Box::new(|_| {}), "x.example", true, http2, 0).judged(ask, must_read);
            parts.iter().flat_map(|(from_client, data)| data.chunks(size).map(move |piece| (*from_client, piece))).any(|(from_client, piece)| {
                observer.feed(from_client, piece);
                observer.is_refused
            })
        };
        let get: &[u8] = b"GET / HTTP/1.1\r\nHost: x\r\n\r\n";
        let block = Encoder::default().encode(&[(":method", "GET"), (":path", "/secret"), (":authority", "x")].map(|(name, value)| (name.to_string(), value.to_string())));
        let http2 = [PREFACE, &[0, 0, block.len() as u8, 1, 5, 0, 0, 0, 1], &block].concat();
        for size in [1, 9, 1000] {
            assert!(!refused(&[(true, get), (false, b"HTTP/1.1 204 No\r\n\r\n"), (true, get)], size, false, true));
            assert!(refused(&[(true, get), (true, b"POST / HTTP/1.1\r\n\r\n")], size, false, false), "the second one");
            assert!(refused(&[(true, &http2)], size, true, false));
            for odd in [&b"GET / HTTP/1.1\nHost: x\n\n"[..], b"FETCH / HTTP/1.1\r\n\r\n", b"\r\nGET / HTTP/1.1\r\n\r\n", b"GET  / HTTP/1.1\r\n\r\n"] {
                assert!(refused(&[(true, odd)], size, false, true) && !refused(&[(true, odd)], size, false, false), "{}", text_of(odd));
            }
            assert!(!refused(&[(true, b"SSH-2.0-x y\r\n")], size, false, true) && !refused(&[(true, b"\x10\x20MQTT")], size, false, true));
        }
    }

    fn text_of(raw: &[u8]) -> String {
        String::from_utf8_lossy(raw).into_owned()
    }

    #[test]
    fn websocket_messages() {
        let request: &[u8] = b"GET /ws HTTP/1.1\r\nHost: x\r\nUpgrade: websocket\r\n\r\n";
        let answer: &[u8] = b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nSec-WebSocket-Extensions: permessage-deflate; server_max_window_bits=15\r\n\r\n\xc1\x07\xf2\x48\xcd\xc9\xc9\x07\x00\xc1\x05\xf2\x00\x11\x00\x00\x89\x00";
        // "Hello", masked, in two fragments (RFC 6455 5.7).
        let sent: &[u8] = &[0x01, 0x83, 1, 2, 3, 4, b'H' ^ 1, b'e' ^ 2, b'l' ^ 3, 0x80, 0x82, 1, 2, 3, 4, b'l' ^ 1, b'o' ^ 2];
        for size in [1, 1000] {
            let (rows, error) = observe(&[(true, request), (false, answer), (true, sent)], size, false);
            assert_eq!((rows.len(), error), (4, None));
            assert_eq!(int(&rows[0], "status", 0), 101);
            assert!(content(&rows[1], "responseBody") == "Hello" && content(&rows[2], "responseBody") == "Hello");
            assert_eq!((text(&rows[3], "method"), content(&rows[3], "requestBody")), ("WS →", "Hello".into()));
        }
        assert!(observe(&[(true, request), (false, answer), (true, b"\x81\x01a")], 1000, false).1.is_some(), "unmasked");
    }

    #[test]
    fn http2_streams() {
        let (mut client, mut server) = (Encoder::new(4096), Encoder::new(4096));
        let ask = |client: &mut Encoder, path: &str| client.encode(&[(":method", "POST"), (":scheme", "https"), (":authority", "h.example"), (":path", path), ("cookie", "secret")]);
        let (one, two) = (ask(&mut client, "/one"), ask(&mut client, "/two"));
        let frames = |list: Vec<Frame>| list.iter().flat_map(Frame::serialize).collect::<Vec<u8>>();
        let (start, rest) = one.split_at(5);
        let padded = [&[2u8][..], b"body", &[0, 0]].concat();
        let sent = [PREFACE.to_vec(), frames(vec![
            Frame::new(4, 0, 0, vec![0, 1, 0, 0, 0x10, 0]), Frame::new(1, 0, 1, start), Frame::new(9, 4, 1, rest), Frame::new(0, 9, 1, padded),
            Frame::new(1, 0x25, 3, [&[0u8, 0, 0, 0, 9][..], &two].concat()),
        ])].concat();
        let answer = server.encode(&[(":status", "200"), ("content-type", "text/plain")]);
        let received = frames(vec![Frame::new(1, 4, 1, answer), Frame::new(0, 1, 1, &b"done"[..]), Frame::new(3, 0, 3, vec![0, 0, 0, 8])]);
        for size in [1, 1000] {
            let (rows, error) = observe(&[(true, &sent), (false, &received)], size, true);
            assert_eq!((rows.len(), error), (2, None));
            assert_eq!((text(&rows[0], "url"), int(&rows[0], "status", 0)), ("https://h.example/one", 200));
            assert_eq!((content(&rows[0], "requestBody"), content(&rows[0], "responseBody")), ("body".into(), "done".into()));
            assert!(text(&rows[1], "url").ends_with("/two") && text(&rows[1], "note").contains("cancelled"));
            assert!(!rows[0].dump().contains("secret"));
        }
        // Without ALPN the preface is recognised.
        assert_eq!(observe(&[(true, &sent), (false, &received)], 5, false).0.len(), 2);
        assert!(observe(&[(true, &[PREFACE, &frames(vec![Frame::new(9, 4, 1, vec![])])].concat())], 100, true).1.is_some());
    }

    #[test]
    fn damaged_streams_never_panic() {
        let requests: &[u8] = b"POST /a HTTP/1.1\r\nContent-Length: 3\r\n\r\nabcGET /b HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n3\r\nabc\r\n0\r\n\r\n";
        for at in 0..requests.len() {
            for value in [0u8, b'9', b'\n', 0xff] {
                let mut bad = requests.to_vec();
                bad[at] = value;
                observe(&[(true, &bad), (false, &bad)], 5, false);
                observe(&[(true, PREFACE), (true, &bad), (false, &bad)], 5, true);
            }
        }
    }
}

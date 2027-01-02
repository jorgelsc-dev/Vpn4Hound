//! The browser proxy: an HTTP proxy that shows the traffic of a test browser, optionally leaving through an
//! external SOCKS server. It listens on the interfaces that the operator allows (all by default). Browsers of other
//! computers may not reach this computer through it, nor read what the browsers of this one left in its cache.

use std::cell::Cell;
use std::io::{self, ErrorKind, Read, Write};
use std::net::{IpAddr, SocketAddr, SocketAddrV4, TcpListener, TcpStream, ToSocketAddrs};
use std::os::fd::AsRawFd;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

use vpn4hound_common::net::split_endpoint;
use vpn4hound_common::process::wait_readable;
use wsbuilder::tls::{self, TlsClientConfig};
use wsbuilder::x509::CertificateTrust;
use wsbuilder::{obj, Json};

use crate::files::{text, unix_now};
use crate::mitm::ca::Ca;
use crate::mitm::exchange::{header, redacted, Exchange, Headers};
use crate::mitm::observe::{parse_head, Observer};
use crate::mitm::proxy::{at, describe, Failure, Inspector, Report, Scope};
use crate::mitm::relay::{is_timeout, relay, Stream};
use crate::web::cache::{is_cacheable, Cache, Entry, OBJECT_LIMIT};
use crate::web::captures::Captures;
use crate::web::gate::{is_public, Choice, Gate};
use crate::Res;

const MAX_CONNECTIONS: usize = 256;
const MAX_HEAD: usize = 64 * 1024;
const PATIENCE: Duration = Duration::from_secs(30);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(8);
/// Bytes of a page that `fetch` reads.
const SAMPLE: usize = 1024 * 1024;

/// What can change while the proxy runs.
struct Session {
    inspector: Inspector,
    socks: Option<SocketAddrV4>,
}

pub struct Settings {
    pub scope: Scope,
    pub trust: CertificateTrust,
    /// Bytes kept of each body.
    pub limit: usize,
    pub socks: Option<SocketAddrV4>,
    /// The interfaces that may use the proxy.
    pub interfaces: Choice,
}

pub struct BrowserProxy {
    pub address: SocketAddrV4,
    pub captures: Arc<Captures>,
    pub cache: Arc<Cache>,
    ca: Arc<Ca>,
    session: RwLock<Arc<Session>>,
    active: AtomicUsize,
    pub gate: Gate,
}

fn failed(stage: &'static str, reason: &str) -> Failure {
    at(stage)(io::Error::other(reason.to_string()))
}

/// Reads exactly one HTTP head and leaves what follows in the socket.
fn take_head(socket: &mut TcpStream) -> io::Result<Vec<u8>> {
    let end = Instant::now() + PATIENCE;
    let mut buffer = vec![0u8; MAX_HEAD];
    socket.set_read_timeout(Some(PATIENCE))?;
    loop {
        let size = socket.peek(&mut buffer)?;
        if let Some(at) = buffer[..size].windows(4).position(|window| window == b"\r\n\r\n") {
            buffer.truncate(at + 4);
            socket.read_exact(&mut buffer)?;
            return Ok(buffer);
        }
        if size == 0 || size == buffer.len() || Instant::now() > end {
            return Err(ErrorKind::InvalidData.into());
        }
        std::thread::sleep(Duration::from_millis(2)); // the rest of the head is on its way
    }
}

fn read_exact<const N: usize>(socket: &mut TcpStream) -> io::Result<[u8; N]> {
    let mut data = [0; N];
    socket.read_exact(&mut data).map(|()| data)
}

/// Asks a SOCKS5 server, which also resolves the name, for a connection.
fn through_socks(proxy: SocketAddrV4, host: &str, port: u16) -> io::Result<TcpStream> {
    let refused = |reason: &str| io::Error::new(ErrorKind::ConnectionRefused, reason.to_string());
    let mut socket = TcpStream::connect_timeout(&proxy.into(), CONNECT_TIMEOUT)?;
    socket.set_read_timeout(Some(PATIENCE))?;
    socket.write_all(&[5, 1, 0])?;
    if read_exact::<2>(&mut socket)? != [5, 0] {
        return Err(refused("the SOCKS server wants credentials"));
    }
    let size = u8::try_from(host.len()).map_err(|_| refused("the name is too long"))?;
    socket.write_all(&[&[5, 1, 0, 3, size][..], host.as_bytes(), &port.to_be_bytes()].concat())?;
    let [version, status, _, kind] = read_exact::<4>(&mut socket)?;
    if version != 5 || status != 0 {
        return Err(refused("the SOCKS server could not connect"));
    }
    let size = match kind {
        1 => 4,
        4 => 16,
        3 => usize::from(read_exact::<1>(&mut socket)?[0]),
        _ => return Err(refused("invalid SOCKS answer")),
    };
    socket.read_exact(&mut vec![0; size + 2])?;
    Ok(socket)
}

/// `http://host[:port]/path` split into whether it is HTTPS, host, port and path with query.
fn split_url(url: &str) -> Res<(bool, String, u16, String)> {
    let (is_tls, rest) = match url.split_once("://") {
        Some(("http", rest)) => (false, rest),
        Some(("https", rest)) => (true, rest),
        _ => return Err("Use an http:// or https:// URL.".into()),
    };
    let rest = rest.split('#').next().unwrap_or("");
    let (authority, path) = rest.split_at(rest.find(['/', '?']).unwrap_or(rest.len()));
    let default = if is_tls { ":443" } else { ":80" };
    let with_port = if authority.ends_with(']') || !authority.contains(':') { format!("{authority}{default}") } else { authority.into() };
    let (host, port) = split_endpoint(&with_port).filter(|_| !authority.contains('@')).ok_or("Use a URL with a valid host and no credentials.")?;
    if path.bytes().any(|b| b <= b' ' || b >= 0x7f) {
        return Err("The URL has characters that must be escaped.".into());
    }
    Ok((is_tls, host.to_ascii_lowercase(), port, if path.starts_with('/') { path.into() } else { format!("/{path}") }))
}

fn authority(host: &str, port: u16, default: u16) -> String {
    let host = if host.contains(':') { format!("[{host}]") } else { host.into() };
    if port == default { host } else { format!("{host}:{port}") }
}

const HOP: [&str; 6] = ["connection", "proxy-connection", "proxy-authorization", "proxy-authenticate", "keep-alive", "te"];

/// Headers that go on, without those meant only for this connection.
fn onward<'a>(headers: &'a Headers, also: &'a [&str]) -> impl Iterator<Item = &'a (String, String)> {
    let listed = header(headers, "connection").split(',').map(|name| name.trim().to_ascii_lowercase()).collect::<Vec<_>>();
    headers.iter().filter(move |(name, _)| {
        let name = name.to_ascii_lowercase();
        !HOP.contains(&name.as_str()) && !also.contains(&name.as_str()) && (!listed.contains(&name) || name == "transfer-encoding")
    })
}

fn respond(client: &mut TcpStream, status: &str, message: &str) {
    let size = message.len();
    let head = format!("HTTP/1.1 {status}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {size}\r\nConnection: close\r\n\r\n");
    let _ = client.write_all((head + message).as_bytes());
}

impl BrowserProxy {
    pub fn new(address: SocketAddrV4, ca: Arc<Ca>, captures: Arc<Captures>, settings: Settings) -> Arc<BrowserProxy> {
        let gate = Gate::new(settings.interfaces.clone());
        let session = RwLock::new(Arc::new(Self::session(&ca, &captures, settings)));
        Arc::new(BrowserProxy { address, captures, cache: Arc::default(), ca, session, active: AtomicUsize::new(0), gate })
    }

    fn session(ca: &Arc<Ca>, captures: &Arc<Captures>, mut settings: Settings) -> Session {
        // If a VPN client runs on this same computer, its transparent proxy may answer with our own certificates.
        settings.trust.add(ca.authority.certificate().clone());
        let captures = captures.clone();
        let report: Report = Arc::new(move |exchange| captures.add(exchange));
        Session { inspector: Inspector::new(ca.clone(), Arc::new(settings.trust), settings.scope, settings.limit, report), socks: settings.socks }
    }

    /// Applies new settings to the connections that open from now on.
    pub fn configure(&self, settings: Settings) {
        self.gate.set(settings.interfaces.clone());
        let session = Arc::new(Self::session(&self.ca, &self.captures, settings));
        *self.session.write().unwrap_or_else(|poisoned| poisoned.into_inner()) = session;
    }

    fn current(&self) -> Arc<Session> {
        self.session.read().unwrap_or_else(|poisoned| poisoned.into_inner()).clone()
    }

    /// Serves until `stop`.
    pub fn run(self: &Arc<Self>, listener: &TcpListener, stop: &AtomicBool) {
        while !stop.load(Ordering::Relaxed) {
            if !wait_readable([listener.as_raw_fd()], Duration::from_millis(500))[0] {
                continue;
            }
            let Ok((client, peer)) = listener.accept() else { continue };
            // Through an interface that is not chosen the connection closes at once.
            if self.active.load(Ordering::Relaxed) >= MAX_CONNECTIONS || !self.gate.allows(peer) {
                continue;
            }
            self.active.fetch_add(1, Ordering::Relaxed);
            let proxy = self.clone();
            let work = move || {
                proxy.serve(client);
                proxy.active.fetch_sub(1, Ordering::Relaxed);
            };
            if std::thread::Builder::new().name("browse".into()).spawn(work).is_err() {
                self.active.fetch_sub(1, Ordering::Relaxed);
            }
        }
    }

    /// Where the proxy itself can be reached; `0.0.0.0` is not an address to connect to.
    pub fn local(&self) -> SocketAddrV4 {
        let ip = if self.address.ip().is_unspecified() { std::net::Ipv4Addr::LOCALHOST } else { *self.address.ip() };
        SocketAddrV4::new(ip, self.address.port())
    }

    /// `remote`: the browser is on another computer. It reaches only public addresses: never this computer, its
    /// loopback or the networks around it (local networks, containers, the devices of the VPN). The name is resolved
    /// here and the checked address is the one used, also through SOCKS, so that it cannot resolve again elsewhere.
    fn connect(&self, session: &Session, host: &str, port: u16, remote: bool) -> Result<TcpStream, Failure> {
        let table = self.gate.table();
        if let Some(socks) = session.socks.filter(|_| !remote) {
            return through_socks(socks, host, port).map_err(at("upstream_connect"));
        }
        // The first question to a DNS server is lost easily.
        let mut found = (host, port).to_socket_addrs();
        if found.is_err() {
            found = (host, port).to_socket_addrs();
        }
        let mut addresses: Vec<SocketAddr> = found.map_err(at("dns"))?.collect();
        addresses.sort_by_key(SocketAddr::is_ipv6);
        addresses.dedup();
        if remote && addresses.iter().any(|address| table.is_own(address.ip()) || !is_public(address.ip())) {
            return Err(failed("refused", "browsers of other computers reach only public addresses through the proxy"));
        }
        let mut last = failed("dns", "no address");
        for address in addresses.into_iter().take(4) {
            if table.is_own(address.ip()) && address.port() == self.address.port() {
                return Err(failed("upstream_connect", "the proxy cannot connect to itself"));
            }
            let connected = match session.socks {
                Some(socks) => through_socks(socks, &address.ip().to_string(), port),
                None => TcpStream::connect_timeout(&address, CONNECT_TIMEOUT),
            };
            match connected {
                Ok(socket) => return Ok(socket),
                Err(error) => last = at("upstream_connect")(error),
            }
        }
        Err(last)
    }

    fn serve(&self, mut client: TcpStream) {
        let _ = client.set_write_timeout(Some(PATIENCE));
        let Ok(head) = take_head(&mut client) else { return };
        let session = self.current();
        let remote = client.peer_addr().map_or(true, |peer| !self.gate.is_local(peer));
        let result = parse_head(&head[..head.len() - 4]).map_err(String::from).and_then(|(line, headers)| {
            let mut words = line.split(' ');
            match (words.next(), words.next(), words.next(), words.next()) {
                (Some("CONNECT"), Some(target), Some(_), None) => self.tunnel(&session, &mut client, target, &headers, remote),
                (Some(method), Some(url), Some("HTTP/1.1" | "HTTP/1.0"), None) => self.forward(&session, &mut client, (method, url), &headers, remote),
                _ => Err("Invalid HTTP request.".into()),
            }
        });
        if let Err(reason) = result {
            respond(&mut client, "400 Bad Request", &reason);
        }
    }

    /// Records and answers a connection that could not be opened.
    fn refuse(&self, client: &mut TcpStream, mut exchange: Exchange, failure: &Failure) {
        describe(&mut exchange.facts, failure);
        exchange.facts.set("status", 502);
        let note = text(&exchange.facts, "note").to_string();
        self.captures.add(exchange.finish(""));
        respond(client, "502 Bad Gateway", &note);
    }

    fn tunnel(&self, session: &Session, client: &mut TcpStream, target: &str, headers: &Headers, remote: bool) -> Res<()> {
        let (host, port) = split_endpoint(target).ok_or("CONNECT needs host:port.")?;
        let host = host.to_ascii_lowercase();
        let url = format!("https://{}", authority(&host, port, 443));
        let server = match self.connect(session, &host, port, remote) {
            Ok(server) => Cell::new(Some(server)),
            Err(failure) => {
                let mut exchange = Exchange::new("CONNECT", &url, "", 0);
                exchange.request_headers = redacted(headers);
                self.refuse(client, exchange, &failure);
                return Ok(());
            }
        };
        let _ = client.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n");
        let Ok(browser) = client.try_clone() else { return Ok(()) };
        let connect = || server.take().map_or_else(|| self.connect(session, &host, port, remote), Ok);
        let mut row = session.inspector.serve(browser, &host, port, &connect);
        // What was decrypted is already there as requests.
        if !text(&row.facts, "mode").contains("decrypted") {
            row.facts.set("method", "CONNECT").set("url", url).set("status", 200);
            row.request.data.clear();
            row.response.data.clear();
            self.captures.add(row);
        }
        Ok(())
    }

    fn send_cached(&self, client: &mut TcpStream, url: &str, headers: &Headers, entry: &Entry, how: &str) {
        let mut head = format!("HTTP/1.1 {} Cached\r\n", entry.status);
        for (name, value) in onward(&entry.headers, &["content-length", "transfer-encoding", "age"]) {
            head += &format!("{name}: {value}\r\n");
        }
        head += &format!("Content-Length: {}\r\nAge: {}\r\nX-Vpn4Hound-Cache: {how}\r\nConnection: close\r\n\r\n", entry.body.len(), entry.age());
        let _ = client.write_all(head.as_bytes()).and_then(|()| client.write_all(&entry.body));
        let mut exchange = Exchange::new("GET", url, &format!("HTTP cache {}", how.to_lowercase()), self.current().inspector.limit);
        exchange.facts.set("status", entry.status);
        exchange.request_headers = redacted(headers);
        exchange.response_headers = redacted(&entry.headers);
        exchange.response.feed(&entry.body);
        self.captures.add(exchange.finish(""));
    }

    fn forward(&self, session: &Session, client: &mut TcpStream, (method, url): (&str, &str), headers: &Headers, remote: bool) -> Res<()> {
        let (false, host, port, path) = split_url(url)? else { return Err("Use CONNECT for HTTPS.".into()) };
        let site = authority(&host, port, 80);
        let url = format!("http://{site}{path}");
        // The cache holds pages that browsers of this computer saw, some of them of this computer itself.
        let is_cacheable = is_cacheable(method, headers) && !remote;
        let mut kept = if is_cacheable { self.cache.get(&url, headers) } else { None };
        if let Some(entry) = kept.take_if(|entry| entry.is_fresh()) {
            self.send_cached(client, &url, headers, &entry, "HIT");
            return Ok(());
        }
        let mut server = match self.connect(session, &host, port, remote) {
            Ok(server) => server,
            Err(failure) => {
                match kept.filter(|entry| unix_now() < entry.stale_until) {
                    Some(entry) => self.send_cached(client, &url, headers, &entry, "STALE-IF-ERROR"),
                    None => {
                        let mut exchange = Exchange::new(method, &url, "", 0);
                        exchange.request_headers = redacted(headers);
                        self.refuse(client, exchange, &failure);
                    }
                }
                return Ok(());
            }
        };
        // Only the head changes; the body and the answer pass as they are. One request per connection.
        let is_websocket = header(headers, "upgrade").eq_ignore_ascii_case("websocket");
        let mut head = format!("{method} {path} HTTP/1.1\r\nHost: {site}\r\nConnection: {}\r\n", if is_websocket { "Upgrade" } else { "close" });
        for (name, value) in onward(headers, &["host", "upgrade"]) {
            head += &format!("{name}: {value}\r\n");
        }
        if is_websocket {
            head += "Upgrade: websocket\r\n";
        }
        for (name, source) in [("If-None-Match", "etag"), ("If-Modified-Since", "last-modified")] {
            if let Some(value) = kept.as_ref().map(|entry| header(&entry.headers, source)).filter(|value| !value.is_empty()) {
                head += &format!("{name}: {value}\r\n");
            }
        }
        head += "\r\n";
        let (limit, captures) = (session.inspector.limit, self.captures.clone());
        let keep = is_cacheable.then(|| (self.cache.clone(), url.clone()));
        let emit = move |mut exchange: Exchange| {
            let is_complete = exchange.response.total == exchange.response.data.len() as u64 && text(&exchange.facts, "note").is_empty();
            if let Some((cache, url)) = keep.as_ref().filter(|_| is_complete) {
                let status = exchange.facts.get("status").and_then(Json::as_i64).unwrap_or(0);
                cache.put(url, status, &exchange.request_headers, &exchange.response_headers, &exchange.response.data);
            }
            exchange.request.data.truncate(limit);
            exchange.response.data.truncate(limit);
            captures.add(exchange);
        };
        let mut observer = Observer::new(Box::new(emit), &site, false, false, if is_cacheable { limit.max(OBJECT_LIMIT) } else { limit });
        observer.feed(true, head.as_bytes());
        if let Err(error) = server.write_all(head.as_bytes()) {
            respond(client, "502 Bad Gateway", &format!("The destination hung up: {error}"));
        } else if let Some(entry) = kept {
            // The answer to a check may be "not modified", which the browser did not ask for.
            let Ok(answer) = take_head(&mut server) else {
                respond(client, "502 Bad Gateway", "The destination did not answer.");
                observer.close();
                return Ok(());
            };
            let (line, news) = parse_head(&answer[..answer.len() - 4])?;
            if line.split(' ').nth(1) == Some("304") {
                let entry = self.cache.renew(&url, &entry, headers, &news);
                self.send_cached(client, &url, headers, &entry, "REVALIDATED");
                return Ok(());
            }
            observer.feed(false, &answer);
            let _ = client.write_all(&answer);
        }
        if let Ok(browser) = client.try_clone() {
            let _ = relay(Stream::Plain(browser), Stream::Plain(server), session.inspector.idle, |from_client, data| {
            observer.feed(from_client, data);
            true
        });
        }
        observer.close();
        Ok(())
    }

    /// Gets a page through the proxy itself, so that it is captured like the pages of a browser.
    pub fn fetch(&self, url: &str) -> Res<Json> {
        let (is_tls, host, port, path) = split_url(url)?;
        let explain = |e: &dyn std::fmt::Display| format!("The page could not be fetched: {e}. Its record in Proxy HTTP may say more.");
        let mut socket = TcpStream::connect_timeout(&self.local().into(), CONNECT_TIMEOUT).map_err(|e| explain(&e))?;
        socket.set_read_timeout(Some(PATIENCE)).map_err(|e| explain(&e))?;
        let site = authority(&host, port, if is_tls { 443 } else { 80 });
        let mut stream = if is_tls {
            let target = authority(&host, port, 0);
            socket.write_all(format!("CONNECT {target} HTTP/1.1\r\nHost: {target}\r\n\r\n").as_bytes()).map_err(|e| explain(&e))?;
            let answer = take_head(&mut socket).map_err(|e| explain(&e))?;
            if !answer.starts_with(b"HTTP/1.1 200") {
                return Err(explain(&"the destination could not be reached"));
            }
            let trust = Some(self.current().inspector.trust.clone());
            let config = TlsClientConfig { trust, ..TlsClientConfig::default() }.alpn(&["http/1.1"]);
            Stream::Tls(Box::new(tls::connect(socket, &host, config).map_err(|e| explain(&e))?))
        } else {
            Stream::Plain(socket)
        };
        let target = if is_tls { path } else { format!("http://{site}{path}") };
        stream.write_all(format!("GET {target} HTTP/1.1\r\nHost: {site}\r\nConnection: close\r\n\r\n").as_bytes()).map_err(|e| explain(&e))?;
        let (mut answer, mut buffer) = (Vec::new(), vec![0; 32 * 1024]);
        while answer.len() <= SAMPLE {
            match stream.read(&mut buffer) {
                Ok(0) => break,
                Ok(size) => answer.extend_from_slice(&buffer[..size]),
                Err(error) if answer.is_empty() || is_timeout(&error) => return Err(explain(&error)),
                Err(_) => break,
            }
        }
        stream.close();
        let status = answer.strip_prefix(b"HTTP/1.").and_then(|rest| std::str::from_utf8(rest.get(2..5)?).ok()?.parse::<i64>().ok());
        let status = status.ok_or_else(|| explain(&"the answer is not HTTP"))?;
        Ok(obj! { "status" => status, "sampleLimit" => SAMPLE as i64, "sampleTruncated" => answer.len() > SAMPLE })
    }
}

/// Only the loopback may offer the panel, the proxy or an external SOCKS server.
pub fn loopback(text: &str) -> Res<std::net::Ipv4Addr> {
    match text.parse::<IpAddr>() {
        Ok(IpAddr::V4(address)) if address.is_loopback() => Ok(address),
        _ => Err("The panel and its proxy only use IPv4 loopback addresses such as 127.0.0.1.".into()),
    }
}

pub fn socks_address(text: &str) -> Res<SocketAddrV4> {
    let address: Option<SocketAddrV4> = text.parse().ok();
    address.filter(|address| address.ip().is_loopback() && address.port() != 0).ok_or_else(|| "Use a loopback SOCKS address, e.g. 127.0.0.1:49152.".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::{flag, int};
    use crate::mitm::ca;
    use crate::testkit::Sandbox;
    use wsbuilder::pki::{CertificateAuthority, IssueOptions};

    /// A site that answers `serve(request)` on each connection, with TLS if it gets an authority.
    fn site(authority: Option<&CertificateAuthority>, serve: impl Fn(&str) -> String + Send + 'static) -> u16 {
        let config = authority.map(|authority| {
            let options = IssueOptions { ip_addresses: vec!["127.0.0.1".parse().unwrap()], ..IssueOptions::default() };
            Arc::new(authority.issue_with("127.0.0.1", &options).unwrap().server_config(&["http/1.1".into()], None))
        });
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for socket in listener.incoming().flatten() {
                let mut stream = match &config {
                    Some(config) => match tls::accept(socket, config.clone()) {
                        Ok(stream) => Stream::Tls(Box::new(stream)),
                        Err(_) => continue,
                    },
                    None => Stream::Plain(socket),
                };
                let mut buffer = vec![0; 65536];
                let size = stream.read(&mut buffer).unwrap_or(0);
                let _ = stream.write_all(serve(&String::from_utf8_lossy(&buffer[..size])).as_bytes());
                stream.end();
            }
        });
        port
    }

    struct Bench {
        proxy: Arc<BrowserProxy>,
        stop: Arc<AtomicBool>,
        _sandbox: Sandbox,
    }

    impl Drop for Bench {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::Relaxed);
        }
    }

    fn settings(all: bool, trust: CertificateTrust) -> Settings {
        Settings { scope: Scope { all, ..Scope::default() }, trust, limit: 100, socks: None, interfaces: Choice::All }
    }

    fn bench(settings: Settings) -> Bench {
        let sandbox = Sandbox::new();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let SocketAddr::V4(address) = listener.local_addr().unwrap() else { unreachable!() };
        let ca = Arc::new(Ca::open(&ca::dir()).unwrap());
        let proxy = BrowserProxy::new(address, ca, Arc::new(Captures::new(50)), settings);
        let stop = Arc::new(AtomicBool::new(false));
        let (served, stopped) = (proxy.clone(), stop.clone());
        std::thread::spawn(move || served.run(&listener, &stopped));
        Bench { proxy, stop, _sandbox: sandbox }
    }

    fn ask(bench: &Bench, request: &str) -> String {
        let mut socket = TcpStream::connect(bench.proxy.address).unwrap();
        socket.write_all(request.as_bytes()).unwrap();
        let mut answer = String::new();
        let _ = socket.read_to_string(&mut answer);
        answer
    }

    /// Rows arrive just after the browser has its answer.
    fn rows(bench: &Bench, count: usize) -> Vec<Json> {
        let end = Instant::now() + Duration::from_secs(5);
        while bench.proxy.captures.list("").len() < count && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(5));
        }
        bench.proxy.captures.export()
    }

    fn body(row: &Json, side: &str) -> String {
        text(row.get(side).unwrap(), "text").into()
    }

    #[test]
    fn plain_http_passes_and_is_captured() {
        let bench = bench(settings(false, CertificateTrust::default()));
        let port = site(None, |request| {
            assert!(request.starts_with("POST /a?b=1 HTTP/1.1\r\n") && !request.contains("Proxy-") && !request.contains("X-Hop") && request.contains("Cookie: secret"), "{request}");
            format!("HTTP/1.1 201 Made\r\nContent-Length: 200\r\n\r\n{}", "x".repeat(200))
        });
        let answer = ask(&bench, &format!("POST http://127.0.0.1:{port}/a?b=1#top HTTP/1.1\r\nHost: other\r\nProxy-Connection: keep-alive\r\nConnection: X-Hop\r\nX-Hop: 1\r\nCookie: secret\r\nTransfer-Encoding: chunked\r\n\r\n3\r\nabc\r\n0\r\n\r\n"));
        assert!(answer.starts_with("HTTP/1.1 201") && answer.ends_with(&"x".repeat(200)));
        let row = &rows(&bench, 1)[0];
        assert_eq!((text(row, "url"), int(row, "status", 0)), (format!("http://127.0.0.1:{port}/a?b=1").as_str(), 201));
        assert_eq!((body(row, "requestBody"), body(row, "responseBody").len()), ("abc".into(), 100));
        assert!(!row.dump().contains("secret"));
    }

    #[test]
    fn browsers_of_other_computers_do_not_reach_this_one() {
        let bench = bench(settings(false, CertificateTrust::default()));
        let port = site(None, |_| "HTTP/1.1 204 No Content\r\n\r\n".into());
        let session = bench.proxy.current();
        let connect = |host: &str, remote: bool| bench.proxy.connect(&session, host, port, remote).is_ok();
        assert!(connect("127.0.0.1", false) && connect("localhost", false), "this computer may test its own sites");
        let own = crate::web::gate::Table::read().addresses.iter().map(|address| address.ip.to_string()).collect::<Vec<_>>();
        for host in own.iter().map(String::as_str).chain(["127.0.0.1", "localhost", "localhost.", "[::1]", "::1", "0.0.0.0", "10.77.0.2", "192.168.1.1", "172.17.0.2", "169.254.169.254", "100.64.0.1", "::ffff:10.0.0.1", "fd00::1"]) {
            assert!(!connect(host, true), "{host}");
            if host.parse::<IpAddr>().is_ok() {
                let stage = bench.proxy.connect(&session, host, port, true).err().map(|failure| failure.stage);
                assert_eq!(stage, Some("refused"), "{host}: refused before any connection");
            }
        }
        // Through SOCKS too: the name is checked here, never sent as it is.
        bench.proxy.configure(Settings { socks: Some("127.0.0.1:9".parse().unwrap()), ..settings(false, CertificateTrust::default()) });
        let through = bench.proxy.current();
        assert_eq!(bench.proxy.connect(&through, "127.0.0.1", port, true).err().map(|failure| failure.stage), Some("refused"));
        let itself = bench.proxy.connect(&session, "127.0.0.1", bench.proxy.address.port(), false);
        assert!(itself.is_err(), "the proxy never connects to itself");
        assert_eq!(bench.proxy.local(), bench.proxy.address);
        bench.proxy.configure(Settings { interfaces: Choice::Only(vec![]), ..settings(false, CertificateTrust::default()) });
        assert!(!bench.proxy.gate.allows("203.0.113.9:1".parse().unwrap()));
        assert!(ask(&bench, &format!("GET http://127.0.0.1:{port}/ HTTP/1.1\r\nHost: x\r\n\r\n")).starts_with("HTTP/1.1 204"), "this computer always may");
    }

    #[test]
    fn https_opens_only_in_scope() {
        let authority = CertificateAuthority::create("Site").unwrap();
        let port = site(Some(&authority), |_| "HTTP/1.1 200 OK\r\nContent-Length: 6\r\n\r\nhidden".into());
        let url = format!("https://127.0.0.1:{port}/page");
        let open = bench(settings(true, authority.trust().clone()));
        assert_eq!(int(&open.proxy.fetch(&url).unwrap(), "status", 0), 200);
        let row = &rows(&open, 1)[0];
        assert_eq!((text(row, "url"), body(row, "responseBody"), text(row, "mode")), (url.as_str(), "hidden".into(), "HTTPS decrypted"));
        open.proxy.captures.clear();
        open.proxy.configure(settings(false, authority.trust().clone()));
        assert_eq!(int(&open.proxy.fetch(&url).unwrap(), "status", 0), 200);
        let row = &rows(&open, 1)[0];
        assert_eq!((text(row, "method"), text(row, "url")), ("CONNECT", url.trim_end_matches("/page")));
        assert!(text(row, "mode").contains("passthrough") && !row.dump().contains("hidden"));
        // An untrusted certificate is never accepted.
        open.proxy.configure(settings(true, CertificateTrust::default()));
        assert!(open.proxy.fetch(&url).is_err());
    }

    #[test]
    fn answers_are_cached_and_checked() {
        let bench = bench(settings(false, CertificateTrust::default()));
        let port = site(None, |request| match request {
            _ if request.contains("If-None-Match: \"1\"") => "HTTP/1.1 304 Same\r\nCache-Control: max-age=60\r\n\r\n".into(),
            _ if request.contains("/fresh") => "HTTP/1.1 200 OK\r\nCache-Control: max-age=60\r\nTransfer-Encoding: chunked\r\n\r\n4\r\npage\r\n0\r\n\r\n".into(),
            _ => "HTTP/1.1 200 OK\r\nCache-Control: no-cache, stale-if-error=60\r\nETag: \"1\"\r\nContent-Length: 4\r\n\r\npage".into(),
        });
        for (path, how) in [("fresh", "HIT"), ("checked", "REVALIDATED")] {
            let request = format!("GET http://127.0.0.1:{port}/{path} HTTP/1.1\r\n\r\n");
            let seen = bench.proxy.captures.list("").len();
            assert!(!ask(&bench, &request).contains("X-Vpn4Hound-Cache"));
            rows(&bench, seen + 1);
            let again = ask(&bench, &request);
            assert!(again.contains(&format!("X-Vpn4Hound-Cache: {how}\r\n")) && again.ends_with("\r\n\r\npage"), "{again}");
        }
        // A cache of the operator keeps what the site leaves open, also for pages that the panel fetches ahead.
        let silent = site(None, |_| "HTTP/1.1 200 OK\r\nContent-Length: 4\r\n\r\npage".into());
        let plan = r#"{"rules": [{"name": "own", "host": "127.0.0.1", "action": "keep", "ttl": 60}]}"#;
        bench.proxy.cache.configure(crate::web::cache::Plan::compile(&Json::parse(plan).unwrap()).unwrap());
        let seen = bench.proxy.captures.list("").len();
        bench.proxy.fetch(&format!("http://127.0.0.1:{silent}/own")).unwrap();
        rows(&bench, seen + 1);
        assert!(ask(&bench, &format!("GET http://127.0.0.1:{silent}/own HTTP/1.1\r\n\r\n")).contains("X-Vpn4Hound-Cache: HIT"));
    }

    #[test]
    fn failures_have_a_reason_and_bad_requests_are_refused() {
        let bench = bench(settings(true, CertificateTrust::default()));
        let itself = bench.proxy.address;
        for request in ["CONNECT 127.0.0.1:1 HTTP/1.1\r\n\r\n".to_string(), "GET http://127.0.0.1:1/ HTTP/1.1\r\n\r\n".into(), format!("GET http://{itself}/ HTTP/1.1\r\n\r\n")] {
            assert!(ask(&bench, &request).starts_with("HTTP/1.1 502"), "{request}");
        }
        assert!(rows(&bench, 3).iter().all(|row| text(row, "errorStage") == "upstream_connect" && int(row, "status", 0) == 502));
        for request in ["GET / HTTP/1.1\r\n\r\n", "GET https://a/ HTTP/1.1\r\n\r\n", "GET http://u:p@a/ HTTP/1.1\r\n\r\n", "CONNECT a HTTP/1.1\r\n\r\n", "x\r\n\r\n"] {
            assert!(ask(&bench, request).starts_with("HTTP/1.1 400"), "{request}");
        }
        assert!(bench.proxy.fetch("ftp://x/").is_err() && bench.proxy.fetch("http://a/ b").is_err());
        assert!(loopback("0.0.0.0").is_err() && loopback("::1").is_err() && loopback("127.0.0.2").is_ok());
        assert!(socks_address("10.0.0.1:1080").is_err() && socks_address("127.0.0.1:0").is_err());
    }

    #[test]
    fn socks_gets_the_name_and_never_falls_back() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let SocketAddr::V4(socks) = listener.local_addr().unwrap() else { unreachable!() };
        std::thread::spawn(move || {
            for (turn, socket) in listener.incoming().flatten().enumerate() {
                let mut socket = socket;
                read_exact::<3>(&mut socket).unwrap();
                socket.write_all(&[5, 0]).unwrap();
                assert_eq!(&read_exact::<21>(&mut socket).unwrap(), b"\x05\x01\x00\x03\x0ename.invalid.x\x00P");
                if turn == 0 {
                    socket.write_all(b"\x05\0\0\x03\x02ab\0\0HTTP/1.1 204 No\r\n\r\n").unwrap();
                    take_head(&mut socket).unwrap();
                } else {
                    socket.write_all(&[5, 5, 0, 1]).unwrap();
                }
            }
        });
        let bench = bench(Settings { socks: Some(socks), ..settings(false, CertificateTrust::default()) });
        let ask = || ask(&bench, "GET http://name.invalid.x/ HTTP/1.1\r\n\r\n");
        assert!(ask().starts_with("HTTP/1.1 204"));
        assert!(ask().starts_with("HTTP/1.1 502"));
    }

    #[test]
    fn long_pages_are_sampled() {
        let bench = bench(settings(false, CertificateTrust::default()));
        let port = site(None, |_| format!("HTTP/1.1 200 OK\r\n\r\n{}", "x".repeat(2 * SAMPLE)));
        assert!(flag(&bench.proxy.fetch(&format!("http://127.0.0.1:{port}")).unwrap(), "sampleTruncated"));
    }
}

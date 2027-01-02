//! Decides what to do with each connection of a VPN client: read it, or pass it on encrypted.

use std::io;
use std::net::{SocketAddrV4, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use wsbuilder::tls::{self, TlsClientConfig, TlsError};
use wsbuilder::x509::CertificateTrust;
use wsbuilder::{obj, Json};

use crate::bounded::Bounded;
use crate::events::{emit, Level};
use crate::files::{int, text};
use crate::mitm::ca::Ca;
use crate::mitm::exchange::Exchange;
use crate::mitm::observe::Observer;
use crate::mitm::relay::{is_timeout, relay, Stream};
use crate::policy::judge::{Asker, Judge};
use crate::tls_hello::{self, Hello, Peek};

/// Direction changes kept per encrypted connection.
const MAX_TURNS: usize = 512;
/// How long a server that could not be read goes straight through.
const REMEMBER: Duration = Duration::from_secs(600);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

/// True if `host` is one of `domains` or below it.
pub fn matches(host: &str, domains: &[String]) -> bool {
    domains.iter().any(|domain| host.strip_suffix(domain.as_str()).is_some_and(|rest| rest.is_empty() || rest.ends_with('.')))
}

/// Which names are decrypted.
#[derive(Clone, Default)]
pub struct Scope {
    pub all: bool,
    pub domains: Vec<String>,
    /// Never decrypted, whatever the rest says.
    pub bypass: Vec<String>,
}

impl Scope {
    /// Why a connection to `host` stays encrypted, or `None` to decrypt it.
    fn keeps_closed(&self, host: &str) -> Option<&'static str> {
        if matches(host, &self.bypass) {
            Some("never-decrypt list")
        } else if !self.all && !matches(host, &self.domains) {
            Some("outside domain scope")
        } else {
            None
        }
    }
}

/// Where a connection failed.
#[derive(Debug)]
pub struct Failure {
    pub stage: &'static str,
    pub error: io::Error,
}

pub(crate) fn at(stage: &'static str) -> impl Fn(io::Error) -> Failure {
    move |error| Failure { stage, error }
}

/// Adds what the panel shows about a failure.
pub fn describe(facts: &mut Json, failure: &Failure) {
    let note = match failure.stage {
        "dns" => "The server could not resolve the name. Check its network and DNS.",
        "upstream_connect" => "The destination could not be reached. Check the uplink, DNS, firewall and whether the destination is up.",
        "upstream_tls" => "TLS with the destination failed. Check its certificate and protocol support. No insecure retry was attempted.",
        "refused" => "Browsers of other computers reach only public addresses through the proxy: not this computer, its loopback or local networks.",
        "policy" => "A rule refused a request of this connection, or one that could not be read while rules about addresses are active.",
        "client_tls" => "The client refused the certificate. Check that it trusts the CA; apps that pin certificates belong in the never-decrypt list.",
        _ => "The connection broke while it was in use.",
    };
    facts
        .set("error", format!("{:?}", failure.error.kind()))
        .set("errorStage", failure.stage)
        .set("errorNumber", failure.error.raw_os_error().map(i64::from))
        .set("mode", format!("Connection failed: {}", failure.stage))
        .set("note", note);
}

/// Waits for the first message of a client without consuming it. `None` when it is not TLS or the client is silent.
pub fn peek_hello(socket: &TcpStream, patience: Duration) -> io::Result<Option<Hello>> {
    let end = Instant::now() + patience;
    let mut buffer = vec![0u8; 70 * 1024];
    let mut size = 0;
    loop {
        let left = end.saturating_duration_since(Instant::now());
        if left.is_zero() {
            // Something that started like TLS but never went on.
            return if size > 0 { Err(io::ErrorKind::TimedOut.into()) } else { Ok(None) };
        }
        socket.set_read_timeout(Some(left))?;
        size = match socket.peek(&mut buffer) {
            Ok(0) => return Ok(None),
            Ok(size) => size,
            Err(error) if is_timeout(&error) || error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        match tls_hello::read(&buffer[..size]) {
            Peek::Complete(hello) => return Ok(Some(*hello)),
            Peek::Other => return Ok(None),
            Peek::Partial => std::thread::sleep(Duration::from_millis(5)),
        }
    }
}

pub type Report = Arc<dyn Fn(Exchange) + Send + Sync>;
type Skipped = Bounded<(String, u16), (Instant, &'static str)>;

/// Shared by the transparent proxy and the browser proxy of the panel.
pub struct Inspector {
    pub ca: Arc<Ca>,
    pub trust: Arc<CertificateTrust>,
    pub scope: Scope,
    /// Bytes kept of each message; 0 keeps only sizes.
    pub limit: usize,
    pub idle: Duration,
    pub report: Report,
    /// Applies the rules to each request.
    pub judge: Option<Arc<Judge>>,
    skipped: Mutex<Skipped>,
}

/// Result of the TLS handshake with the destination.
enum Upstream {
    Open(Box<tls::TlsStream>),
    /// It cannot be read, but the client can still talk to it directly.
    Unreadable(&'static str),
}

fn upstream(socket: TcpStream, name: &str, config: TlsClientConfig) -> io::Result<Upstream> {
    let reason = match tls::connect(socket, name, config) {
        Ok(stream) => return Ok(Upstream::Open(Box::new(stream))),
        Err(TlsError::Io(error)) if is_timeout(&error) => return Err(error),
        // Servers without TLS 1.3 answer in different ways, some just hang up.
        Err(TlsError::Alert { alert: tls::ALERT_PROTOCOL_VERSION | tls::ALERT_ILLEGAL_PARAMETER, .. } | TlsError::Io(_))
        | Err(TlsError::PeerAlert(tls::ALERT_PROTOCOL_VERSION | tls::ALERT_HANDSHAKE_FAILURE)) => "server without TLS 1.3",
        Err(TlsError::Alert { alert: tls::ALERT_BAD_CERTIFICATE..=tls::ALERT_UNKNOWN_CA, .. }) => "server certificate not trusted",
        Err(_) => "TLS not compatible with the server",
    };
    Ok(Upstream::Unreadable(reason))
}

impl Inspector {
    pub fn new(ca: Arc<Ca>, trust: Arc<CertificateTrust>, scope: Scope, limit: usize, report: Report) -> Inspector {
        Inspector { ca, trust, scope, limit, idle: Duration::from_secs(120), report, judge: None, skipped: Mutex::new(Bounded::new(1024)) }
    }

    /// Serves one client connection to `port` of `host` (a name, or an address when the client gave none).
    /// `connect` opens a connection to the destination and may run twice. The result describes the connection.
    pub fn serve(&self, client: TcpStream, host: &str, port: u16, connect: &dyn Fn() -> Result<TcpStream, Failure>) -> Exchange {
        let mut exchange = Exchange::new("TCP", &format!("tcp://{host}:{port}"), "TCP raw; application encryption possible", self.limit);
        if let Ok(peer) = client.peer_addr() {
            exchange.facts.set("client", peer.ip().to_string()).set("address", host).set("port", i64::from(port));
        }
        let _ = client.set_write_timeout(Some(self.idle));
        let result = match peek_hello(&client, Duration::from_millis(500).min(self.idle)) {
            Ok(Some(hello)) => self.tls(client, &hello, host, port, connect, &mut exchange),
            Ok(None) => self.plain(client, &format!("{host}:{port}"), connect, &mut exchange),
            Err(error) => Err(at("client_hello")(error)),
        };
        if let Err(failure) = result {
            if failure.stage == "relay" && failure.error.kind() == io::ErrorKind::TimedOut {
                exchange.facts.set("closeReason", "idle timeout");
            } else {
                describe(&mut exchange.facts, &failure);
            }
        }
        exchange.finish("")
    }

    /// Not TLS: relays it, and reports its HTTP if it has any.
    fn plain(&self, client: TcpStream, host: &str, connect: &dyn Fn() -> Result<TcpStream, Failure>, exchange: &mut Exchange) -> Result<(), Failure> {
        let server = connect()?;
        self.observed(Stream::Plain(client), Stream::Plain(server), (host, false, false), exchange).map(drop)
    }

    fn tls(
        &self, client: TcpStream, hello: &Hello, address: &str, port: u16, connect: &dyn Fn() -> Result<TcpStream, Failure>, exchange: &mut Exchange,
    ) -> Result<(), Failure> {
        let host = if hello.server_name.is_empty() { address } else { hello.server_name.as_str() };
        exchange.facts.set("sni", hello.server_name.as_str());
        let key = (host.to_string(), port);
        let skipped = || self.skipped.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let known = skipped().get(&key).filter(|(time, _)| time.elapsed() < REMEMBER).map(|(_, reason)| *reason);
        let mut closed = self.scope.keeps_closed(host).or(known);
        if closed.is_none() && hello.version() < 0x0304 {
            closed = Some("client without TLS 1.3");
        }
        if closed.is_none() {
            let server = connect()?;
            let timeout = Some(CONNECT_TIMEOUT);
            server.set_read_timeout(timeout).and_then(|()| server.set_write_timeout(timeout)).map_err(at("upstream_tls"))?;
            let offers: Vec<&str> = hello.alpn.iter().map(String::as_str).filter(|name| name.bytes().all(|b| b.is_ascii_graphic())).collect();
            let config = TlsClientConfig { trust: Some(self.trust.clone()), ..TlsClientConfig::default() }.alpn(&offers);
            match upstream(server, host, config).map_err(at("upstream_tls"))? {
                Upstream::Open(server) => return self.decrypt(client, *server, host, port, exchange),
                Upstream::Unreadable(reason) => {
                    skipped().insert(key, (Instant::now(), reason));
                    closed = Some(reason);
                }
            }
        }
        exchange.facts.set("mode", format!("TLS encrypted passthrough ({})", closed.unwrap_or("not readable")));
        let server = connect()?;
        let seen = |from_client: bool, data: &[u8]| {
            exchange.body(from_client).feed(data);
            let changes = exchange.turns.len();
            match exchange.turns.last_mut() {
                Some((side, bytes)) if *side == from_client => *bytes += data.len() as u64,
                _ if changes < MAX_TURNS => exchange.turns.push((from_client, data.len() as u64)),
                _ => {}
            }
            true
        };
        relay(Stream::Plain(client), Stream::Plain(server), self.idle, seen).map_err(at("relay"))
    }

    fn decrypt(&self, client: TcpStream, server: tls::TlsStream, host: &str, port: u16, exchange: &mut Exchange) -> Result<(), Failure> {
        let alpn = server.info().alpn.clone();
        let config = self.ca.server_config(host, alpn.as_deref()).map_err(|e| at("client_tls")(io::Error::other(e)))?;
        client.set_read_timeout(Some(CONNECT_TIMEOUT)).map_err(at("client_tls"))?;
        let client = tls::accept(client, config).map_err(|error| at("client_tls")(error.into()))?;
        exchange
            .facts
            .set("mode", "TLS decrypted; inner application encryption possible")
            .set("url", format!("tls://{host}:{port}"))
            .set("alpn", alpn.as_deref());
        let is_http2 = alpn.as_deref() == Some("h2");
        let authority = if port == 443 { host.to_string() } else { format!("{host}:{port}") };
        self.observed(Stream::Tls(Box::new(client)), Stream::Tls(Box::new(server)), (&authority, true, is_http2), exchange)
    }

    /// Relays readable bytes. `about` is the host, whether it was inside TLS, and whether it is HTTP/2.
    fn observed(&self, client: Stream, server: Stream, about: (&str, bool, bool), exchange: &mut Exchange) -> Result<(), Failure> {
        let (report, peer) = (self.report.clone(), text(&exchange.facts, "client").to_string());
        let send = move |mut row: Exchange| {
            row.facts.set("client", peer.as_str());
            report(row);
        };
        let mut observer = Observer::new(Box::new(send), about.0, about.1, about.2, self.limit);
        let asker = |client| Asker { client, far: text(&exchange.facts, "address").parse().ok(), port: int(&exchange.facts, "port", 0) as u16 };
        if let (Some(judge), Some(asker)) = (self.judge.clone(), text(&exchange.facts, "client").parse().ok().map(asker)) {
            let must_read = judge.must_read();
            observer = observer.judged(Box::new(move |method, url| judge.allows(asker, method, url)), must_read);
        }
        let result = relay(client, server, self.idle, |from_client, data| {
            exchange.body(from_client).feed(data);
            observer.feed(from_client, data);
            !observer.is_refused
        });
        observer.close();
        if let Some(reason) = observer.error {
            exchange.facts.set("note", format!("The decoder stopped ({reason}); the bytes went on unchanged."));
        }
        result.map_err(at(if observer.is_refused { "policy" } else { "relay" }))
    }
}

/// Opens a connection to an IPv4 address.
pub fn dial(address: SocketAddrV4) -> Result<TcpStream, Failure> {
    TcpStream::connect_timeout(&address.into(), CONNECT_TIMEOUT).map_err(at("upstream_connect"))
}

/// Records the end of a connection in the operational log, without its address.
pub fn log(row: &Json, port: u16) {
    let level = if text(row, "error").is_empty() { Level::Info } else { Level::Warning };
    let mut fields = obj! { "port" => i64::from(port) };
    for (name, field) in [("mode", "mode"), ("errorType", "error"), ("errorStage", "errorStage"), ("errorNumber", "errorNumber"), ("upBytes", "upBytes"), ("downBytes", "downBytes")] {
        if let Some(value) = row.get(field).filter(|value| !value.is_null()) {
            fields.set(name, value.clone());
        }
    }
    emit("mitm", level, "connection.completed", fields);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::int;
    use crate::mitm::ca;
    use crate::mitm::relay::tests::pair;
    use crate::testkit::Sandbox;
    use std::io::{Read, Write};
    use std::net::{Shutdown, TcpListener};
    use wsbuilder::pki::{CertificateAuthority, IssueOptions};

    /// An HTTPS site with its own authority; answers each connection with one response.
    struct Site {
        port: u16,
        authority: CertificateAuthority,
    }

    fn site(plain: bool) -> Site {
        let authority = CertificateAuthority::create("Site CA").unwrap();
        let options = IssueOptions { dns_names: vec!["shop.example".into()], ..IssueOptions::default() };
        let config = Arc::new(authority.issue_with("shop.example", &options).unwrap().server_config(&["http/1.1".into()], None));
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for socket in listener.incoming() {
                let (config, socket) = (config.clone(), socket.unwrap());
                std::thread::spawn(move || {
                    let mut stream = if plain { Stream::Plain(socket) } else {
                        let Ok(stream) = tls::accept(socket, config) else { return };
                        Stream::Tls(Box::new(stream))
                    };
                    let mut buffer = [0; 1000];
                    if stream.read(&mut buffer).unwrap_or(0) > 0 {
                        let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\nhello");
                        stream.end();
                    }
                });
            }
        });
        Site { port, authority }
    }

    struct Seen {
        connection: Json,
        requests: Vec<Json>,
        answer: Result<String, String>,
    }

    /// Sends a request to the site through the proxy; `trust` is what the client trusts (`None` for plain HTTP).
    fn visit(site: &Site, scope: Scope, site_is_trusted: bool, trust: Option<CertificateTrust>, idle: u64) -> Seen {
        let requests = Arc::new(Mutex::new(Vec::new()));
        let theirs = requests.clone();
        let report: Report = Arc::new(move |row| theirs.lock().unwrap().push(row.detail()));
        let upstream = if site_is_trusted { site.authority.trust() } else { CertificateTrust::default() };
        let mut inspector = Inspector::new(Arc::new(Ca::open(&ca::dir()).unwrap()), Arc::new(upstream), scope, 1000, report);
        inspector.idle = Duration::from_millis(idle);
        inspector.judge = Some(Arc::new(Judge::default()));
        let (client, near) = pair();
        let browser = std::thread::spawn(move || {
            client.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
            let mut stream = match trust {
                None => Stream::Plain(client),
                Some(trust) => Stream::Tls(Box::new(
                    tls::connect(client, "shop.example", TlsClientConfig::with_trust(trust).alpn(&["h2", "http/1.1"])).map_err(|e| e.to_string())?,
                )),
            };
            stream.write_all(b"GET /cart HTTP/1.1\r\nHost: shop.example\r\nCookie: id=1\r\n\r\n").map_err(|e| e.to_string())?;
            let mut answer = String::new();
            stream.read_to_string(&mut answer).map_err(|e| e.to_string())?;
            Ok(answer)
        });
        let address = SocketAddrV4::new([127, 0, 0, 1].into(), site.port);
        let connection = inspector.serve(near, "127.0.0.1", site.port, &|| dial(address)).detail();
        let answer = browser.join().unwrap();
        let requests = std::mem::take(&mut *requests.lock().unwrap());
        Seen { connection, requests, answer }
    }

    fn everything() -> Scope {
        Scope { all: true, ..Scope::default() }
    }

    fn own_ca() -> CertificateTrust {
        Ca::open(&ca::dir()).unwrap().authority.trust()
    }

    #[test]
    fn https_in_scope_is_read_and_forwarded() {
        let _sandbox = Sandbox::new();
        let site = site(false);
        let scope = Scope { domains: vec!["example".into()], ..Scope::default() };
        let seen = visit(&site, scope, true, Some(own_ca()), 5000);
        assert!(seen.answer.unwrap().ends_with("hello"));
        assert_eq!(seen.requests.len(), 1);
        assert_eq!((text(&seen.requests[0], "url"), text(&seen.requests[0], "mode")), ("https://shop.example/cart", "HTTPS decrypted"));
        assert_eq!(text(seen.requests[0].get("responseBody").unwrap(), "text"), "hello");
        assert!(!seen.requests[0].dump().contains("id=1"));
        let connection = &seen.connection;
        assert_eq!((text(connection, "alpn"), text(connection, "sni"), text(connection, "client")), ("http/1.1", "shop.example", "127.0.0.1"));
        assert!(text(connection, "mode").contains("decrypted") && connection.get("error").is_none());
    }

    #[test]
    fn a_refused_address_never_reaches_the_site() {
        let _sandbox = Sandbox::new();
        let rule = |regex: &str| Json::parse(&format!(r#"{{"rules": [{{"id": "shop", "action": "drop", "url_regex": "{regex}"}}]}}"#)).unwrap();
        crate::files::write_json(&crate::files::home().join("policy.json"), &rule("^shop.example/cart$")).unwrap();
        let site = site(false);
        let seen = visit(&site, everything(), true, Some(own_ca()), 5000);
        assert!(seen.answer.is_err() || seen.answer.as_deref() == Ok(""), "{:?}", seen.answer);
        assert_eq!((seen.requests.len(), text(&seen.connection, "errorStage")), (1, "policy"));
        assert!(text(&seen.requests[0], "note").contains("rule") && seen.requests[0].get("status").is_none_or(Json::is_null));
        crate::files::write_json(&crate::files::home().join("policy.json"), &rule("^shop.example/other$")).unwrap();
        assert!(visit(&site, everything(), true, Some(own_ca()), 5000).answer.unwrap().ends_with("hello"));
    }

    #[test]
    fn everything_else_reaches_the_real_server_untouched() {
        let _sandbox = Sandbox::new();
        let site = site(false);
        let never = Scope { all: true, bypass: vec!["shop.example".into()], ..Scope::default() };
        for (scope, trusted, reason) in [
            (Scope::default(), true, "outside domain scope"), (never, true, "never-decrypt list"), (everything(), false, "server certificate not trusted"),
        ] {
            // The client trusts only the site: it would refuse our certificate.
            let seen = visit(&site, scope, trusted, Some(site.authority.trust()), 5000);
            assert!(seen.answer.unwrap().ends_with("hello"), "{reason}");
            assert_eq!(text(&seen.connection, "mode"), format!("TLS encrypted passthrough ({reason})"));
            assert!(seen.requests.is_empty() && int(&seen.connection, "downBytes", 0) > 500);
        }
    }

    #[test]
    fn a_client_that_refuses_the_certificate_is_reported() {
        let _sandbox = Sandbox::new();
        let site = site(false);
        let seen = visit(&site, everything(), true, Some(site.authority.trust()), 5000);
        assert!(seen.answer.is_err());
        assert_eq!(text(&seen.connection, "errorStage"), "client_tls");
    }

    #[test]
    fn plain_http_is_read_and_failures_are_explained() {
        let _sandbox = Sandbox::new();
        let mut site = site(true);
        let seen = visit(&site, Scope::default(), true, None, 5000);
        assert!(seen.answer.unwrap().ends_with("hello") && text(&seen.requests[0], "url") == "http://shop.example/cart");
        site.port = 1; // nothing listens there
        let seen = visit(&site, Scope::default(), true, None, 5000);
        assert_eq!((text(&seen.connection, "errorStage"), text(&seen.connection, "error")), ("upstream_connect", "ConnectionRefused"));
    }

    #[test]
    fn servers_and_clients_without_tls_1_3_pass_through() {
        let _sandbox = Sandbox::new();
        // A server that answers our hello with "protocol version", and any other bytes with an echo.
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = SocketAddrV4::new([127, 0, 0, 1].into(), listener.local_addr().unwrap().port());
        let old = crate::tls_hello::tests::hello("old.example", &["h2"], &[0x0303]);
        let new = crate::tls_hello::tests::hello("new.example", &["h2"], &[0x0304, 0x0303]);
        let expected = [old.clone(), new.clone()];
        std::thread::spawn(move || {
            for socket in listener.incoming() {
                let mut socket = socket.unwrap();
                let mut buffer = [0; 5000];
                let size = socket.read(&mut buffer).unwrap();
                if expected.iter().any(|hello| hello[..] == buffer[..size]) {
                    socket.write_all(b"as sent by the client").unwrap();
                } else {
                    socket.write_all(&[21, 3, 3, 0, 2, 2, 70]).unwrap();
                }
                socket.shutdown(Shutdown::Write).unwrap();
                let _ = socket.read(&mut buffer);
            }
        });
        let inspector = Inspector::new(Arc::new(Ca::open(&ca::dir()).unwrap()), Default::default(), everything(), 100, Arc::new(|_| {}));
        for (hello, reason) in [(&old, "client without TLS 1.3"), (&new, "server without TLS 1.3"), (&new, "server without TLS 1.3")] {
            let (mut client, near) = pair();
            client.write_all(hello).unwrap();
            client.shutdown(Shutdown::Write).unwrap();
            let row = inspector.serve(near, "192.0.2.1", 443, &|| dial(address)).detail();
            let mut answer = String::new();
            client.read_to_string(&mut answer).unwrap();
            assert_eq!(answer, "as sent by the client");
            assert_eq!(text(&row, "mode"), format!("TLS encrypted passthrough ({reason})"));
        }
    }

    #[test]
    fn domains_match_whole_labels() {
        let domains = ["example.com".to_string()];
        assert!(matches("example.com", &domains) && matches("a.b.example.com", &domains));
        assert!(!matches("badexample.com", &domains) && !matches("com", &domains) && !matches("x", &[]));
    }
}

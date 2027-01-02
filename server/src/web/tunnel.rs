//! The panel inside the tunnel: `https://vpn.internal` on the address of the server in the VPN, port 443,
//! over HTTP/3 (QUIC, UDP) with a post-quantum key exchange. Port 80 only sends browsers there. TCP 443 stays closed
//! unless `tunnel_http2` in `web.json` opens it to browsers without HTTP/3.
//!
//! The sockets are opened in the network of the running server, so they exist only while it runs and only peers reach
//! them; the requests go to the same application as the panel of this computer. A peer whose entry in `server.json`
//! has a `panel` role is signed in by its address in the tunnel, which the server never lets another peer use.

use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr, TcpListener};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::Duration;

use wsbuilder::app::App;
use wsbuilder::http::{Request, Response};
use wsbuilder::http3_server::{Http3Options, Http3Server};
use wsbuilder::server::{Server, ServerConfig, StopHandle};
use wsbuilder::tls::TlsProvider;
use wsbuilder::{obj, Json};

use vpn4hound_common::net::Cidr;

use crate::events::{emit, Level};
use crate::files::{flag, items, text};
use crate::panel_tls::{self, Identity, Provider};
use crate::tunnel::{config, dns, network};
use crate::web::access::{Role, Session};
use crate::web::settings;
use crate::Res;

pub const PORT: u16 = 443;
/// Plain HTTP, which only answers with the address of the panel.
pub const PLAIN_PORT: u16 = 80;
/// The biggest body of a request. HTTP/2 and HTTP/3 keep it whole before the panel knows who sends it, so the limits of
/// the listeners bound what strangers can fill; the browser sends files in smaller pieces (`UPLOAD_PIECE`).
const MAX_BODY: usize = 160 * 1024;
const ROUND: Duration = Duration::from_secs(3);
/// How long a browser may remember that the panel also speaks HTTP/3.
const ALT_SVC_AGE: u64 = 86400;

/// What the listeners should be, from the files and the running server.
#[derive(Clone, PartialEq, Debug)]
struct Wanted {
    namespace: String,
    identity: Identity,
    exchange: String,
    /// Whether TCP 443 answers too, with HTTP/2 and HTTP/1.1.
    http2: bool,
}

struct Running {
    wanted: Wanted,
    /// The listeners are inside: stopping them needs a connection from there, also once the server removed it.
    namespace: Option<std::fs::File>,
    provider: Arc<Provider>,
    /// The last field is a copy of the listening socket, to wake it when nothing can connect to it any more.
    tcp: Vec<(StopHandle, JoinHandle<std::io::Result<()>>, Option<TcpListener>)>,
    quic: Vec<(Arc<Http3Server>, JoinHandle<()>)>,
}

impl Running {
    fn stop(self) {
        for (server, _) in &self.quic {
            server.stop();
        }
        // The library wakes its accept() by connecting to the listener, which only works from its namespace.
        let wake = || {
            for (handle, _, listener) in &self.tcp {
                handle.stop(); // wakes the listener by connecting to it, which fails once the server took its address away
                if let Some(listener) = listener {
                    // SAFETY: `listener` is an open socket. Its `accept` returns at once.
                    unsafe { libc::shutdown(listener.as_raw_fd(), libc::SHUT_RDWR) };
                }
            }
            Ok(())
        };
        let woken = match &self.namespace {
            Some(namespace) => network::inside_of(namespace, wake),
            None => wake(),
        };
        if woken.is_err() {
            return; // never wait for a listener that cannot be woken: the threads end with the panel
        }
        for (_, join) in self.quic {
            let _ = join.join();
        }
        for (_, join, listener) in self.tcp {
            // Without the copy nothing is sure to wake it: better a thread that stays than a panel that hangs.
            if listener.is_some() {
                let _ = join.join();
            }
        }
    }
}

/// A copy of the socket of this process that listens on `address`: the library keeps the original to itself.
fn listener_on(address: SocketAddr) -> Option<TcpListener> {
    let numbers = std::fs::read_dir("/proc/self/fd").ok()?.filter_map(|entry| entry.ok()?.file_name().to_str()?.parse::<i32>().ok());
    numbers.collect::<Vec<_>>().into_iter().find_map(|number| {
        // SAFETY: copying a descriptor that another thread closed meanwhile only fails; the copy is ours.
        let copy = unsafe { libc::fcntl(number, libc::F_DUPFD_CLOEXEC, 3) };
        let copy = (copy >= 0).then(|| unsafe { OwnedFd::from_raw_fd(copy) })?;
        let (mut listens, mut size) = (0i32, std::mem::size_of::<i32>() as libc::socklen_t);
        // SAFETY: both pointers are valid for `size` bytes; it fails for what is not a socket.
        let result = unsafe { libc::getsockopt(copy.as_raw_fd(), libc::SOL_SOCKET, libc::SO_ACCEPTCONN, (&raw mut listens).cast(), &raw mut size) };
        let listener = (result == 0 && listens == 1).then(|| TcpListener::from(copy))?;
        (listener.local_addr().ok()? == address).then_some(listener)
    })
}

#[derive(Default)]
struct Peers {
    /// Address in the tunnel → (name, role).
    by_address: HashMap<IpAddr, (String, Role)>,
    subnets: Vec<Cidr>,
    /// What the listeners answer to, while they listen.
    identity: Option<Identity>,
}

#[derive(Default)]
pub struct Tunnel {
    running: Mutex<Option<Running>>,
    peers: Mutex<Peers>,
    error: Mutex<String>,
}

fn lock<T>(value: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    value.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The listeners wanted now, or why there are none.
fn wanted() -> Result<Wanted, String> {
    let web = settings::load();
    if web.get("tunnel_panel") == Some(&Json::Bool(false)) {
        return Err("off".into());
    }
    let server = config::load().map_err(|_| "The VPN server is not initialized.".to_string())?;
    let namespace = network::active().map_err(|_| "The VPN server is not running.".to_string())?;
    let addresses: Vec<IpAddr> = ["server_ip", "server_ip6"].iter().filter_map(|name| text(&server, name).parse().ok()).collect();
    if addresses.is_empty() {
        return Err("The VPN server has no address in the tunnel.".into());
    }
    Ok(Wanted { namespace, identity: Identity { name: dns::panel_name(), addresses }, exchange: text(&web, "tunnel_key_exchange").to_string(), http2: flag(&web, "tunnel_http2") })
}

fn read_peers() -> Peers {
    let Ok(server) = config::load() else { return Peers::default() };
    let mut peers = Peers::default();
    for peer in items(&server, "peers") {
        let Some(role) = Role::parse(text(peer, "panel")) else { continue };
        if peer.get("revoked") == Some(&Json::Bool(true)) {
            continue;
        }
        for field in ["ip", "ip6"] {
            if let Ok(ip) = text(peer, field).parse::<IpAddr>() {
                peers.by_address.insert(ip, (text(peer, "name").to_string(), role));
            }
        }
    }
    peers.subnets = ["subnet", "subnet6"].iter().filter_map(|name| config::network(text(&server, name))).collect();
    peers
}

/// Sends a browser that came without TLS to the same page of the panel.
fn redirection(name: &str) -> Arc<App> {
    let name = name.to_string();
    let mut app = App::new();
    app.fallback(move |request: &Request| {
        let query = Some(&request.query_string).filter(|query| !query.is_empty() && query.bytes().all(|byte| byte.is_ascii_graphic()));
        let query = query.map(|query| format!("?{query}")).unwrap_or_default();
        // The path arrives decoded, and the panel has one page.
        Response::redirect(&format!("https://{name}/{}", if request.path == "/" { &query } else { "" }), 308).header("Cache-Control", "no-store")
    });
    app.finalize()
}

/// Limits of each of the `listeners` (one per address). Together at most 40 MiB of bodies: 32 connections, 8 requests each.
fn tcp_limits(tls: Arc<dyn TlsProvider>, listeners: usize) -> ServerConfig {
    let workers = (32 / listeners.max(1)).max(1);
    ServerConfig { tls: Some(tls), max_connection_workers: workers, max_concurrent_streams: 8, max_request_body_bytes: MAX_BODY, ..ServerConfig::default() }
}

/// Together at most 500 MiB: 16 connections, where QUIC always accepts 100 requests, and each request holds its body and
/// a frame of the same size that has not ended.
fn quic_limits(listeners: usize) -> Http3Options {
    let connections = (16 / listeners.max(1)).max(1);
    Http3Options { require_address_validation: true, max_connections: connections, max_request_body_bytes: MAX_BODY, ..Http3Options::default() }
}

fn start(app: &Arc<App>, wanted: &Wanted) -> Res<Running> {
    let provider = Arc::new(Provider::new(wanted.identity.clone(), panel_tls::policy(&wanted.exchange)?)?);
    let tls: Arc<dyn TlsProvider> = provider.clone();
    let namespace = if wanted.namespace.is_empty() { None } else { Some(network::open(&wanted.namespace)?) };
    let mut running = Running { wanted: wanted.clone(), namespace, provider, tcp: vec![], quic: vec![] };
    let listeners = wanted.identity.addresses.len();
    for ip in &wanted.identity.addresses {
        let address = SocketAddr::new(*ip, PORT);
        let (limits, options) = (tcp_limits(tls.clone(), listeners), quic_limits(listeners));
        let (app_tcp, app_quic, tls_quic, http2) = (app.clone(), app.clone(), tls.clone(), wanted.http2);
        let explain = |e: std::io::Error| format!("Cannot listen on {address} in the tunnel: {e}");
        let bound = network::inside(&wanted.namespace, move || {
            let tcp = http2.then(|| Server::bind(app_tcp, address, limits).map_err(explain)).transpose()?;
            let quic = Http3Server::bind(app_quic, address, Some(tls_quic), options).map_err(explain)?;
            Ok((tcp, quic))
        });
        let (tcp, quic) = match bound {
            Ok(pair) => pair,
            Err(error) => {
                running.stop();
                return Err(error);
            }
        };
        if let Some(tcp) = tcp {
            let listener = listener_on(address);
            let (handle, _, join) = tcp.spawn();
            running.tcp.push((handle, join, listener));
        }
        let join = quic.start().map_err(|e| format!("Cannot start HTTP/3: {e}"))?;
        running.quic.push((quic, join));

        // Without it the panel still works at https://, so a decoy of the honeypot may keep the port.
        let (app, address) = (redirection(&wanted.identity.name), SocketAddr::new(*ip, PLAIN_PORT));
        let limits = ServerConfig { max_keepalive_requests: 1, enable_http2: false, ..ServerConfig::default() };
        match network::inside(&wanted.namespace, move || Server::bind(app, address, limits).map_err(|e| e.to_string())) {
            Ok(plain) => {
                let listener = listener_on(address);
                let (handle, _, join) = plain.spawn();
                running.tcp.push((handle, join, listener));
            }
            Err(error) => eprintln!("http://{address} does not lead to the panel: {error}"),
        }
    }
    Ok(running)
}

impl Tunnel {
    /// Follows the server: opens the listeners when it starts, moves them when its address or name changes.
    pub fn follow(self: &Arc<Self>, app: Arc<App>, stop: Arc<AtomicBool>) -> JoinHandle<()> {
        let me = self.clone();
        std::thread::spawn(move || {
            while !stop.load(Ordering::Relaxed) {
                me.round(&app);
                let mut waited = Duration::ZERO;
                while waited < ROUND && !stop.load(Ordering::Relaxed) {
                    std::thread::sleep(Duration::from_millis(200));
                    waited += Duration::from_millis(200);
                }
            }
            let last = lock(&me.running).take();
            if let Some(running) = last {
                running.stop();
            }
        })
    }

    fn round(&self, app: &Arc<App>) {
        let wanted = wanted();
        let mut peers = read_peers();
        // Only this thread changes `running`. Its lock is never held while listeners start or stop: the state of the
        // panel reads it, and must not wait for them.
        let (current, is_same) = {
            let running = lock(&self.running);
            let running = running.as_ref().map(|running| &running.wanted);
            (running.map(|wanted| wanted.identity.clone()), running == wanted.as_ref().ok())
        };
        peers.identity = current;
        *lock(&self.peers) = peers;
        if is_same {
            return;
        }
        lock(&self.peers).identity = None;
        let old = lock(&self.running).take();
        if let Some(old) = old {
            old.stop();
            emit("web", Level::Info, "tunnel.stopped", Json::object());
        }
        let Ok(wanted) = wanted.map_err(|reason| *lock(&self.error) = reason) else { return };
        match start(app, &wanted) {
            Ok(started) => {
                lock(&self.error).clear();
                emit("web", Level::Info, "tunnel.started", obj! { "name" => wanted.identity.name.as_str() });
                lock(&self.peers).identity = Some(wanted.identity.clone());
                *lock(&self.running) = Some(started);
            }
            Err(error) => {
                emit("web", Level::Error, "tunnel.failed", Json::object());
                *lock(&self.error) = error;
            }
        }
    }

    /// Whether a request that came over TLS names the panel and comes from the VPN.
    pub fn admits(&self, client: IpAddr, host: &str) -> Result<(), String> {
        let client = client.to_canonical();
        let peers = lock(&self.peers);
        if !peers.subnets.iter().any(|net| net.contains(client)) {
            return Err("The panel in the tunnel only answers devices of the VPN.".into());
        }
        let Some(identity) = peers.identity.as_ref() else { return Err("The panel is not listening in the tunnel.".into()) };
        let bare = host.strip_suffix(&format!(":{PORT}")).unwrap_or(host);
        bare.eq_ignore_ascii_case(&identity.name).then_some(()).ok_or_else(|| format!("Open the panel at https://{}/.", identity.name))
    }

    /// The session of a peer that may use the panel without signing in.
    pub fn peer_session(&self, client: IpAddr) -> Option<Session> {
        let peers = lock(&self.peers);
        let (name, role) = peers.by_address.get(&client.to_canonical())?;
        // Like a cookie, the address is sent by any page the browser opens: POSTs need the Origin of the panel.
        Some(Session { id: format!("peer:{name}"), role: *role, by_cookie: true })
    }

    /// The state of [`Tunnel::follow`] without its sockets, for the tests of the panel.
    #[cfg(test)]
    pub fn pretend(&self, identity: Identity, subnet: &str, peers: &[(&str, &str, Role)]) {
        let by_address = peers.iter().map(|(ip, name, role)| (ip.parse().unwrap(), (name.to_string(), *role))).collect();
        *lock(&self.peers) = Peers { by_address, subnets: vec![config::network(subnet).unwrap()], identity: Some(identity) };
    }

    pub fn alt_svc() -> String {
        wsbuilder::http3_server::alt_svc_header(PORT, ALT_SVC_AGE)
    }

    pub fn status(&self) -> Json {
        let running = lock(&self.running);
        let mut out = match running.as_ref() {
            Some(running) => {
                let mut described = running.provider.describe();
                described.set("listening", true).set("port", i64::from(PORT)).set("url", format!("https://{}/", running.wanted.identity.name));
                let http2 = running.wanted.http2.then_some("HTTP/2 (TCP)");
                described.set("protocols", ["HTTP/3 (UDP)"].into_iter().chain(http2).map(Json::from).collect::<Vec<_>>()).set("http2", running.wanted.http2);
                described
            }
            None => obj! { "listening" => false, "reason" => lock(&self.error).as_str() },
        };
        out.set("ca", panel_tls::info());
        let peers = lock(&self.peers);
        let mut signed: Vec<Json> = peers.by_address.values().map(|(name, role)| obj! { "name" => name.as_str(), "role" => role.name() }).collect();
        signed.dedup();
        out.set("peers", signed);
        out
    }
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::TcpStream;

    use wsbuilder::http3_client::Http3Client;
    use wsbuilder::tls::{self, NamedGroup, TlsClientConfig};
    use wsbuilder::x509::CertificateTrust;

    use super::*;

    fn client(ca: &str, groups: Option<Vec<NamedGroup>>, alpn: &[u8]) -> TlsClientConfig {
        let mut config = TlsClientConfig { trust: Some(Arc::new(CertificateTrust::from_pem(ca))), alpn: vec![alpn.to_vec()], ..TlsClientConfig::default() };
        if let Some(groups) = groups {
            config.groups = groups;
        }
        config
    }

    #[test]
    fn a_listener_wakes_without_a_connection() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let copy = listener_on(address).unwrap();
        let _client = TcpStream::connect(address).unwrap();
        assert!(listener.accept().is_ok());
        let waiting = std::thread::spawn(move || listener.accept().is_err());
        std::thread::sleep(Duration::from_millis(50));
        // SAFETY: an open socket.
        unsafe { libc::shutdown(copy.as_raw_fd(), libc::SHUT_RDWR) };
        assert!(waiting.join().unwrap());
        drop(copy);
        assert!(listener_on(address).is_none());
    }

    #[test]
    fn the_panel_speaks_tls_and_http3_with_ml_kem_only() {
        let directory = std::env::temp_dir().join(format!("v4h-tunnel-tls-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        let identity = Identity { name: panel_tls::DEFAULT_NAME.into(), addresses: vec!["127.0.0.1".parse().unwrap()] };
        let provider: Arc<dyn TlsProvider> = Arc::new(Provider::in_dir(identity, panel_tls::policy("pq").unwrap(), directory.clone()).unwrap());
        let ca = panel_tls::authority_in(&directory).unwrap().certificate_pem().to_string();
        let mut app = App::new();
        app.fallback(|request: &Request| Response::text(format!("tls={}", request.tls)));
        let app = app.finalize();

        let (handle, address, join) = Server::bind(app.clone(), "127.0.0.1:0", tcp_limits(provider.clone(), 1)).unwrap().spawn();
        let stream = tls::connect(TcpStream::connect(address).unwrap(), panel_tls::DEFAULT_NAME, client(&ca, None, b"http/1.1")).unwrap();
        assert_eq!(stream.info().group, NamedGroup::X25519MlKem768);
        let mut stream = stream;
        stream.write_all(b"GET / HTTP/1.1\r\nHost: vpn.internal\r\nConnection: close\r\n\r\n").unwrap();
        let mut answer = String::new();
        let _ = stream.read_to_string(&mut answer);
        assert!(answer.starts_with("HTTP/1.1 200") && answer.ends_with("tls=true"), "{answer}");
        let h2 = tls::connect(TcpStream::connect(address).unwrap(), panel_tls::DEFAULT_NAME, client(&ca, None, b"h2")).unwrap();
        assert_eq!(h2.info().alpn.as_deref(), Some("h2"), "browsers without HTTP/3 get HTTP/2");
        drop(h2);
        let classical = client(&ca, Some(vec![NamedGroup::X25519]), b"http/1.1");
        assert!(tls::connect(TcpStream::connect(address).unwrap(), panel_tls::DEFAULT_NAME, classical).is_err(), "a classical key exchange is refused");
        let wrong_name = tls::connect(TcpStream::connect(address).unwrap(), "other.example", client(&ca, None, b"http/1.1"));
        assert!(wrong_name.is_err(), "the certificate only names the panel");
        handle.stop();
        let _ = join.join();

        let quic = Http3Server::bind(app, "127.0.0.1:0", Some(provider), quic_limits(1)).unwrap();
        let serving = quic.start().unwrap();
        let h3 = Http3Client::new("127.0.0.1", quic.local_addr().port(), client(&ca, None, b"h3")).with_server_name(panel_tls::DEFAULT_NAME);
        let response = h3.get("/").unwrap();
        assert_eq!((response.status, response.text(), h3.post_quantum()), (200, "tls=true".to_string(), true));
        let sent = |size: usize| h3.post("/", "application/octet-stream", &vec![0; size]).unwrap().status;
        assert_eq!((sent(128 * 1024), sent(MAX_BODY + 1)), (200, 413), "a piece of a file fits, and strangers cannot send more");
        h3.close();
        quic.stop();
        let _ = serving.join();
        let _ = std::fs::remove_dir_all(directory);
    }
}

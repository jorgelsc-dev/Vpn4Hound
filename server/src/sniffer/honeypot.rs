//! Decoys on the address of the server in the tunnel. No device has a reason to open them, so whoever connects is
//! probing the server: each session becomes a finding, with what the device sent, and the decoy answers like the
//! service it pretends to be so that the probe goes on long enough to show its intent.
//!
//! The listeners live in the private network of the server and only answer devices of the VPN. One thread accepts on
//! every listener; each session gets its own short-lived thread, with a cap on how many run at once. TLS decoys use
//! a throwaway certificate of their own, never the CA of the panel.

use std::io::ErrorKind;
use std::net::{IpAddr, Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use vpn4hound_common::net::Cidr;
use wsbuilder::pki::{CaOptions, CertificateAuthority, IssueOptions};
use wsbuilder::tls::TlsServerConfig;
use wsbuilder::{obj, Json};

use crate::files::{items, only_fields};
use crate::security::Kind;
use crate::sniffer::honeypot_ports::{is_tls, service_label};
use crate::sniffer::honeypot_services::{self as services, Conn, Session, MAX_PACKET_SIZE};
use crate::sniffer::{report, text, Finding};
use crate::Res;

pub const DEFAULT_TCP: [u16; 18] = [21, 22, 23, 25, 110, 139, 445, 1433, 3306, 3389, 5432, 5900, 6379, 8080, 8443, 9200, 11211, 27017];
pub const DEFAULT_UDP: [u16; 5] = [69, 123, 161, 1900, 5060];
/// Ports the server itself serves in the tunnel.
const RESERVED: [u16; 2] = [53, crate::web::tunnel::PORT];
const MAX_PORTS: usize = 64;
const MAX_SESSIONS: usize = 32;
/// Sessions of one device at once, so that one device cannot take every slot.
const PER_DEVICE: usize = 4;
const SESSION_BUDGET: Duration = Duration::from_secs(30);
/// Bytes of what a device sent that go into the finding.
const KEPT: usize = 512;
/// UDP replies per device and minute: enough to look alive, too few to be useful for anything else.
const UDP_REPLIES: usize = 30;

/// The `honeypot` block of `sniffer.json`.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub enabled: bool,
    pub tcp: Vec<u16>,
    pub udp: Vec<u16>,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings { enabled: false, tcp: DEFAULT_TCP.to_vec(), udp: DEFAULT_UDP.to_vec() }
    }
}

fn ports(document: &Json, name: &str, default: &[u16]) -> Res<Vec<u16>> {
    if document.get(name).is_none() {
        return Ok(default.to_vec());
    }
    let mut ports = Vec::new();
    for item in items(document, name) {
        let port = item.as_i64().and_then(|port| u16::try_from(port).ok()).filter(|port| *port > 0);
        let port = port.ok_or_else(|| format!("honeypot.{name} takes port numbers (1-65535)."))?;
        if RESERVED.contains(&port) {
            return Err(format!("Port {port} is served by the server itself; the honeypot cannot take it."));
        }
        if !ports.contains(&port) {
            ports.push(port);
        }
    }
    if ports.len() > MAX_PORTS {
        return Err(format!("At most {MAX_PORTS} honeypot ports of each kind."));
    }
    Ok(ports)
}

impl Settings {
    pub fn compile(document: &Json) -> Res<Settings> {
        if matches!(document, Json::Null) {
            return Ok(Settings::default());
        }
        if !matches!(document, Json::Object(_)) || !only_fields(document, &["enabled", "tcp", "udp"]) {
            return Err("honeypot accepts enabled, tcp and udp.".into());
        }
        let enabled = match document.get("enabled") {
            None => false,
            Some(value) => value.as_bool().ok_or("honeypot.enabled must be true or false.")?,
        };
        Ok(Settings { enabled, tcp: ports(document, "tcp", &DEFAULT_TCP)?, udp: ports(document, "udp", &DEFAULT_UDP)? })
    }

    pub fn describe(&self) -> Json {
        let list = |ports: &[u16]| Json::Array(ports.iter().map(|port| Json::from(i64::from(*port))).collect());
        obj! { "enabled" => self.enabled, "tcp" => list(&self.tcp), "udp" => list(&self.udp) }
    }
}

/// Sockets opened in the network of the server, before the honeypot starts.
pub struct Sockets {
    tcp: Vec<(u16, TcpListener)>,
    udp: Vec<(u16, UdpSocket)>,
    errors: Vec<String>,
}

/// Opens the decoys of `settings` on `addresses`; a port that is taken is reported and left out.
pub fn bind(settings: &Settings, addresses: &[IpAddr]) -> Sockets {
    let mut sockets = Sockets { tcp: vec![], udp: vec![], errors: vec![] };
    for address in addresses {
        for port in &settings.tcp {
            match TcpListener::bind(SocketAddr::new(*address, *port)).and_then(|listener| listener.set_nonblocking(true).map(|()| listener)) {
                Ok(listener) => sockets.tcp.push((*port, listener)),
                Err(error) => sockets.errors.push(format!("tcp/{port} on {address}: {error}")),
            }
        }
        for port in &settings.udp {
            match UdpSocket::bind(SocketAddr::new(*address, *port)).and_then(|socket| socket.set_nonblocking(true).map(|()| socket)) {
                Ok(socket) => sockets.udp.push((*port, socket)),
                Err(error) => sockets.errors.push(format!("udp/{port} on {address}: {error}")),
            }
        }
    }
    sockets
}

/// When the current minute started, and the UDP replies of each device in it.
type Replies = (Option<Instant>, Vec<(IpAddr, usize)>);

#[derive(Default)]
struct Shared {
    stop: AtomicBool,
    sessions: AtomicUsize,
    seen: AtomicUsize,
    refused: AtomicUsize,
    tls: Option<Arc<TlsServerConfig>>,
    /// UDP replies of each device in the current minute.
    replies: Mutex<Replies>,
    /// Open TCP sessions: their id, device, end and a handle to close them when it passes, also mid-handshake.
    open: Mutex<Vec<(u64, IpAddr, Instant, TcpStream)>>,
    next_id: std::sync::atomic::AtomicU64,
}

impl Shared {
    /// Takes a slot for a session of `peer`, or `None` when it has too many or there are none left.
    fn admit(&self, stream: &TcpStream, peer: IpAddr) -> Option<u64> {
        let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        if open.len() >= MAX_SESSIONS || open.iter().filter(|(_, ip, _, _)| *ip == peer).count() >= PER_DEVICE {
            return None;
        }
        let handle = stream.try_clone().ok()?;
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        open.push((id, peer, Instant::now() + SESSION_BUDGET, handle));
        self.sessions.store(open.len(), Ordering::Relaxed);
        Some(id)
    }

    fn release(&self, id: u64) {
        let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        open.retain(|(own, ..)| *own != id);
        self.sessions.store(open.len(), Ordering::Relaxed);
    }

    /// Closes the sessions whose time is over; their threads then end on the next read or write.
    fn reap(&self) {
        let now = Instant::now();
        for (.., end, stream) in self.open.lock().unwrap_or_else(PoisonError::into_inner).iter() {
            if *end <= now {
                let _ = stream.shutdown(Shutdown::Both);
            }
        }
    }
}

/// Dropping it closes the decoys.
pub struct Honeypot {
    shared: Arc<Shared>,
    listening: Vec<String>,
    errors: Vec<String>,
    thread: Option<JoinHandle<()>>,
}

impl Honeypot {
    /// Starts answering on `sockets`; only addresses inside `devices` get an answer.
    pub fn start(sockets: Sockets, devices: Vec<Cidr>) -> Res<Honeypot> {
        let Sockets { tcp, udp, mut errors } = sockets;
        let wants_tls = tcp.iter().any(|(port, _)| is_tls(*port));
        let tls = if wants_tls {
            decoy_tls().inspect_err(|error| errors.push(format!("tls: {error}"))).ok()
        } else {
            None
        };
        let label = |kind: &str, port: &u16, address: Option<SocketAddr>| format!("{kind}/{port} {}", address.map_or(String::new(), |a| a.ip().to_string()));
        let mut listening: Vec<String> = tcp.iter().map(|(port, socket)| label("tcp", port, socket.local_addr().ok())).collect();
        listening.extend(udp.iter().map(|(port, socket)| label("udp", port, socket.local_addr().ok())));
        let shared = Arc::new(Shared { tls, ..Shared::default() });
        let theirs = shared.clone();
        let thread = std::thread::Builder::new()
            .name("honeypot".into())
            .spawn(move || serve(&theirs, &tcp, &udp, &devices))
            .map_err(|e| format!("Cannot start the honeypot: {e}"))?;
        Ok(Honeypot { shared, listening, errors, thread: Some(thread) })
    }

    pub fn status(&self) -> Json {
        let strings = |values: &[String]| Json::Array(values.iter().map(|value| Json::from(value.as_str())).collect());
        obj! {
            "running" => true, "listening" => strings(&self.listening), "errors" => strings(&self.errors),
            "sessions" => self.shared.seen.load(Ordering::Relaxed) as i64, "refused" => self.shared.refused.load(Ordering::Relaxed) as i64,
            "active" => self.shared.sessions.load(Ordering::Relaxed) as i64,
        }
    }
}

impl Drop for Honeypot {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn decoy_tls() -> Res<Arc<TlsServerConfig>> {
    let options = CaOptions { organization: Some("Local Services".into()), valid_days: 3650.0, ..CaOptions::default() };
    let root = CertificateAuthority::create_with("Local Services Root", &options).map_err(|e| e.to_string())?;
    let leaf = IssueOptions {
        dns_names: vec!["localhost".into()],
        ip_addresses: vec![IpAddr::V4(Ipv4Addr::LOCALHOST)],
        valid_days: 825.0,
        ..IssueOptions::default()
    };
    let material = root.issue_with("localhost", &leaf).map_err(|e| e.to_string())?;
    let mut config = material.server_config(&[], None);
    config.alpn.clear();
    Ok(Arc::new(config))
}

fn serve(shared: &Arc<Shared>, tcp: &[(u16, TcpListener)], udp: &[(u16, UdpSocket)], devices: &[Cidr]) {
    let allowed = |ip: IpAddr| devices.iter().any(|net| net.contains(ip));
    let mut buffer = [0u8; MAX_PACKET_SIZE];
    while !shared.stop.load(Ordering::Relaxed) {
        let mut busy = false;
        shared.reap();
        for (port, listener) in tcp {
            let Ok((stream, peer)) = listener.accept() else { continue };
            busy = true;
            let slot = if allowed(peer.ip()) { shared.admit(&stream, peer.ip()) } else { None };
            let Some(id) = slot else {
                shared.refused.fetch_add(1, Ordering::Relaxed);
                continue;
            };
            shared.seen.fetch_add(1, Ordering::Relaxed);
            let (theirs, port) = (shared.clone(), *port);
            let spawned = std::thread::Builder::new().name("decoy".into()).spawn(move || {
                tcp_session(&theirs, stream, peer, port);
                theirs.release(id);
            });
            if spawned.is_err() {
                shared.release(id);
            }
        }
        for (port, socket) in udp {
            loop {
                match socket.recv_from(&mut buffer) {
                    Ok((size, peer)) => {
                        busy = true;
                        if allowed(peer.ip()) {
                            shared.seen.fetch_add(1, Ordering::Relaxed);
                            udp_packet(shared, socket, *port, &buffer[..size], peer);
                        } else {
                            shared.refused.fetch_add(1, Ordering::Relaxed);
                        }
                    }
                    Err(error) if error.kind() == ErrorKind::WouldBlock => break,
                    Err(_) => break,
                }
            }
        }
        if !busy {
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

fn tcp_session(shared: &Shared, stream: TcpStream, peer: SocketAddr, port: u16) {
    let _ = stream.set_nonblocking(false);
    // Also during the TLS handshake: the whole session is closed by `reap` when its budget is over.
    let _ = stream.set_read_timeout(Some(services::READ_TIMEOUT));
    let _ = stream.set_write_timeout(Some(services::READ_TIMEOUT));
    let local = stream.local_addr().map_or_else(|_| String::new(), |address| address.ip().to_string());
    let (session, tls) = if is_tls(port) {
        let Some(config) = shared.tls.clone() else { return };
        match wsbuilder::tls::accept(stream, config) {
            Ok(mut wire) => {
                let session = services::serve_tcp(&mut Conn::new(&mut wire, SESSION_BUDGET), port, true, &local);
                let _ = wire.shutdown(Shutdown::Both);
                (session, true)
            }
            // A scanner that only checks whether the port is open is still probing.
            Err(_) => (Session { summary: "TLS handshake without a session".into(), ..Session::default() }, true),
        }
    } else {
        let mut wire = stream;
        let session = services::serve_tcp(&mut Conn::new(&mut wire, SESSION_BUDGET), port, false, &local);
        let _ = wire.shutdown(Shutdown::Both);
        (session, false)
    };
    found(peer, "tcp", port, &session, tls);
}

fn udp_packet(shared: &Shared, socket: &UdpSocket, port: u16, data: &[u8], peer: SocketAddr) {
    let local = socket.local_addr().map_or_else(|_| String::new(), |address| address.ip().to_string());
    let mut replies = shared.replies.lock().unwrap_or_else(PoisonError::into_inner);
    if replies.0.is_none_or(|start| start.elapsed() >= Duration::from_secs(60)) {
        *replies = (Some(Instant::now()), Vec::new());
    }
    let count = match replies.1.iter_mut().find(|(ip, _)| *ip == peer.ip()) {
        Some((_, count)) => count,
        None => {
            replies.1.push((peer.ip(), 0));
            &mut replies.1.last_mut().expect("just pushed").1
        }
    };
    *count += 1;
    let first = *count == 1;
    if *count <= UDP_REPLIES {
        if let Some(reply) = services::udp_response(port, data, peer, &local) {
            let _ = socket.send_to(&reply[..reply.len().min(MAX_PACKET_SIZE)], peer);
        }
    }
    drop(replies);
    // One finding per device and minute is enough for UDP, where every packet is a session.
    if first {
        let session = Session { data: data.to_vec(), summary: format!("{} datagram", service_label("udp", port)), ..Session::default() };
        found(peer, "udp", port, &session, false);
    }
}

fn found(peer: SocketAddr, transport: &str, port: u16, session: &Session, tls: bool) {
    let data = &session.data[..session.data.len().min(KEPT)];
    let questions: Vec<Json> = session.dns.iter().map(|question| Json::from(question.domain.as_str())).collect();
    let details = obj! {
        "service" => service_label(transport, port), "transport" => transport, "port" => i64::from(port), "tls" => tls,
        "sourcePort" => i64::from(peer.port()), "summary" => text::normalize_text(&session.summary, 200),
        "sent" => text::bytes_to_text_preview(data, 400), "sentHex" => text::hex_preview(data, 128),
        "bytes" => session.data.len() as i64, "dnsQuestions" => Json::Array(questions),
    };
    report(Finding { ip: peer.ip(), kind: Kind::Honeypot, severity: None, details });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};

    #[test]
    fn decoys_answer_devices_and_report_them() {
        let _lock = crate::sniffer::test_lock();
        let _ = crate::sniffer::take();
        let loopback = [IpAddr::V4(Ipv4Addr::LOCALHOST)];
        let settings = Settings { enabled: true, tcp: vec![0], udp: vec![0] };
        let sockets = bind(&settings, &loopback);
        assert!(sockets.errors.is_empty(), "{:?}", sockets.errors);
        let (tcp, udp) = (sockets.tcp[0].1.local_addr().unwrap(), sockets.udp[0].1.local_addr().unwrap());
        let honeypot = Honeypot::start(sockets, vec![Cidr::parse("127.0.0.0/8").unwrap()]).unwrap();

        let mut client = TcpStream::connect(tcp).unwrap();
        client.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        client.write_all(b"GET /admin HTTP/1.0\r\n\r\n").unwrap();
        let mut answer = Vec::new();
        let _ = client.read_to_end(&mut answer);
        let probe = UdpSocket::bind("127.0.0.1:0").unwrap();
        probe.send_to(b"M-SEARCH * HTTP/1.1\r\n\r\n", udp).unwrap();
        probe.send_to(b"again", udp).unwrap();

        let deadline = Instant::now() + Duration::from_secs(5);
        let mut findings = Vec::new();
        while findings.len() < 2 && Instant::now() < deadline {
            findings.extend(crate::sniffer::take());
            std::thread::sleep(Duration::from_millis(50));
        }
        assert_eq!(findings.len(), 2, "{findings:?}");
        assert!(findings.iter().all(|finding| finding.kind == Kind::Honeypot && finding.ip.is_loopback()));
        let tcp_finding = findings.iter().find(|finding| crate::files::text(&finding.details, "transport") == "tcp").unwrap();
        assert!(crate::files::text(&tcp_finding.details, "sent").starts_with("GET /admin"), "{:?}", tcp_finding.details);
        assert_eq!(honeypot.status().get("sessions").and_then(Json::as_i64), Some(3));
    }

    #[test]
    fn the_settings_keep_the_ports_of_the_server() {
        assert!(!Settings::compile(&Json::Null).unwrap().enabled);
        let custom = Settings::compile(&obj! { "enabled" => true, "tcp" => Json::Array(vec![22.into(), 22.into()]) }).unwrap();
        assert_eq!((custom.tcp, custom.udp.len()), (vec![22], DEFAULT_UDP.len()));
        for bad in [obj! { "tcp" => Json::Array(vec![443.into()]) }, obj! { "udp" => Json::Array(vec![53.into()]) }, obj! { "tcp" => Json::Array(vec![0.into()]) }] {
            assert!(Settings::compile(&bad).is_err(), "{bad:?}");
        }
    }
}

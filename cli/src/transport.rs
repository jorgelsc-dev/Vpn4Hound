//! The way to the server: its UDP socket, which follows the network and the address changes of both computers.

use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{self, Read};
use std::net::{IpAddr, SocketAddr, ToSocketAddrs, UdpSocket};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{DirBuilderExt, FileExt, OpenOptionsExt};
use std::path::Path;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant};

use vpn4hound_common::crypto::{self, Initiator};
use vpn4hound_common::net::default_interface;

use crate::config::Profile;
use crate::names;
use crate::telemetry::debug;

const PROBE_TIMEOUT: Duration = Duration::from_secs(3);
const DNS_TIMEOUT: Duration = Duration::from_secs(2);
/// Between searches of the server while it does not answer.
const SEARCH_EVERY: Duration = Duration::from_secs(15);

/// Connects again, letting the kernel choose the source address anew.
fn reconnect(socket: &UdpSocket, server: SocketAddr) -> io::Result<()> {
    // SAFETY: a zeroed sockaddr has the family AF_UNSPEC, which only dissolves the association.
    unsafe {
        let nowhere: libc::sockaddr = std::mem::zeroed();
        libc::connect(socket.as_raw_fd(), &nowhere, std::mem::size_of::<libc::sockaddr>() as libc::socklen_t);
    }
    socket.connect(server)
}

pub struct Transport {
    pub socket: UdpSocket,
    /// Never sends: connecting it shows which source address the kernel would use now.
    probe: UdpSocket,
    pub server: SocketAddr,
    /// There was no route to the server the last time.
    is_cut: bool,
}

impl Transport {
    pub fn connect(server: SocketAddr) -> io::Result<Transport> {
        let any: IpAddr = if server.is_ipv4() { [0u8; 4].into() } else { [0u8; 16].into() };
        let new = || UdpSocket::bind((any, 0));
        let (socket, probe) = (new()?, new()?);
        socket.connect(server)?;
        Ok(Transport { socket, probe, server, is_cut: false })
    }

    /// Moves the socket to the address that this computer has now. True if the path changed or came back.
    pub fn follow(&mut self) -> bool {
        let source = |socket: &UdpSocket| socket.local_addr().ok().map(|address| address.ip());
        if reconnect(&self.probe, self.server).is_err() {
            self.is_cut = true;
            return false;
        }
        let was_cut = std::mem::take(&mut self.is_cut);
        if source(&self.probe) == source(&self.socket) {
            return was_cut;
        }
        reconnect(&self.socket, self.server).inspect_err(|error| debug(format_args!("cannot follow the network: {error}"))).is_ok()
    }

    /// Chooses the source address again, for a route that was made after connecting.
    pub fn refresh(&self) -> io::Result<()> {
        reconnect(&self.socket, self.server)
    }
}

/// Probe handshake: true only if this endpoint replies validly within `timeout`.
fn answers(socket: &UdpSocket, profile: &Profile, stamps: &mut Stamps, timeout: Duration) -> bool {
    let mut probe = Initiator::new(profile.private_key, profile.server_public_key);
    let Ok(message) = probe.create_at(stamps.next()) else { return false };
    let deadline = Instant::now() + timeout;
    let mut buffer = [0u8; 2048];
    if socket.send(&message).is_err() {
        return false;
    }
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() || socket.set_read_timeout(Some(left)).is_err() {
            return false;
        }
        match socket.recv(&mut buffer) {
            Ok(size) if probe.consume(&buffer[..size]).is_ok() => return true,
            Ok(_) => {} // stray datagram; keep waiting
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(_) => return false, // timeout, or e.g. ICMP port unreachable: this address is down
        }
    }
}

fn system_lookup(host: &str, port: u16) -> io::Result<Vec<SocketAddr>> {
    let mut addresses: Vec<SocketAddr> = Vec::new();
    for address in (host, port).to_socket_addrs()? {
        if !addresses.contains(&address) {
            addresses.push(address);
        }
    }
    Ok(addresses)
}

/// The first usable endpoint of the profile.
///
/// Unique addresses are tried in DNS order. With several, each must answer a probe handshake so a dead
/// record is skipped; if none answers, the first routable one is used and the normal retry loop applies.
pub fn open(profile: &Profile, stamps: &mut Stamps) -> Result<Transport, String> {
    let addresses = system_lookup(&profile.host, profile.port).map_err(|e| format!("Cannot resolve {}: {e}", profile.host))?;
    choose_endpoint(&addresses, profile, stamps, PROBE_TIMEOUT)
}

fn choose_endpoint(addresses: &[SocketAddr], profile: &Profile, stamps: &mut Stamps, timeout: Duration) -> Result<Transport, String> {
    let (mut fallback, mut errors) = (None, Vec::new());
    for address in addresses {
        match Transport::connect(*address) {
            Err(error) => errors.push(format!("{}: {error}", address.ip())),
            Ok(transport) if addresses.len() == 1 || answers(&transport.socket, profile, stamps, timeout) => {
                fallback = Some(transport);
                break;
            }
            Ok(transport) => {
                fallback.get_or_insert(transport);
            }
        }
    }
    let transport = fallback.ok_or_else(|| format!("Cannot reach any address of {}: {}", profile.host, errors.join("; ")))?;
    transport.socket.set_nonblocking(true).map_err(|e| e.to_string())?;
    Ok(transport)
}

/// Looks for the server again while it does not answer, in a thread that stays in the network where it was
/// started. Dropping it ends the thread.
pub struct Finder {
    ask: Sender<SocketAddr>,
    found: Receiver<Option<Transport>>,
    is_busy: bool,
    last: Option<Instant>,
}

impl Finder {
    /// `None` if the profile has no name to look up.
    pub fn start(profile: &Profile, lookup: impl Fn(&str, u16) -> Vec<SocketAddr> + Send + 'static) -> Option<Finder> {
        if profile.host.parse::<IpAddr>().is_ok() {
            return None;
        }
        let ((ask, asked), (tell, found)) = (channel(), channel());
        let (host, port) = (profile.host.clone(), profile.port);
        let work = move || {
            for current in asked {
                let next = next_address(&lookup(&host, port), current);
                let transport = next.and_then(|address| Transport::connect(address).ok());
                if tell.send(transport.filter(|transport| transport.socket.set_nonblocking(true).is_ok())).is_err() {
                    return;
                }
            }
        };
        std::thread::Builder::new().name("finder".into()).spawn(work).ok()?;
        Some(Finder { ask, found, is_busy: false, last: None })
    }

    /// Asks now and then for an address other than `current`, and returns it when there is one.
    pub fn search(&mut self, current: SocketAddr) -> Option<Transport> {
        if !self.is_busy && self.last.is_none_or(|last| last.elapsed() >= SEARCH_EVERY) {
            self.last = Some(Instant::now());
            self.is_busy = self.ask.send(current).is_ok();
        }
        self.found.try_recv().ok().and_then(|found| {
            self.is_busy = false;
            found
        })
    }
}

/// The address to try after `current`: the next one of the list, which starts again at its end.
fn next_address(addresses: &[SocketAddr], current: SocketAddr) -> Option<SocketAddr> {
    let next = addresses.iter().position(|address| *address == current).map_or(0, |at| (at + 1) % addresses.len());
    addresses.get(next).copied().filter(|address| *address != current)
}

/// Resolves a name outside the tunnel, which is down when this is needed. The questions leave through the
/// interface of the default route, whatever the policy rules say.
pub fn lookup_outside(host: &str, port: u16, known: &[IpAddr]) -> Vec<SocketAddr> {
    let read = |path: &str| fs::read_to_string(path).unwrap_or_default();
    let mut found = names::in_hosts(&read("/etc/hosts"), host);
    if found.is_empty() {
        // What the current network announced, then what the system had at the start.
        let announced = ["/run/systemd/resolve/resolv.conf", "/run/NetworkManager/no-stub-resolv.conf"].map(|path| names::nameservers(&read(path)));
        let mut resolvers: Vec<IpAddr> = Vec::new();
        for resolver in announced.iter().flatten().chain(known).chain(&names::PUBLIC) {
            if !resolver.is_loopback() && !resolver.is_unspecified() && !resolvers.contains(resolver) {
                resolvers.push(*resolver);
            }
        }
        let routes = read("/proc/net/route");
        let interface = default_interface(&routes).unwrap_or_default();
        let ask = |resolver, query: &[u8]| names::ask(resolver, query, DNS_TIMEOUT, |socket| bind_to(socket, interface));
        found = names::resolve(host, &resolvers, ask).unwrap_or_default();
    }
    if found.is_empty() {
        return system_lookup(host, port).unwrap_or_default(); // names that are not in the DNS, such as host.local
    }
    found.into_iter().map(|ip| (ip, port).into()).collect()
}

/// The lookup of the system, for a computer whose routes do not change.
pub fn lookup_normally(host: &str, port: u16) -> Vec<SocketAddr> {
    system_lookup(host, port).unwrap_or_default()
}

fn bind_to(socket: &UdpSocket, interface: &str) -> io::Result<()> {
    if interface.is_empty() {
        return Err(io::ErrorKind::NetworkUnreachable.into()); // without this the question would enter the tunnel
    }
    // SAFETY: the name is valid for its length.
    let result = unsafe {
        libc::setsockopt(socket.as_raw_fd(), libc::SOL_SOCKET, libc::SO_BINDTODEVICE, interface.as_ptr().cast(), interface.len() as libc::socklen_t)
    };
    if result == 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
}

/// Times of the handshakes. The server refuses one that is not newer than the last, so they are kept on disk
/// and never go back, even if the clock does.
pub struct Stamps {
    file: Option<File>,
    last: u64,
}

impl Stamps {
    pub fn open(directory: &Path, device: &str) -> Stamps {
        let open = || {
            DirBuilder::new().recursive(true).mode(0o700).create(directory)?;
            let path = directory.join(format!("{device}.stamp"));
            OpenOptions::new().read(true).write(true).create(true).truncate(false).mode(0o600).custom_flags(libc::O_NOFOLLOW).open(path)
        };
        let file = open().inspect_err(|error| debug(format_args!("the times of the handshakes will not be kept: {error}"))).ok();
        let mut text = String::new();
        let _ = file.as_ref().map(|file| file.take(32).read_to_string(&mut text));
        let last = text.trim().parse().ok().filter(|last| *last < i64::MAX as u64).unwrap_or(0);
        Stamps { file, last }
    }

    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> u64 {
        self.last = crypto::clock().max(self.last + 1);
        if let Some(file) = &self.file {
            // Fixed width and in place, so it also works without privileges and is never half written.
            let _ = file.write_all_at(format!("{:020}\n", self.last).as_bytes(), 0);
        }
        self.last
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config;
    use std::collections::HashMap;

    fn nowhere() -> Stamps {
        Stamps { file: None, last: 0 }
    }

    #[test]
    fn a_dead_record_is_skipped_for_the_one_that_answers() {
        let mut profile = config::validate(&config::tests::sample()).unwrap();
        let server = crypto::random();
        profile.server_public_key = crypto::public_key(&server);
        let peers = HashMap::from([(crypto::public_key(&profile.private_key), 0)]);
        let silent = UdpSocket::bind("127.0.0.1:0").unwrap();
        let live = UdpSocket::bind("127.0.0.2:0").unwrap();
        let addresses = [silent.local_addr().unwrap(), live.local_addr().unwrap()];
        std::thread::spawn(move || {
            let mut buffer = [0u8; 2048];
            let (size, from) = live.recv_from(&mut buffer).unwrap();
            live.send_to(b"stray", from).unwrap();
            live.send_to(&crypto::respond(&server, &buffer[..size], &peers).unwrap().reply, from).unwrap();
        });
        let choose = |addresses: &[SocketAddr]| choose_endpoint(addresses, &profile, &mut nowhere(), Duration::from_millis(300));
        assert_eq!(choose(&addresses).unwrap().server.ip().to_string(), "127.0.0.2");
        // Nobody answers now: the first routable record is used.
        assert_eq!(choose(&addresses).unwrap().server.ip().to_string(), "127.0.0.1");
        assert!(choose(&[]).is_err());
    }

    #[test]
    fn the_socket_moves_when_its_address_is_no_longer_the_right_one() {
        let server = UdpSocket::bind("127.0.0.1:0").unwrap();
        let mut transport = Transport::connect(server.local_addr().unwrap()).unwrap();
        assert!(!transport.follow());
        transport.is_cut = true;
        assert!(transport.follow() && !transport.follow());
        // As if the kernel had chosen another address when it was connected.
        let own = std::mem::replace(&mut transport.socket, UdpSocket::bind("127.0.0.5:0").unwrap());
        transport.socket.connect(transport.server).unwrap();
        assert!(transport.follow());
        transport.socket = own;
        transport.refresh().unwrap();
        assert!(transport.socket.send(b"x").is_ok() && !transport.follow());
    }

    #[test]
    fn a_moved_server_is_found_and_several_addresses_take_turns() {
        let address = |n: u8| SocketAddr::from(([127, 0, 0, n], 9));
        assert_eq!(next_address(&[address(1), address(2)], address(1)), Some(address(2)));
        assert_eq!(next_address(&[address(1), address(2)], address(2)), Some(address(1)));
        assert_eq!(next_address(&[address(3)], address(1)), Some(address(3)));
        assert_eq!(next_address(&[address(1)], address(1)), None);
        assert_eq!(next_address(&[], address(1)), None);

        let mut profile = config::validate(&config::tests::sample()).unwrap();
        profile.host = "192.0.2.1".into();
        assert!(Finder::start(&profile, |_, _| vec![]).is_none());
        profile.host = "vpn.example".into();
        let mut finder = Finder::start(&profile, move |_, port| vec![([127, 0, 0, 3], port).into()]).unwrap();
        let end = Instant::now() + Duration::from_secs(5);
        let found = std::iter::from_fn(|| (Instant::now() < end).then(|| finder.search(address(1)))).flatten().next();
        assert_eq!(found.unwrap().server.ip().to_string(), "127.0.0.3");
        assert!(finder.search(address(1)).is_none()); // not again so soon
    }

    #[test]
    fn handshake_times_never_go_back() {
        let folder = std::env::temp_dir().join(format!("vpn4h-stamps-{}", std::process::id()));
        let mut stamps = Stamps::open(&folder, "device");
        let first = stamps.next();
        assert!(stamps.next() > first);
        let ahead = crypto::clock() + 3_600_000_000_000; // the clock was an hour ahead when this was written
        fs::write(folder.join("device.stamp"), format!("{ahead:020}\n")).unwrap();
        assert_eq!(Stamps::open(&folder, "device").next(), ahead + 1);
        assert_eq!(Stamps::open(&folder, "device").next(), ahead + 2);
        for junk in ["", "x", "99999999999999999999"] {
            fs::write(folder.join("device.stamp"), junk).unwrap();
            assert!(Stamps::open(&folder, "device").next() < ahead, "{junk}");
        }
        fs::remove_dir_all(&folder).unwrap();
    }
}

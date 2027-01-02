//! Application-only VPN: host sockets, isolated TUN and routes, SOCKS5 bridge.
//!
//! The UDP transport and the loopback listener are opened BEFORE unshare. New outbound TCP/DNS sockets
//! are opened AFTER it, on threads inside the namespace, where the TUN is the only default route.
//! No veth, host routes, host DNS changes or host firewall rules are needed.

use std::fs;
use std::io::{self, Read, Write};
use std::net::{IpAddr, Shutdown, TcpListener, TcpStream};
use std::os::fd::AsRawFd;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use vpn4hound_common::netlink::{self, Family, MAIN};
use vpn4hound_common::process::{handle_signals, is_root, wait_readable, STOP};
use vpn4hound_common::tun;
use wsbuilder::obj;

use crate::client::Client;
use crate::config::Profile;
use crate::connect::{dead_after, run, stamps, System};
use crate::names::{ask, nameservers, resolve, PUBLIC};
use crate::telemetry::{debug, say, Telemetry};
use crate::transport::{self, Finder};

const MAX_CONNECTIONS: usize = 64;
const TIMEOUT: Duration = Duration::from_secs(10);
const DNS_TIMEOUT: Duration = Duration::from_secs(4);

fn dns_servers(configured: &[IpAddr], resolv_conf: &str) -> Vec<IpAddr> {
    let mut servers = configured.to_vec();
    if servers.is_empty() {
        servers = nameservers(resolv_conf);
    }
    servers.retain(|ip| !ip.is_loopback() && !ip.is_unspecified());
    if servers.is_empty() {
        // A host-local DNS stub is unreachable in the isolated namespace. These fallback resolvers are
        // contacted ONLY through the VPN, never from the host.
        servers = PUBLIC.to_vec();
    }
    servers
}

struct Bridge {
    resolvers: Vec<IpAddr>,
    online: Arc<AtomicBool>,
    active: AtomicUsize,
}

impl Bridge {
    fn usable(&self) -> bool {
        self.online.load(Ordering::Relaxed) && !STOP.load(Ordering::Relaxed)
    }

    /// Reads the SOCKS5 request and opens its destination. `Err(None)`: already answered.
    fn open(&self, conn: &mut TcpStream) -> Result<TcpStream, Option<io::Error>> {
        let refused = |text: &str| Some(io::Error::other(text.to_string()));
        let mut head = [0u8; 2];
        conn.read_exact(&mut head)?;
        let mut methods = vec![0u8; head[1].into()];
        conn.read_exact(&mut methods)?;
        if head[0] != 5 || !methods.contains(&0) {
            conn.write_all(b"\x05\xff")?;
            return Err(None);
        }
        conn.write_all(b"\x05\x00")?;
        let mut request = [0u8; 4];
        conn.read_exact(&mut request)?;
        if request[..3] != [5, 1, 0] || !self.usable() {
            return Err(refused("VPN not connected or unsupported SOCKS command"));
        }
        let host = match request[3] {
            1 => {
                let mut raw = [0u8; 4];
                conn.read_exact(&mut raw)?;
                IpAddr::from(raw).to_string()
            }
            4 => {
                let mut raw = [0u8; 16];
                conn.read_exact(&mut raw)?;
                IpAddr::from(raw).to_string()
            }
            3 => {
                let mut length = [0u8; 1];
                conn.read_exact(&mut length)?;
                let mut name = vec![0u8; length[0].into()];
                conn.read_exact(&mut name)?;
                String::from_utf8(name).map_err(|_| refused("invalid host name"))?
            }
            _ => {
                conn.write_all(b"\x05\x08\x00\x01\0\0\0\0\0\0")?;
                return Err(None);
            }
        };
        let mut port = [0u8; 2];
        conn.read_exact(&mut port)?;
        let target = resolve(&host, &self.resolvers, |resolver, query| ask(resolver, query, DNS_TIMEOUT, |_| Ok(())))?[0].to_canonical();
        // Loopback in this namespace is not the server's or the host's loopback.
        if target.is_loopback() || target.is_unspecified() {
            return Err(refused("destination unavailable in the isolated VPN"));
        }
        let upstream = TcpStream::connect_timeout(&(target, u16::from_be_bytes(port)).into(), TIMEOUT)?;
        upstream.set_read_timeout(Some(TIMEOUT))?;
        upstream.set_write_timeout(Some(TIMEOUT))?;
        Ok(upstream)
    }

    /// Relays both ways, keeping half-closed connections, until both ends finish or the VPN goes down.
    fn relay(&self, client: TcpStream, upstream: TcpStream) -> io::Result<()> {
        let mut pair = [client, upstream];
        let mut open = [true, true];
        let mut buffer = vec![0u8; 65536];
        while open.contains(&true) && self.usable() {
            let fds = [0, 1].map(|i| if open[i] { pair[i].as_raw_fd() } else { -1 }); // poll ignores negatives
            let ready = wait_readable(fds, Duration::from_secs(1));
            for from in [0, 1] {
                if ready[from] {
                    let size = pair[from].read(&mut buffer)?;
                    if size == 0 {
                        open[from] = false;
                        pair[1 - from].shutdown(Shutdown::Write)?;
                    } else {
                        pair[1 - from].write_all(&buffer[..size])?;
                    }
                }
            }
        }
        Ok(())
    }

    fn serve(&self, mut conn: TcpStream) -> io::Result<()> {
        conn.set_nonblocking(false)?;
        conn.set_read_timeout(Some(TIMEOUT))?;
        conn.set_write_timeout(Some(TIMEOUT))?;
        match self.open(&mut conn) {
            Ok(upstream) => {
                conn.write_all(b"\x05\x00\x00\x01\0\0\0\0\0\0")?;
                self.relay(conn, upstream)
            }
            Err(None) => Ok(()),
            Err(Some(error)) => {
                conn.write_all(b"\x05\x01\x00\x01\0\0\0\0\0\0")?;
                Err(error)
            }
        }
    }

    fn accept(self: Arc<Self>, listener: TcpListener) {
        while !STOP.load(Ordering::Relaxed) {
            if !wait_readable([listener.as_raw_fd()], Duration::from_secs(1))[0] {
                continue;
            }
            let Ok((conn, _)) = listener.accept() else { continue };
            if self.active.fetch_add(1, Ordering::AcqRel) >= MAX_CONNECTIONS {
                self.active.fetch_sub(1, Ordering::AcqRel);
                continue; // dropping `conn` closes it
            }
            let slot = Slot(self.clone());
            let spawned = std::thread::Builder::new().spawn(move || {
                if let Err(error) = slot.0.serve(conn) {
                    debug(format_args!("SOCKS connection ended: {error}"));
                }
            });
            if let Err(error) = spawned {
                debug(format_args!("SOCKS connection refused: {error}"));
            }
        }
    }
}

/// Frees its connection slot even if the handler panics or its thread never starts.
struct Slot(Arc<Bridge>);

impl Drop for Slot {
    fn drop(&mut self) {
        self.0.active.fetch_sub(1, Ordering::AcqRel);
    }
}

/// No privileged work remains: serve applications as the invoking desktop user.
fn drop_privileges() -> Result<(), String> {
    let id = |name: &str| std::env::var(name).ok().and_then(|value| value.parse::<u32>().ok());
    let Some(uid) = id("SUDO_UID").filter(|uid| *uid != 0) else { return Ok(()) };
    let gid = id("SUDO_GID").unwrap_or(uid);
    // SAFETY: plain credential changes; glibc applies them to every thread.
    let done = unsafe { libc::setgroups(0, std::ptr::null()) == 0 && libc::setgid(gid) == 0 && libc::setuid(uid) == 0 };
    if done { Ok(()) } else { Err(format!("Cannot drop privileges: {}", io::Error::last_os_error())) }
}

pub fn connect(profile: &Profile, protocol: u8) -> Result<(), String> {
    if !is_root() {
        return Err("The isolated SOCKS client requires root for the TUN.".into());
    }
    let resolvers = dns_servers(&profile.dns, &fs::read_to_string("/etc/resolv.conf").unwrap_or_default());
    let mut stamps = stamps(profile);
    let transport = transport::open(profile, &mut stamps)?;
    let finder = Finder::start(profile, transport::lookup_normally); // before unshare: its thread stays in the host network
    let explain = |e: io::Error| format!("Cannot prepare the isolated SOCKS mode: {e}");
    let listener = TcpListener::bind("127.0.0.1:0").map_err(explain)?;
    listener.set_nonblocking(true).map_err(explain)?;
    let port = listener.local_addr().map_err(explain)?.port();
    // SAFETY: affects only this thread; every thread that opens VPN sockets is spawned from it later.
    if unsafe { libc::unshare(libc::CLONE_NEWNET) } != 0 {
        return Err("Cannot create isolated network; check Linux namespace support.".into());
    }
    netlink::set_link_up("lo", None).map_err(explain)?;
    let addresses: Vec<_> = [Some(profile.address), profile.address6].into_iter().flatten().collect();
    let tun = tun::open(&profile.iface, &addresses, profile.mtu)?;
    netlink::default_route(true, Family::V4, &profile.iface, MAIN, 0).map_err(explain)?;
    if profile.address6.is_some() {
        netlink::default_route(true, Family::V6, &profile.iface, MAIN, 0).map_err(explain)?;
    }
    drop_privileges()?;
    handle_signals();
    let events = Telemetry::start();
    say(format_args!("SOCKS5 proxy: 127.0.0.1:{port}"));
    let extra = obj! { "proxyPort" => port, "isolated" => true };
    let link = System { undo: None, transport, finder, stamps, tun, events: &events, extra, started: Instant::now() };
    let mut client = Client::new(profile.clone(), protocol, dead_after(), link);
    let bridge = Arc::new(Bridge { resolvers, online: client.online(), active: AtomicUsize::new(0) });
    std::thread::spawn(move || bridge.accept(listener));
    // The parent keeps our standard input open for as long as it wants the client running.
    std::thread::spawn(|| {
        let _ = io::copy(&mut io::stdin().lock(), &mut io::sink());
        STOP.store(true, Ordering::Relaxed);
    });
    run(&mut client, &STOP);
    events.close();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_stubs_are_never_used_as_resolvers() {
        let list = |servers: Vec<IpAddr>| servers.iter().map(IpAddr::to_string).collect::<Vec<_>>();
        assert_eq!(list(dns_servers(&[], "nameserver 127.0.0.53\n")), ["1.1.1.1", "9.9.9.9"]);
        assert_eq!(list(dns_servers(&[], "# x\nnameserver 192.0.2.5\nnameserver ::1\nnameserver x\n")), ["192.0.2.5"]);
        assert_eq!(list(dns_servers(&["192.0.2.9".parse().unwrap()], "nameserver 192.0.2.5\n")), ["192.0.2.9"]);
    }
}

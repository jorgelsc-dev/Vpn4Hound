//! Real TUN, policy rules, routes, crypto handshake and SOCKS listener, against a minimal in-test server.
//!
//! Run with `cli/scripts/run_integration.sh`: everything happens inside an ephemeral user+network
//! namespace, so the host's routes, DNS and services are never touched. `resolvectl` is replaced by a
//! logging stub: its D-Bus call would escape the namespace and reach the host's systemd-resolved.

use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{sleep, spawn, JoinHandle};
use std::time::{Duration, Instant};

use vpn4hound_common::crypto::{self, Key, Session};
use vpn4hound_common::net::Cidr;
use vpn4hound_common::netlink::{self, Family, Rule, MAIN};
use vpn4hound_common::tun;
use wsbuilder::{obj, Json};

fn ms(count: u64) -> Duration {
    Duration::from_millis(count)
}

fn ip(args: &str) -> String {
    let output = Command::new("ip").args(args.split_whitespace()).output().unwrap();
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn has_ipv6() -> bool {
    Path::new("/proc/sys/net/ipv6").exists()
}

fn rules() -> String {
    ip("-4 rule show") + &ip("-6 rule show")
}

/// Handshake and data plane of a server. Echoes UDP with swapped endpoints, or bridges to a TUN.
struct Server {
    port: u16,
    public: String,
    muted: Arc<AtomicBool>,
    stopped: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Server {
    fn start(client: Key, mut tun: Option<fs::File>) -> Server {
        let private: Key = crypto::random();
        let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        socket.set_read_timeout(Some(ms(5))).unwrap();
        let (muted, stopped) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)));
        let port = socket.local_addr().unwrap().port();
        let (mute, stop) = (muted.clone(), stopped.clone());
        let thread = spawn(move || {
            let mut peers = HashMap::from([(client, 0)]);
            let mut current: Option<(Session, SocketAddr)> = None;
            let mut buffer = vec![0u8; 65535];
            let mut last = Instant::now();
            while !stop.load(Ordering::Relaxed) {
                let muted = mute.load(Ordering::Relaxed);
                let mut out = Vec::new();
                if let Ok((size, from)) = socket.recv_from(&mut buffer) {
                    let data = &buffer[..size];
                    if muted {
                    } else if data[0] == crypto::MSG_INIT {
                        if let Ok(accepted) = crypto::respond(&private, data, &peers) {
                            peers.insert(accepted.peer, accepted.timestamp);
                            socket.send_to(&accepted.reply, from).unwrap();
                            current = Some((accepted.session, from));
                        }
                    } else if let Some((session, _)) = &mut current {
                        let packet = session.decrypt(data).unwrap_or_default();
                        if let Some(tun) = tun.as_mut().filter(|_| !packet.is_empty()) {
                            let _ = tun.write(&packet);
                        } else if packet.len() > 28 && packet[9] == 17 {
                            // Swapping addresses and ports keeps the IP and UDP checksums valid.
                            let mut reply = packet.clone();
                            reply[12..16].copy_from_slice(&packet[16..20]);
                            reply[16..20].copy_from_slice(&packet[12..16]);
                            reply[20..22].copy_from_slice(&packet[22..24]);
                            reply[22..24].copy_from_slice(&packet[20..22]);
                            out.push(reply);
                        }
                    }
                }
                while let Some(Ok(size)) = tun.as_mut().map(|tun| tun.read(&mut buffer)) {
                    out.push(buffer[..size].to_vec());
                }
                if last.elapsed() > ms(1000) {
                    last = Instant::now();
                    out.push(Vec::new()); // keepalive, as a real server does
                }
                if let Some((session, client)) = current.as_mut().filter(|_| !muted) {
                    for packet in out {
                        let _ = socket.send_to(&session.encrypt(&packet).unwrap(), *client);
                    }
                }
            }
        });
        Server { port, public: crypto::b64(&crypto::public_key(&private)), muted, stopped, thread: Some(thread) }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stopped.store(true, Ordering::Relaxed);
        let _ = self.thread.take().unwrap().join();
    }
}

struct Run {
    child: Child,
    states: Arc<Mutex<Vec<Json>>>,
    stderr: PathBuf,
}

impl Run {
    fn stderr(&self) -> String {
        fs::read_to_string(&self.stderr).unwrap()
    }

    fn wait(&self, status: &str, count: usize) -> Json {
        let deadline = Instant::now() + Duration::from_secs(20);
        while Instant::now() < deadline {
            let states = self.states.lock().unwrap();
            if let Some(found) = states.iter().filter(|s| s.get("status").unwrap().as_str() == Some(status)).nth(count - 1) {
                return found.clone();
            }
            drop(states);
            sleep(ms(50));
        }
        panic!("no {status:?} x{count}; states={:?}; stderr={}", self.states.lock().unwrap(), self.stderr());
    }

    fn exit_code(&mut self) -> Option<i32> {
        let deadline = Instant::now() + Duration::from_secs(15);
        while Instant::now() < deadline {
            if let Some(status) = self.child.try_wait().unwrap() {
                return status.code();
            }
            sleep(ms(20));
        }
        panic!("the client did not exit; stderr={}", self.stderr());
    }

    /// Ends it as its user would: closed lifetime pipe (SOCKS) or SIGTERM.
    fn stop(&mut self) -> Option<i32> {
        if self.child.stdin.take().is_none() {
            Command::new("kill").arg(self.child.id().to_string()).status().unwrap();
        }
        self.exit_code()
    }
}

impl Drop for Run {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

struct Lab {
    folder: PathBuf,
    private: Key,
    server: Server,
}

impl Lab {
    fn new(name: &str, tun: Option<fs::File>) -> Lab {
        let initial = fs::read_to_string("/proc/self/uid_map").unwrap().split_whitespace().eq(["0", "0", "4294967295"]);
        assert!(std::env::var("VPN4HOUND_INTEGRATION").is_ok() && !initial, "run cli/scripts/run_integration.sh");
        ip("link set lo up");
        let folder = std::env::temp_dir().join(format!("vpn4h-integration-{}-{name}", std::process::id()));
        fs::create_dir_all(folder.join("bin")).unwrap();
        let stub = folder.join("bin/resolvectl");
        fs::write(&stub, format!("#!/bin/sh\necho \"$@\" >> {}\n", folder.join("resolvectl.log").display())).unwrap();
        fs::set_permissions(&stub, fs::Permissions::from_mode(0o755)).unwrap();
        let private = crypto::random();
        Lab { folder, private, server: Server::start(crypto::public_key(&private), tun) }
    }

    fn resolvectl(&self) -> String {
        fs::read_to_string(self.folder.join("resolvectl.log")).unwrap_or_default()
    }

    fn journal(&self) -> PathBuf {
        self.folder.join("run/undo.json")
    }

    fn cleanup(&self) {
        let mut command = Command::new(env!("CARGO_BIN_EXE_vpn4hound-cli"));
        command.arg("--cleanup").env("PATH", self.folder.join("bin")).env("VPN4HOUND_TEST_JOURNAL", self.journal());
        assert!(command.stderr(Stdio::null()).status().unwrap().success());
    }

    fn run(&self, dead: u32, socks: bool) -> Run {
        let profile = obj! {
            "server" => format!("127.0.0.1:{}", self.server.port), "server_public_key" => self.server.public.as_str(),
            "private_key" => crypto::b64(&self.private), "address" => "10.77.0.2/24", "mtu" => 1380, "iface" => "vpn4h1",
            "dns" => if socks { Json::Array(vec!["10.77.0.1".into()]) } else { Json::array() },
        };
        let path = self.folder.join("peer.json");
        fs::write(&path, profile.dump()).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        let stderr = self.folder.join("stderr.log");
        let mut command = Command::new(env!("CARGO_BIN_EXE_vpn4hound-cli"));
        command.arg("--verbose").arg(&path).arg(if socks { "--socks" } else { "--serve=40000,5353/udp" });
        // PATH holds only the resolvectl stub: the client must not need iproute2 or any other tool.
        command.env("PATH", self.folder.join("bin")).env_remove("SUDO_UID");
        command.env("VPN4HOUND_TEST_DEAD", dead.to_string()).env("VPN4HOUND_TEST_JOURNAL", self.journal());
        command.env("VPN4HOUND_TEST_STATE", self.folder.join("state"));
        command.stdin(if socks { Stdio::piped() } else { Stdio::null() });
        command.stdout(Stdio::piped()).stderr(fs::File::create(&stderr).unwrap());
        let mut child = command.spawn().unwrap();
        let states = Arc::new(Mutex::new(Vec::new()));
        let (output, seen) = (child.stdout.take().unwrap(), states.clone());
        spawn(move || {
            for line in BufReader::new(output).lines().map_while(Result::ok) {
                if let Some(state) = line.strip_prefix("VPN4HOUND_CLIENT_STATE ") {
                    seen.lock().unwrap().push(Json::parse(state).unwrap());
                }
            }
        });
        Run { child, states, stderr }
    }
}

impl Drop for Lab {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.folder);
        if !std::thread::panicking() {
            assert!(!rules().contains("51820") && !rules().contains("prohibit"), "routing left behind");
        }
    }
}

fn udp_echo(size: usize) -> bool {
    let socket = UdpSocket::bind("0.0.0.0:0").unwrap();
    socket.set_read_timeout(Some(ms(3000))).unwrap();
    socket.connect("198.51.100.7:7").unwrap(); // not local: must travel through the tunnel
    let payload = vec![b'x'; size];
    socket.send(&payload).unwrap();
    let mut buffer = vec![0u8; 65535];
    let received = socket.recv(&mut buffer).unwrap();
    buffer[..received] == payload
}

fn ipv6_error() -> Option<ErrorKind> {
    UdpSocket::bind("[::]:0").and_then(|socket| socket.connect("[2001:db8::1]:53")).err().map(|e| e.kind())
}

#[test]
#[ignore = "needs a disposable namespace: scripts/run_integration.sh"]
fn full_tunnel_handshake_traffic_and_cleanup() {
    let lab = Lab::new("full", None);
    let mut run = lab.run(180, false);
    run.wait("connected", 1);
    assert!(rules().contains("iif lo lookup 51820"));
    assert!(ip("-4 route show table 51820").contains("default dev vpn4h1"));
    assert!(rules().contains("ipproto udp sport 5353 lookup main") && rules().contains("ipproto tcp sport 40000 lookup main"));
    let reserved = || fs::read_to_string("/proc/sys/net/ipv4/ip_local_reserved_ports").unwrap();
    assert_eq!(reserved(), "5353\n");
    assert!(udp_echo(4) && udp_echo(1380 - 28)); // the second one fills the MTU
    if has_ipv6() {
        assert!(rules().contains("iif lo prohibit"));
        assert_eq!(ipv6_error(), Some(ErrorKind::PermissionDenied)); // blocked by our rule, not merely unrouted
    }
    assert!(lab.resolvectl().contains("dns vpn4h1 1.1.1.1 9.9.9.9"));
    assert_eq!(fs::metadata(lab.journal()).unwrap().permissions().mode() & 0o777, 0o600);
    assert_eq!(run.stop(), Some(0));
    assert_eq!(run.wait("stopped", 1).get("fullTunnel"), Some(&Json::Bool(true)));
    if has_ipv6() {
        assert_eq!(ipv6_error(), Some(ErrorKind::NetworkUnreachable)); // back to the namespace's own routing
    }
    assert!(!ip("-br link show").contains("vpn4h1") && !lab.journal().exists());
    assert!(lab.resolvectl().contains("revert vpn4h1"));
    let log = fs::read_to_string(lab.folder.join("state/client.log")).unwrap();
    assert!(log.contains("Z VPN connected\n") && log.contains(r#"VPN4HOUND_CLIENT_STATE {"schema": 1, "status": "stopped""#), "{log}");
    assert_eq!((reserved().as_str(), fs::read_dir(lab.folder.join("state")).unwrap().count()), ("\n", 2)); // and the time of the handshake
}

#[test]
#[ignore = "needs a disposable namespace: scripts/run_integration.sh"]
fn without_systemd_resolved_the_resolver_changes_until_the_end() {
    let lab = Lab::new("resolver", None);
    let resolver = || fs::read_to_string("/etc/resolv.conf").unwrap_or_default();
    let original = resolver();
    let is_local = original.lines().filter(|line| line.starts_with("nameserver")).all(|line| line.contains(" 127.")) && original.contains("nameserver");
    fs::write(lab.folder.join("bin/resolvectl"), "#!/bin/sh\nexit 1\n").unwrap();
    let mut run = lab.run(180, false);
    run.wait("connected", 1);
    if is_local || !Path::new("/etc/resolv.conf").exists() {
        assert_eq!(resolver(), original);
    } else {
        assert!(resolver().contains("nameserver 1.1.1.1") && fs::write("/etc/resolv.conf", "").is_err());
        run.child.kill().unwrap(); // no cleanup can run
        run.child.wait().unwrap();
        run = lab.run(180, false);
        run.wait("connected", 1);
    }
    assert_eq!(run.stop(), Some(0));
    assert_eq!(resolver(), original);
}

#[test]
#[ignore = "needs a disposable namespace: scripts/run_integration.sh"]
fn link_loss_keeps_routes_and_reconnects() {
    let lab = Lab::new("loss", None);
    let mut run = lab.run(3, false);
    run.wait("connected", 1);
    lab.server.muted.store(true, Ordering::Relaxed);
    run.wait("reconnecting", 1);
    assert!(rules().contains("iif lo lookup 51820")); // no fallback to the plain Internet while down
    lab.server.muted.store(false, Ordering::Relaxed);
    run.wait("connected", 2);
    assert!(udp_echo(4));
    Command::new("kill").args(["-HUP", &run.child.id().to_string()]).status().unwrap(); // a closed terminal
    assert_eq!(run.exit_code(), Some(0));
    assert!(!lab.journal().exists());
}

#[test]
#[ignore = "needs a disposable namespace: scripts/run_integration.sh"]
fn leftovers_of_a_killed_run_are_repaired() {
    let lab = Lab::new("killed", None);
    let mut first = lab.run(180, false);
    first.wait("connected", 1);
    let mut rival = lab.run(180, false);
    assert_eq!(rival.exit_code(), Some(1));
    assert!(rival.stderr().contains("is active") && rules().contains("iif lo lookup 51820"));
    first.child.kill().unwrap(); // no cleanup can run
    first.child.wait().unwrap();
    assert!(rules().contains("iif lo lookup 51820") && lab.journal().exists());
    // Without the interface the traffic is discarded; it does not leave outside the VPN.
    assert!(ip("route get 198.51.100.7").contains("dev lo table 51820"), "{}", ip("route get 198.51.100.7"));
    lab.cleanup();
    assert!(!rules().contains("51820") && !lab.journal().exists() && ip("route show table all").matches("51820").count() == 0);
    let mut third = lab.run(180, false);
    third.wait("connected", 1);
    third.child.kill().unwrap();
    third.child.wait().unwrap();
    let mut second = lab.run(180, false);
    second.wait("connected", 1);
    assert!(second.stderr().contains("Removed routing left by a previous run"));
    assert_eq!(rules().matches("lookup 51820").count(), 3); // one set, not two
    assert!(udp_echo(4));
    assert_eq!(second.stop(), Some(0));
}

#[test]
#[ignore = "needs a disposable namespace: scripts/run_integration.sh"]
fn an_existing_interface_or_policy_is_left_untouched() {
    let lab = Lab::new("existing", None);
    ip("link add vpn4h1 type veth peer name other0");
    ip("addr add 10.99.0.1/24 dev vpn4h1");
    let mut run = lab.run(180, false);
    assert_eq!(run.exit_code(), Some(1));
    assert!(run.stderr().contains("already exists"));
    assert!(ip("-o addr show dev vpn4h1").contains("10.99.0.1/24"));
    ip("link del vpn4h1");
    ip("rule add pref 2 iif lo lookup 100");
    let mut run = lab.run(180, false);
    assert_eq!(run.exit_code(), Some(1));
    assert!(run.stderr().contains("already in use") && rules().contains("lookup 100"));
    ip("rule del pref 2");
}

#[test]
#[ignore = "needs a disposable namespace: scripts/run_integration.sh"]
fn netlink_matches_iproute2() {
    let _lab = Lab::new("netlink", None);
    ip("link add nl0 type veth peer name nl1");
    ip("link set nl1 up");
    netlink::add_address("nl0", Cidr::parse("10.88.0.2/24").unwrap()).unwrap();
    netlink::set_link_up("nl0", Some(1400)).unwrap();
    assert!(ip("-o addr show dev nl0").contains("10.88.0.2/24") && ip("link show nl0").contains("mtu 1400"));
    let change = |add| {
        netlink::default_route(add, Family::V4, "nl0", 51820, 0)?;
        let rule = |priority, table| Rule::new(Family::V4, priority, table);
        Rule { to: Cidr::parse("192.0.2.44"), ..rule(1, Some(MAIN)) }.set(add)?;
        rule(2, Some(51820)).set(add)?;
        rule(3, None).set(add)?;
        Rule { from: Cidr::parse("0.0.0.0/32"), ..rule(4, Some(51820)) }.set(add)?;
        Rule { sport: Some((6, 1, 32767)), ..rule(5, Some(MAIN)) }.set(add)?;
        Rule { skip_default: true, ..rule(6, Some(MAIN)) }.set(add)
    };
    change(true).unwrap();
    for line in [
        "1:\tfrom all to 192.0.2.44 iif lo lookup main", "2:\tfrom all iif lo lookup 51820", "3:\tfrom all iif lo prohibit",
        "4:\tfrom 0.0.0.0 iif lo lookup 51820", "5:\tfrom all iif lo ipproto tcp sport 1-32767 lookup main",
        "6:\tfrom all iif lo lookup main suppress_prefixlength 0",
    ] {
        assert!(rules().contains(line), "{line}");
    }
    assert_eq!(ip("route show table 51820").trim(), "default dev nl0 scope link");
    assert!(netlink::rules(Family::V4).unwrap().contains(&(2, 51820)));
    assert_eq!(netlink::route_count(Family::V4, 51820).unwrap(), 1);
    let again = Rule::new(Family::V4, 2, Some(51820)).set(true).unwrap_err();
    assert_eq!(again.kind(), ErrorKind::AlreadyExists); // never replaces an existing entry
    change(false).unwrap();
    assert_eq!(netlink::route_count(Family::V4, 51820).unwrap(), 0);
    ip("link del nl0");
}

/// TCP echo and a DNS answering every name with 10.77.0.1, both on the server side of the tunnel.
fn serve_local_services() {
    let tcp = TcpListener::bind("10.77.0.1:8080").unwrap();
    spawn(move || {
        for conn in tcp.incoming().flatten() {
            spawn(move || {
                let mut data = Vec::new(); // answers only after the client half-closes
                (&conn).read_to_end(&mut data).unwrap();
                (&conn).write_all(&data).unwrap();
            });
        }
    });
    let dns = UdpSocket::bind("10.77.0.1:53").unwrap();
    spawn(move || {
        let mut query = [0u8; 512];
        while let Ok((size, from)) = dns.recv_from(&mut query) {
            let mut reply = [&query[..2], b"\x81\x80\0\x01\0\x01\0\0\0\0", &query[12..size]].concat();
            reply.extend_from_slice(b"\xc0\x0c\0\x01\0\x01\0\0\0\x3c\0\x04\x0a\x4d\0\x01");
            dns.send_to(&reply, from).unwrap();
        }
    });
}

fn socks_connect(port: u16) -> Option<TcpStream> {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).ok()?;
    stream.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
    stream.write_all(b"\x05\x01\0").ok()?;
    let mut hello = [0u8; 2];
    stream.read_exact(&mut hello).ok().filter(|_| hello == [5, 0])?;
    stream.write_all(b"\x05\x01\0\x03\x09echo.test\x1f\x90").ok()?;
    let mut reply = [0u8; 10];
    stream.read_exact(&mut reply).ok().filter(|_| reply[1] == 0).map(|_| stream)
}

#[test]
#[ignore = "needs a disposable namespace: scripts/run_integration.sh"]
fn socks_remote_dns_limit_link_loss_and_parent_exit() {
    let server_tun = tun::open("srv0", &[Cidr::parse("10.77.0.1/24").unwrap()], 1380).unwrap();
    let lab = Lab::new("socks", Some(server_tun));
    serve_local_services();
    let mut run = lab.run(3, true);
    let port = run.wait("connected", 1).get("proxyPort").unwrap().as_i64().unwrap() as u16;

    let mut stream = socks_connect(port).expect("SOCKS connection"); // the name is resolved by the server-side DNS
    let sent: Vec<u8> = (0..300_000u32).map(|n| n as u8).collect();
    stream.write_all(&sent).unwrap();
    stream.shutdown(Shutdown::Write).unwrap();
    let mut received = Vec::new();
    stream.read_to_end(&mut received).unwrap();
    assert!(received == sent, "{} of {} bytes came back", received.len(), sent.len());

    let idle: Vec<_> = (0..64).map(|_| TcpStream::connect(("127.0.0.1", port)).unwrap()).collect();
    sleep(ms(500));
    let mut extra = TcpStream::connect(("127.0.0.1", port)).unwrap();
    extra.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    assert!(!matches!(extra.read(&mut [0u8; 1]), Ok(1..))); // the 65th concurrent connection is dropped
    drop(idle);

    lab.server.muted.store(true, Ordering::Relaxed);
    run.wait("reconnecting", 1);
    assert!(socks_connect(port).is_none()); // no SOCKS service while the VPN is down
    lab.server.muted.store(false, Ordering::Relaxed);
    run.wait("connected", 2);
    assert!((0..20).any(|_| socks_connect(port).is_some() || { sleep(ms(200)); false }));
    assert_eq!(run.stop(), Some(0)); // closing the lifetime pipe stops the client
}

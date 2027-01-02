//! The real programs together: a panel that starts the VPN server and MITM, and a client that reaches a small
//! "Internet" through them. Everything lives in disposable namespaces: run `server/scripts/run_integration.sh`.

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream, UdpSocket};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::thread::{sleep, spawn};
use std::time::{Duration, Instant};

use vpn4hound_server::files::{flag, int, items, text};
use vpn4hound_server::mitm::ca::{self, Ca};
use vpn4hound_server::tunnel::network::inside;
use vpn4hound_server::Res;
use wsbuilder::http3_client::Http3Client;
use wsbuilder::pki::{CertificateAuthority, IssueOptions};
use wsbuilder::tls::{self, TlsClientConfig};
use wsbuilder::x509::CertificateTrust;
use wsbuilder::{obj, Json};

const CLIENT: &str = "test-client";
const INTERNET: &str = "test-internet";
const SITE: &str = "198.18.0.2";
const BYPASSED: &str = "198.18.0.3";
const PANEL: &str = "127.0.0.1:8765";
const SOON: Duration = Duration::from_secs(4);

fn sh(command: &str) -> String {
    let words: Vec<&str> = command.split_whitespace().collect();
    let output = Command::new(words[0]).args(&words[1..]).output().unwrap();
    assert!(output.status.success(), "{command}: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap()
}

fn wait<T>(what: &str, mut check: impl FnMut() -> Option<T>) -> T {
    let end = Instant::now() + Duration::from_secs(20);
    loop {
        if let Some(found) = check() {
            return found;
        }
        assert!(Instant::now() < end, "never happened: {what}");
        sleep(Duration::from_millis(50));
    }
}

/// A child that ends with its test.
struct Program(Child);

impl Program {
    fn stop(&mut self) {
        // SAFETY: our own child, not reaped yet.
        unsafe { libc::kill(self.0.id() as i32, libc::SIGTERM) };
        self.0.wait().unwrap();
    }
}

impl Drop for Program {
    fn drop(&mut self) {
        if matches!(self.0.try_wait(), Ok(None)) {
            self.stop();
        }
    }
}

/// Client and server are joined by one cable, server and Internet by another.
fn build_network() {
    let is_disposable = std::env::var("VPN4HOUND_INTEGRATION").is_ok()
        && !fs::read_to_string("/proc/self/uid_map").unwrap().split_whitespace().eq(["0", "0", "4294967295"]);
    assert!(is_disposable, "run server/scripts/run_integration.sh");
    for command in [
        "ip link set lo up", "ip netns add test-client", "ip netns add test-internet",
        "ip link add test-lan0 type veth peer name test-lan1", "ip link set test-lan1 netns test-client",
        "ip addr add 192.0.2.1/29 dev test-lan0", "ip link set test-lan0 up", "ip -n test-client link set lo up",
        "ip -n test-client addr add 192.0.2.2/29 dev test-lan1", "ip -n test-client link set test-lan1 up",
        "ip -n test-client route add default via 192.0.2.1",
        "ip link add test-wan0 type veth peer name test-wan1", "ip link set test-wan1 netns test-internet",
        "ip addr add 198.18.0.1/29 dev test-wan0", "ip link set test-wan0 up", "ip route add default via 198.18.0.2",
        "ip -n test-internet link set lo up", "ip -n test-internet addr add 198.18.0.2/29 dev test-wan1",
        "ip -n test-internet addr add 198.18.0.3/29 dev test-wan1", "ip -n test-internet link set test-wan1 up",
        "ip -n test-internet route add 192.0.2.0/29 via 198.18.0.1",
    ] {
        sh(command);
    }
}

fn remove_network() {
    for command in ["netns del test-client", "netns del test-internet", "link del test-lan0", "link del test-wan0"] {
        let _ = Command::new("ip").args(command.split(' ')).stderr(Stdio::null()).status();
    }
}

fn answer(mut stream: impl Read + Write) {
    let mut buffer = [0; 4096];
    if stream.read(&mut buffer).unwrap_or(0) > 0 {
        let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 7\r\nSet-Cookie: id=PRIVATE\r\nConnection: close\r\n\r\nreached");
    }
}

/// Plain HTTP on 8000, HTTPS on two addresses, and a DNS server that knows one answer.
fn start_internet(authority: &CertificateAuthority) {
    let listen = |address: &str| inside(INTERNET, || TcpListener::bind(address).map_err(|e| e.to_string())).unwrap();
    let http = listen("198.18.0.2:8000");
    spawn(move || http.incoming().flatten().for_each(answer));
    for (address, name) in [(SITE, "site.test"), (BYPASSED, "bypass.test")] {
        let options = IssueOptions { dns_names: vec![name.into()], ..IssueOptions::default() };
        let config = Arc::new(authority.issue_with(name, &options).unwrap().server_config(&["http/1.1".into()], None));
        let https = listen(&format!("{address}:443"));
        spawn(move || {
            for socket in https.incoming().flatten() {
                let config = config.clone();
                spawn(move || tls::accept(socket, config).map(answer));
            }
        });
    }
    let dns = inside(INTERNET, || UdpSocket::bind("198.18.0.2:53").map_err(|e| e.to_string())).unwrap();
    spawn(move || {
        let mut query = [0; 512];
        while let Ok((size, from)) = dns.recv_from(&mut query) {
            let end = 12 + query[12..].iter().position(|byte| *byte == 0).unwrap() + 5;
            let reply = [&query[..2], &[0x81, 0x80, 0, 1, 0, 1, 0, 0, 0, 0], &query[12..end.min(size)], &[0xc0, 12, 0, 1, 0, 1, 0, 0, 0, 60, 0, 4, 93, 184, 216, 34]].concat();
            let _ = dns.send_to(&reply, from);
        }
    });
}

struct Lab {
    folder: PathBuf,
    /// Where the client runs: its own network, or that of the server.
    client: Option<&'static str>,
}

impl Lab {
    fn program(&self, name: &str) -> Command {
        // The client is built next to the server.
        let mut command = Command::new(Path::new(env!("CARGO_BIN_EXE_vpn4hound-server")).with_file_name(name));
        // Only what the programs may need. The real resolvectl would reach the services of the computer.
        command.env("PATH", self.folder.join("bin")).env_remove("SUDO_UID").env("VPN4HOUND_NO_UPDATE_CHECK", "1");
        command.env("VPN4HOUND_TEST_STATE", self.folder.join("state"));
        command
    }

    fn server(&self, arguments: &str) -> String {
        let output = self.program("vpn4hound-server").args(arguments.split_whitespace()).output().unwrap();
        assert!(output.status.success(), "{arguments}: {}", String::from_utf8_lossy(&output.stderr));
        String::from_utf8(output.stdout).unwrap()
    }

    /// Runs `work` where the applications of the client are.
    fn as_client<T: Send>(&self, work: impl FnOnce() -> Res<T> + Send) -> Res<T> {
        match self.client {
            Some(namespace) => inside(namespace, work),
            None => work(),
        }
    }

    fn get_http(&self) -> Res<String> {
        self.as_client(|| request(connect("198.18.0.2:8000", SOON)?, "GET /page HTTP/1.1\r\nHost: plain.test\r\n\r\n"))
    }

    /// The common name of who signed the certificate that the client got, and the answer.
    fn get_https(&self, address: &str, name: &str, trust: CertificateTrust) -> Res<String> {
        let config = TlsClientConfig { trust: Some(Arc::new(trust)), ..TlsClientConfig::default() }.alpn(&["http/1.1"]);
        self.as_client(|| {
            let stream = tls::connect(connect(&format!("{address}:443"), SOON)?, name, config).map_err(|e| e.to_string())?;
            request(stream, &format!("GET /secret HTTP/1.1\r\nHost: {name}\r\nCookie: id=PRIVATE\r\n\r\n"))
        })
    }

    fn resolve(&self, server: &str, name: &str) -> Res<Vec<u8>> {
        self.ask(server, name, 1).map(|answer| answer[answer.len() - 4..].to_vec())
    }

    /// The whole answer about the records of `kind`.
    fn ask(&self, server: &str, name: &str, kind: u8) -> Res<Vec<u8>> {
        let name: Vec<u8> = name.split('.').flat_map(|label| [&[label.len() as u8], label.as_bytes()].concat()).collect();
        let query = [&b"\x12\x34\x01\0\0\x01\0\0\0\0\0\0"[..], &name, &[0, 0, kind, 0, 1]].concat();
        self.as_client(|| {
            let socket = UdpSocket::bind("0.0.0.0:0").map_err(|e| e.to_string())?;
            socket.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            socket.send_to(&query, (server, 53)).map_err(|e| e.to_string())?;
            let mut answer = vec![0; 512];
            let size = socket.recv(&mut answer).map_err(|e| e.to_string())?;
            answer.truncate(size);
            Ok(answer)
        })
    }
}

impl Drop for Lab {
    fn drop(&mut self) {
        if std::thread::panicking() {
            for name in ["vpn.log", "mitm.log", "web.ndjson"] {
                eprintln!("== {name}\n{}", fs::read_to_string(self.folder.join("home/logs").join(name)).unwrap_or_default());
            }
            eprintln!("== client\n{}", fs::read_to_string(self.folder.join("client.log")).unwrap_or_default());
        }
        let _ = fs::remove_dir_all(&self.folder);
        remove_network();
    }
}

fn connect(address: &str, timeout: Duration) -> Res<TcpStream> {
    let socket = TcpStream::connect_timeout(&address.parse().unwrap(), timeout).map_err(|e| e.to_string())?;
    socket.set_read_timeout(Some(timeout)).unwrap();
    Ok(socket)
}

fn request(mut stream: impl Read + Write, head: &str) -> Res<String> {
    stream.write_all(head.as_bytes()).map_err(|e| e.to_string())?;
    let (mut answer, mut buffer) = (Vec::new(), [0; 65536]);
    while let Ok(size @ 1..) = stream.read(&mut buffer) {
        answer.extend_from_slice(&buffer[..size]);
    }
    if answer.is_empty() { Err("no answer".into()) } else { String::from_utf8(answer).map_err(|e| e.to_string()) }
}

struct Panel {
    token: String,
}

impl Panel {
    fn call(&self, method: &str, path: &str, body: &str) -> Json {
        let head = format!(
            "{method} {path} HTTP/1.1\r\nHost: {PANEL}\r\nAuthorization: Bearer {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
            self.token, body.len()
        );
        let answer = request(connect(PANEL, 5 * SOON).unwrap(), &head).unwrap();
        let (head, body) = answer.split_once("\r\n\r\n").unwrap();
        assert!(head.starts_with("HTTP/1.1 200"), "{method} {path}: {answer}");
        Json::parse(body).unwrap()
    }

    fn get(&self, path: &str) -> Json {
        self.call("GET", path, "")
    }

    fn post(&self, path: &str, body: &str) -> Json {
        self.call("POST", path, body)
    }
}

fn scenario(client: Option<&'static str>) {
    build_network();
    let folder = std::env::temp_dir().join(format!("vpn4h-server-{}", std::process::id()));
    fs::create_dir_all(folder.join("bin")).unwrap();
    for name in ["ip", "iptables", "ip6tables"] {
        let found = ["/usr/sbin", "/sbin", "/usr/bin", "/bin"].iter().map(|dir| Path::new(dir).join(name)).find(|path| path.exists());
        if let Some(found) = found {
            std::os::unix::fs::symlink(found, folder.join("bin").join(name)).unwrap();
        }
    }
    std::os::unix::fs::symlink("/bin/true", folder.join("bin/resolvectl")).unwrap();
    for (variable, name) in [("VPN4HOUND_HOME", "home"), ("VPN4HOUND_RUN", "run"), ("VPN4HOUND_DATA", "data")] {
        std::env::set_var(variable, folder.join(name));
    }
    let lab = Lab { folder, client };
    let before = || (sh("ip rule show"), sh("ip route show"), fs::read_to_string("/proc/sys/net/ipv4/ip_forward").unwrap(), sh("iptables-save -t nat"));
    let untouched = before();

    let internet = CertificateAuthority::create("Test Internet CA").unwrap();
    start_internet(&internet);
    let internet_ca = lab.folder.join("internet.pem");
    fs::write(&internet_ca, internet.certificate_pem()).unwrap();

    let mut panel_program = Program(lab.program("vpn4hound-server").stdout(Stdio::piped()).spawn().unwrap());
    let mut first = String::new();
    // Nobody reads the rest: the panel must not mind.
    BufReader::new(panel_program.0.stdout.take().unwrap()).read_line(&mut first).unwrap();
    let panel = Panel { token: first.trim().split_once("?token=").unwrap().1.into() };

    panel.post("/api/manage/init", r#"{"listen": "192.0.2.1:51821"}"#);
    panel.post("/api/manage/peers", r#"{"name": "phone", "endpoint": "192.0.2.1:51821"}"#);
    panel.post("/api/manage/dns", r#"{"document": {"enabled": true, "upstreams": ["198.18.0.2"]}}"#);
    let scope = obj! { "domains" => vec![Json::from("site.test")], "retain_bodies" => true, "upstream_cafile" => internet_ca.to_string_lossy().into_owned() };
    panel.post("/api/manage/mitm", &scope.dump());
    panel.post("/api/manage/services/vpn/start", "{}");
    let vpn = |field: &str| panel.get("/api/manage/state").get("services").unwrap().get("vpn").unwrap().get(field).cloned().unwrap();
    let namespace = wait("the server is ready", || vpn("networkNamespace").as_str().map(String::from));
    assert_eq!((sh("ip rule show"), sh("ip route show").contains("198.18.0.0/29")), (untouched.0.clone(), true));

    let log = fs::File::create(lab.folder.join("client.log")).unwrap();
    let profile = lab.folder.join("home/peers/phone.json");
    let mut command = lab.program("vpn4hound-cli");
    if let Some(namespace) = client {
        let program = command.get_program().to_owned();
        command = Command::new("ip");
        command.args(["netns", "exec", namespace]).arg(program).env("VPN4HOUND_NO_UPDATE_CHECK", "1").env_remove("SUDO_UID");
        command.env("VPN4HOUND_TEST_STATE", lab.folder.join("state"));
    }
    let mut phone = Program(command.arg(&profile).stdout(log.try_clone().unwrap()).stderr(log).spawn().unwrap());
    wait("the client connects", || vpn("peers").at(0).filter(|peer| flag(peer, "online")).map(drop));

    // Who was connected to the computer of the client, for example by SSH, stays so.
    if client.is_some() {
        let service = lab.as_client(|| TcpListener::bind("0.0.0.0:22").map_err(|e| e.to_string())).unwrap();
        spawn(move || service.incoming().flatten().for_each(answer));
        assert!(inside(INTERNET, || request(connect("192.0.2.2:22", SOON)?, "hello")).unwrap().ends_with("reached"));
    }

    // Without MITM.
    wait("plain HTTP through the tunnel", || lab.get_http().ok().filter(|answer| answer.ends_with("reached")));
    let own = lab.resolve("10.77.0.1", "phone.vpn4hound.internal").unwrap();
    assert_eq!((own, lab.resolve("10.77.0.1", "example.com").unwrap()), (vec![10, 77, 0, 2], vec![93, 184, 216, 34]));
    assert!(lab.get_https(SITE, "site.test", internet.trust()).unwrap().ends_with("reached"));

    // The panel: by its name inside the VPN, and nowhere else but the loopback.
    let name = "vpn.internal";
    let own = "10.77.0.1";
    assert_eq!(lab.resolve(own, name).unwrap(), vec![10, 77, 0, 1]);
    let panel_ca = || CertificateTrust::from_pem(&fs::read_to_string(lab.folder.join("home/panel-tls/ca.pem")).unwrap());
    let quic = |host: &str, path: &str, token: &str| lab.as_client(|| {
        let config = TlsClientConfig { trust: Some(Arc::new(panel_ca())), ..TlsClientConfig::default() }.alpn(&["h3"]);
        let mut client = Http3Client::new(own, 443, config).with_server_name(name).with_timeout(SOON);
        client.authority = host.to_string();
        let sign = format!("Bearer {token}");
        let signed = [("authorization", sign.as_str())];
        let answer = client.request("GET", path, if token.is_empty() { &[] } else { &signed }, b"", None).map_err(|e| format!("{e:?}"))?;
        client.close();
        Ok((answer.status, answer.text()))
    });
    let page = wait("the panel answers in the tunnel", || quic(name, "/", "").ok());
    assert_eq!(page.0, 401, "{}", page.1);
    let plain = |host: &str| lab.as_client(|| request(connect("10.77.0.1:80", SOON)?, &format!("GET /?code=abc HTTP/1.1\r\nHost: {host}\r\n\r\n"))).unwrap();
    for host in [name, own] {
        let answer = plain(host);
        assert!(answer.starts_with("HTTP/1.1 308") && answer.contains(&format!("https://{name}/?code=abc\r\n")), "{answer}");
    }
    assert_eq!(quic(own, "/", "").unwrap().0, 403, "not by its address");
    assert!(connect("192.0.2.1:8765", SOON).is_err(), "not from the network of the server");
    // The panel sees the network of the computer, not that of the VPN.
    let (status, report) = quic(name, "/api/manage/diagnostics", &panel.token).unwrap();
    assert!(status == 200 && !report.contains("default route now uses"), "{status} {report}");
    // TCP too, for browsers that do not use HTTP/3 with a private CA. The operator may close it, and the HTTPS record (65) follows.
    let announces_http2 = || lab.ask(own, name, 65).unwrap().windows(3).any(|part| part == b"\x02h2");
    let page = wait("TCP answers", || lab.get_https(own, name, panel_ca()).ok());
    assert!(page.starts_with("HTTP/1.1 401") && announces_http2(), "{page}");
    panel.post("/api/manage/web", r#"{"tunnel_http3_only": true}"#);
    wait("the DNS announces only HTTP/3", || (!announces_http2()).then_some(()));
    wait("TCP is closed", || lab.as_client(|| connect("10.77.0.1:443", SOON)).is_err().then_some(()));
    wait("HTTP/3 stays", || quic(name, "/", "").ok());

    // With it.
    panel.post("/api/manage/services/mitm/start", "{}");
    let rules = || sh(&format!("ip netns exec {namespace} iptables-save -t nat"));
    wait("the redirection is in place", || rules().contains("REDIRECT").then_some(()));
    let own_ca = Ca::open(&ca::dir()).unwrap();
    let ours = || own_ca.authority.trust();
    assert!(lab.get_https(SITE, "site.test", ours()).unwrap().ends_with("reached"));
    assert!(lab.get_https(BYPASSED, "bypass.test", ours()).is_err());
    assert!(lab.get_https(BYPASSED, "bypass.test", internet.trust()).unwrap().ends_with("reached"));
    assert!(lab.get_http().unwrap().ends_with("reached"));
    let rows = wait("the requests are stored", || {
        let rows = items(&panel.get("/api/mitm-requests"), "rows").to_vec();
        (rows.len() >= 2).then_some(rows)
    });
    let secret = rows.iter().find(|row| text(row, "url") == "https://site.test/secret").unwrap();
    let detail = panel.get(&format!("/api/mitm-requests/{}", int(secret, "id", 0)));
    assert!(int(secret, "status", 0) == 200 && text(detail.get("responseBody").unwrap(), "text") == "reached" && !detail.dump().contains("PRIVATE"));
    assert!(rows.iter().any(|row| text(row, "url").ends_with("/page")) && !rows.iter().any(|row| text(row, "url").contains("bypass")));
    let coverage = panel.get("/api/coverage");
    let count = |name: &str| int(coverage.get("counts").unwrap(), name, 0);
    assert!(count("tlsDecrypted") >= 1 && count("tlsEncrypted") >= 1, "{}", coverage.dump());

    // What the panel says about it.
    let packets = wait("the packets are stored", || {
        let found = panel.get("/api/packets?host=site.test");
        (!items(&found, "rows").is_empty()).then_some(found)
    });
    assert!(packets.dump().contains("10.77.0.2"));
    let report = panel.get("/api/manage/diagnostics");
    assert!(items(&report, "checks").iter().all(|check| text(check, "level") != "error"), "{}", report.dump_indent(1));
    assert!(lab.server("status").contains("online   phone"));
    assert!(lab.server("mitm log").contains("https://site.test/secret"));

    // The server changes its connection to the Internet, and the client its address.
    for (old, new) in [("test-wan0", "test-wan2"), ("test-wan2", "test-wan0")] {
        for command in [format!("ip link set {old} down"), format!("ip link set {old} name {new}"), format!("ip link set {new} up"), format!("ip route add default via 198.18.0.2 dev {new}")] {
            sh(&command);
        }
        wait("the server follows its connection", || sh("iptables-save -t nat").contains(&format!("-o {new} ")).then(|| lab.get_http().ok()).flatten());
    }
    if client.is_some() {
        for command in ["addr del 192.0.2.2/29 dev test-lan1", "addr add 192.0.2.3/29 dev test-lan1", "route add default via 192.0.2.1 dev test-lan1"] {
            sh(&format!("ip -n test-client {command}"));
        }
        wait("the client follows its address", || lab.get_http().ok());
        wait("the panel shows it", || vpn("peers").dump().contains("192.0.2.3").then_some(()));
    }

    // A firewall reload removes our rules, and an inspection that dies cannot remove its own.
    for table in ["filter", "nat"] {
        sh(&format!("iptables -t {table} -F"));
    }
    let services = panel.get("/api/manage/state");
    let mitm = int(services.get("services").unwrap().get("mitm").unwrap(), "pid", 0);
    // SAFETY: a child of our own panel.
    unsafe { libc::kill(mitm as i32, libc::SIGKILL) };
    wait("the traffic flows again", || (!rules().contains("REDIRECT")).then(|| lab.get_http().ok()).flatten());
    assert!(sh("iptables-save -t nat").contains("MASQUERADE"));
    wait("the diagnosis explains it", || {
        let report = panel.get("/api/manage/diagnostics").dump();
        (report.contains("mitm_lost") && report.contains("They were put back")).then_some(())
    });
    panel.post("/api/manage/services/mitm/start", "{}");
    wait("the redirection is back", || rules().contains("REDIRECT").then_some(()));

    // Rules by name, address of a page, rate and direction, on real connections.
    let set_rules = |document: &str| {
        let saved = panel.post("/api/manage/policy", &format!(r#"{{"document": {document}}}"#));
        wait("the rules are active", || {
            let active = panel.get("/api/manage/policy");
            (text(active.get("active").unwrap(), "version") == text(&saved, "version")).then_some(())
        });
        std::thread::sleep(Duration::from_secs(3)); // the inspection reads them by itself
    };
    assert!(quic(name, "/", "").is_ok());
    set_rules(r#"{"rules": [{"id": "names", "action": "reject", "domain_regex": "^(site\\.test|vpn\\.internal)$", "alert": "high"}]}"#);
    let started = Instant::now();
    assert!(lab.get_https(SITE, "site.test", ours()).is_err() && started.elapsed() < Duration::from_secs(2), "the program is told at once");
    assert!(lab.get_https(BYPASSED, "bypass.test", internet.trust()).is_ok() && lab.get_http().is_ok());
    assert_eq!(lab.ask(own, "site.test", 1).unwrap()[3] & 15, 3, "NXDOMAIN");
    assert!(quic(name, "/", "").is_err(), "HTTP/3");
    wait("the alert is there", || items(&panel.get("/api/manage/alerts"), "alerts").iter().any(|alert| text(alert, "kind") == "rule" && text(alert, "severity") == "high").then_some(()));
    assert!(lab.server("rules blocked").contains("site.test"));
    assert!(lab.server("rules test phone --name site.test").contains("BLOCKED: by names"));

    // The address of an HTTPS page, which only the inspection knows.
    set_rules(r#"{"rules": [{"id": "secret", "action": "drop", "url_regex": "^site\\.test/secret$"}, {"id": "page", "action": "drop", "url_regex": "^plain\\.test/page$", "methods": ["GET"]}]}"#);
    wait("the inspection refuses the page", || lab.get_https(SITE, "site.test", ours()).is_err().then_some(()));
    assert!(lab.get_http().is_err());
    assert!(lab.get_https(BYPASSED, "bypass.test", internet.trust()).is_ok(), "nobody reads this one");
    wait("the server knows it", || lab.server("rules blocked").contains("site.test/secret").then_some(()));
    assert!(lab.server("mitm log").contains("site.test/secret"));

    set_rules(r#"{"default_in": "drop", "strict": true, "rules": [{"id": "slow", "action": "limit", "dst": ["198.18.0.2/32"], "ports": [[8000, 8000]], "limit": {"new_flows_per_second": 0.1, "burst": 20}}]}"#);
    assert!(lab.get_http().is_ok() && lab.get_http().is_ok(), "two connections fit");
    assert!(lab.get_http().is_err(), "the third has to wait");
    assert_eq!((lab.resolve(own, "example.com").unwrap(), lab.resolve("198.18.0.2", "example.com").unwrap()), (vec![93, 184, 216, 34], vec![93, 184, 216, 34]));
    assert!(lab.get_https(SITE, "site.test", ours()).is_ok() && quic(name, "/", "").is_ok());
    if client.is_some() {
        let service = lab.as_client(|| TcpListener::bind("10.77.0.2:7000").map_err(|e| e.to_string())).unwrap();
        spawn(move || service.incoming().flatten().for_each(answer));
        let call = || inside(&namespace, || request(connect("10.77.0.2:7000", SOON)?, "hello"));
        assert!(call().is_err(), "nobody opens connections to the device");
        set_rules(r#"{"default_in": "drop", "rules": [{"id": "in", "action": "allow", "direction": "in", "proto": ["tcp"], "ports": [[7000, 7000]]}]}"#);
        assert!(call().unwrap().ends_with("reached"));
    }
    set_rules(r#"{"default": "allow", "rules": []}"#);
    wait("everything is open again", || lab.get_http().ok());

    // A policy cuts what it says and nothing else.
    let drop = r#"{"document": {"default": "allow", "rules": [{"id": "no-8000", "action": "drop", "proto": ["tcp"], "ports": [[8000, 8000]], "terminate": true}]}}"#;
    panel.post("/api/manage/policy", drop);
    wait("the policy is applied", || lab.get_http().is_err().then_some(()));
    assert!(lab.get_https(SITE, "site.test", ours()).is_ok());
    let staged = panel.post("/api/manage/changes", r#"{"file": "policy.json", "document": {"default": "allow", "rules": []}, "reason": "undo"}"#);
    panel.post("/api/manage/changes/activate", &format!(r#"{{"id": "{}", "confirm": "activate"}}"#, text(&staged, "id")));
    wait("the change is applied", || lab.get_http().ok());

    // A quarantine cuts the device and nothing else: the DNS of the server and this panel keep answering.
    panel.post("/api/manage/security/quarantine", r#"{"peer": "phone", "seconds": 120, "reason": "test"}"#);
    wait("the device is in quarantine", || lab.get_http().is_err().then_some(()));
    assert_eq!(lab.resolve("10.77.0.1", "phone.vpn4hound.internal").unwrap(), vec![10, 77, 0, 2]);
    let held = panel.get("/api/manage/security");
    assert_eq!(text(&items(held.get("active").unwrap(), "holds")[0], "peer"), "phone");
    panel.post("/api/manage/security/release", r#"{"peer": "phone"}"#);
    wait("the device is released", || lab.get_http().ok());

    // A scan raises an alert; with the automatic response off, nothing is cut.
    panel.post("/api/manage/security", r#"{"document": {"detection": {"port_scan": {"ports": 10}}}}"#);
    wait("the rules are active", || {
        let active = panel.get("/api/manage/security");
        (text(&active, "version") == text(active.get("active").unwrap(), "version")).then_some(())
    });
    for port in 9000..9020 {
        let _ = lab.as_client(|| connect(&format!("198.18.0.2:{port}"), Duration::from_millis(300)).map(|_| ()));
    }
    let alert = wait("the scan is noticed", || items(&panel.get("/api/manage/alerts"), "alerts").iter().find(|alert| text(alert, "kind") == "port_scan").cloned());
    assert_eq!((text(&alert, "peer"), text(&alert, "action")), ("phone", "none"));
    assert!(lab.get_http().is_ok());

    // Block lists answer NXDOMAIN, and with enforce the device can ask no other resolver.
    let list = lab.folder.join("blocked.txt");
    fs::write(&list, "0.0.0.0 blocked.test\n").unwrap();
    let dns = obj! {
        "enabled" => true, "upstreams" => vec![Json::from("198.18.0.2")], "enforce" => true,
        "blocklists" => vec![obj! { "id" => "test", "file" => list.to_string_lossy().into_owned(), "category" => "malware" }],
    };
    assert!(lab.resolve("198.18.0.2", "example.com").is_ok());
    panel.post("/api/manage/dns", &obj! { "document" => dns }.dump());
    wait("the list is loaded", || (lab.resolve("10.77.0.1", "www.blocked.test").ok()? == [0, 1, 0, 1]).then_some(()));
    assert_eq!(lab.resolve("10.77.0.1", "example.com").unwrap(), vec![93, 184, 216, 34]);
    if client.is_some() {
        wait("other resolvers are refused", || lab.resolve("198.18.0.2", "example.com").is_err().then_some(()));
    } else {
        // The device on this computer carries the questions of the server itself to its upstreams.
        assert!(lab.resolve("198.18.0.2", "example.com").is_ok());
    }
    wait("the blocked name raised an alert", || items(&panel.get("/api/manage/alerts"), "alerts").iter().any(|alert| text(alert, "kind") == "blocklist").then_some(()));
    assert!(lab.server("security alerts").contains("port_scan"));
    panel.post("/api/manage/dns", r#"{"document": {"enabled": true, "upstreams": ["198.18.0.2"]}}"#);

    let sealed = panel.post("/api/manage/evidence", r#"{"reason": "test", "peer": "phone"}"#);
    assert!(flag(&sealed, "ok"), "{}", sealed.dump());

    // The panel outlives the server: its listeners in the old tunnel end, and new ones open in the next.
    let tunnel_panel = |field: &str| panel.get("/api/manage/state").get("tunnelPanel").and_then(|tunnel| tunnel.get(field).cloned());
    wait("the panel listens in the tunnel", || (tunnel_panel("listening") == Some(Json::Bool(true))).then_some(()));
    panel.post("/api/manage/services/mitm/stop", "{}");
    for action in ["stop", "start"] {
        panel.post(&format!("/api/manage/services/vpn/{action}"), "{}");
        let listens = action == "start";
        wait("the panel follows the server", || (tunnel_panel("listening") == Some(Json::Bool(listens))).then_some(()));
    }
    // Not over port 8000: stopping the server undid the policy change that nobody had confirmed yet.
    wait("the client is back", || lab.get_https(SITE, "site.test", internet.trust()).ok());

    // Stopping the panel stops everything it started and leaves the computer as it was.
    phone.stop();
    panel_program.stop();
    assert!(!sh("ip netns list").contains("v4hs-"));
    let after = before();
    let lines = |text: &str| text.lines().filter(|line| !line.starts_with('#') && !line.starts_with(':')).map(String::from).collect::<Vec<_>>();
    assert_eq!((&after.0, &after.1, &after.2, lines(&after.3)), (&untouched.0, &untouched.1, &untouched.2, lines(&untouched.3)));
}

#[test]
#[ignore = "needs disposable namespaces: server/scripts/run_integration.sh"]
fn a_remote_client_is_served_inspected_and_cleaned_up() {
    scenario(Some(CLIENT));
}

#[test]
#[ignore = "needs disposable namespaces: server/scripts/run_integration.sh"]
fn a_client_on_the_same_computer_works_too() {
    scenario(None);
}

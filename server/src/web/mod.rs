//! The control panel (Web Manager) and its browser proxy, on every IPv4 interface that the operator allows for each
//! (all by default), or on the loopback with `--host 127.0.0.1`.

pub mod access;
pub mod cache;
pub mod captures;
pub mod codes;
pub mod gate;
pub mod proxy;
mod routes;
pub mod services;
pub mod settings;
pub mod tunnel;
pub mod unit;
pub mod update;
pub mod views;

use std::io::Write;
use std::net::{Ipv4Addr, SocketAddrV4, TcpListener};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use vpn4hound_common::process::{handle_signals, is_stopping};
use wsbuilder::server::{Server, ServerConfig};
use wsbuilder::{obj, Json};

use crate::events::{emit, Level};
use crate::files::{flag, int, num, packet_db, text, token, unix_now};
use crate::mitm::ca::{self, Ca};
use crate::mitm::proxy::Scope;
use crate::tunnel::{config, dns};
use crate::web::access::Access;
use crate::web::captures::Captures;
use crate::web::gate::{links, Choice, Gate, Table};
use crate::web::proxy::{socks_address, BrowserProxy, Settings};
use crate::web::services::{Service, Services};
use crate::web::tunnel::Tunnel;
use crate::web::update::Updater;
use crate::analyst::{self, Analyst};
use crate::{diagnostics, mitm, Res};

/// Options of the command line; what is missing comes from `web.json` and `mitm.json`.
#[derive(Debug, Default, Clone)]
pub struct Options {
    pub host: Option<String>,
    pub port: Option<u16>,
    pub proxy_port: Option<u16>,
    pub socks: Option<String>,
    pub all_domains: bool,
    /// Started by systemd: the token is not printed, since the journal keeps it.
    pub service: bool,
}

/// Options that count until the operator saves a setting that replaces them.
#[derive(Default)]
struct Overrides {
    socks: Option<SocketAddrV4>,
    all_domains: bool,
}

pub struct Panel {
    pub address: SocketAddrV4,
    pub access: Access,
    /// The interfaces that may reach the panel.
    pub gate: Gate,
    pub services: Services,
    pub updater: Updater,
    /// The local model that helps to read the traffic.
    pub analyst: Analyst,
    /// The same panel at https://panel.vpn4hound.internal inside the VPN.
    pub tunnel: Arc<Tunnel>,
    proxy: Arc<BrowserProxy>,
    ca_pem: String,
    overrides: Mutex<Overrides>,
    /// One change of configuration at a time.
    editing: Mutex<()>,
    /// Services to start again in the updated version, which takes over once this is set.
    successor: Mutex<Option<Vec<Service>>>,
}

fn proxy_settings(overrides: &Overrides) -> Res<Settings> {
    let (web, mitm) = (settings::load(), mitm::settings());
    let scope = Scope {
        all: overrides.all_domains || flag(&mitm, "all_domains"),
        domains: mitm::names(&mitm, "domains"),
        bypass: mitm::names(&mitm, "bypass_domains"),
    };
    Ok(Settings {
        scope,
        trust: mitm::upstream_trust(&mitm)?,
        limit: int(&web, "body_limit", 0) as usize,
        socks: overrides.socks.or_else(|| socks_address(text(&web, "socks")).ok()),
        interfaces: settings::proxy_interfaces(&web),
    })
}

impl Panel {
    /// Prepares the panel for two sockets that are already listening.
    fn new(address: SocketAddrV4, proxy: SocketAddrV4, access: Access, overrides: Overrides, services: Services) -> Res<Arc<Panel>> {
        let ca = Arc::new(Ca::open(&ca::dir())?);
        let captures = Arc::new(Captures::new(int(&settings::load(), "request_limit", 0) as usize));
        let panel = Arc::new(Panel {
            address,
            access,
            gate: Gate::new(settings::interfaces(&settings::load())),
            services,
            updater: Updater::default(),
            analyst: Analyst::new(analyst::gguf()),
            tunnel: Arc::default(),
            proxy: BrowserProxy::new(proxy, ca, captures, proxy_settings(&overrides)?),
            ca_pem: ca::public_pem(&ca::dir())?,
            overrides: Mutex::new(overrides),
            editing: Mutex::default(),
            successor: Mutex::default(),
        });
        panel.proxy.cache.configure(settings::http_cache());
        Ok(panel)
    }

    /// Uses the saved settings from now on.
    fn configure(&self, forget: impl FnOnce(&mut Overrides)) -> Res<()> {
        let mut overrides = self.overrides.lock().unwrap_or_else(PoisonError::into_inner);
        forget(&mut overrides);
        self.gate.set(settings::interfaces(&settings::load()));
        self.proxy.captures.resize(int(&settings::load(), "request_limit", 0) as usize);
        self.proxy.cache.configure(settings::http_cache());
        self.proxy.configure(proxy_settings(&overrides)?);
        Ok(())
    }

    fn restart(&self, services: Vec<Service>) {
        *self.successor.lock().unwrap_or_else(PoisonError::into_inner) = Some(services);
    }

    /// What runs now, as opposed to what is saved.
    fn state(&self) -> Json {
        let web = settings::load();
        let overrides = self.overrides.lock().unwrap_or_else(PoisonError::into_inner);
        let socks = overrides.socks.map_or_else(|| text(&web, "socks").to_string(), |socks| socks.to_string());
        let mitm = mitm::settings();
        obj! {
            "proxyHost" => self.proxy.local().ip().to_string(), "proxyPort" => i64::from(self.proxy.address.port()),
            "inspectorPort" => i64::from(self.address.port()),
            "transport" => if socks.is_empty() { "host network (routing unverified)" } else { "external SOCKS" }, "vpnVerified" => false,
            "socks" => Some(socks).filter(|socks| !socks.is_empty()), "allDomains" => overrides.all_domains || flag(&mitm, "all_domains"),
            "domains" => mitm.get("domains").cloned(), "bodyLimit" => int(&web, "body_limit", 0), "requestLimit" => int(&web, "request_limit", 0),
            "packetsDb" => packet_db().to_string_lossy().into_owned(), "packetsQuotaMb" => int(&web, "packets_quota_mb", 0),
            "nextPort" => int(&web, "port", 0), "nextProxyPort" => int(&web, "proxy_port", 0),
            "limits" => "Reads HTTP/1, HTTP/2 and WebSocket over TLS 1.3, with bounded captures. TLS 1.2 passes encrypted, and so do QUIC, DTLS, pinned \
                certificates and client certificates.",
        }
    }

    /// Everything the panel needs to draw itself; no keys.
    fn snapshot(&self) -> Json {
        let server = config::load().ok();
        let empty = Json::object();
        let shown = server.as_ref().unwrap_or(&empty);
        let mut public = Json::object();
        for name in ["listen", "subnet", "subnet6", "server_ip", "iface", "mtu", "public_key"] {
            if let Some(value) = shown.get(name) {
                public.set(name, value.clone());
            }
        }
        public.set("isolate", flag(shown, "isolate"));
        public.set("client_dns", shown.get("client_dns").cloned().unwrap_or_else(Json::array));
        let peer = |peer: Json| {
            let profile = config::export_peer(text(&peer, "name")).ok().and_then(|profile| Json::parse(&profile).ok());
            let field = |name: &str| profile.as_ref().and_then(|profile| profile.get(name)).cloned();
            obj! {
                "name" => text(&peer, "name"), "ip" => text(&peer, "ip"), "endpoint" => field("server"),
                "dns" => field("dns").unwrap_or_else(Json::array), "full_tunnel" => true,
                "panel" => Some(text(&peer, "panel")).filter(|role| !role.is_empty()).unwrap_or("off"), "trustsPanel" => field("panel").is_some(),
            }
        };
        obj! {
            "initialized" => server.is_some(), "server" => public,
            "peers" => config::list_peers().unwrap_or_default().into_iter().map(peer).collect::<Vec<_>>(),
            "services" => self.services.status(), "endpointHint" => config::endpoint_suggestion(shown), "mitm" => mitm::settings(),
            "access" => self.reach(shown),
            "tunnelPanel" => self.tunnel.status(),
            "web" => self.state(),
            "capabilities" => obj! {
                "ipv4FullTunnel" => true, "ipv6Transport" => true, "clientRepository" => "vpn4hound-cli", "postQuantumHandshake" => "X25519+ML-KEM-768",
            },
        }
    }

    /// For each service that listens on the network of this computer: where, and which interfaces may reach it.
    fn reach(&self, server: &Json) -> Json {
        let row = |host: String, port: u16, mut described: Json| {
            let everywhere = matches!(host.as_str(), "0.0.0.0" | "::" | "[::]");
            described.set("host", host).set("port", i64::from(port)).set("everywhere", everywhere);
            described
        };
        let listen = config::split_listen(text(server, "listen"));
        let vpn = gate::describe(&self.gate.table(), &Choice::read(server.get("interfaces")));
        obj! {
            "panel" => row(self.address.ip().to_string(), self.address.port(), self.gate.describe()),
            "proxy" => row(self.proxy.address.ip().to_string(), self.proxy.address.port(), self.proxy.gate.describe()),
            "vpn" => row(listen.map_or_else(String::new, |(host, _)| host.to_string()), listen.map_or(0, |(_, port)| port), vpn),
        }
    }

    fn diagnostics(&self) -> Json {
        let recent = unix_now() - 600.0;
        let failures = self.proxy.captures.list("").iter().filter(|row| text(row, "errorStage") == "dns" && num(row, "time") > recent).count();
        diagnostics::diagnose(Some(&diagnostics::Panel {
            mitm_running: self.services.is_active(Service::Mitm),
            dns_failures: failures,
            cache: self.proxy.cache.stats(),
        }))
    }
}

/// Runs the panel until a signal arrives.
pub fn run(options: &Options) -> Res<()> {
    let handoff = update::receive();
    let saved = settings::load();
    // Other devices open the panel by its name inside the VPN; the networks of this computer do not see it.
    let host = panel_host(options.host.as_deref().unwrap_or("127.0.0.1"))?;
    let proxy_host = panel_host(options.host.as_deref().unwrap_or("0.0.0.0"))?;
    let port = |name: &str, given: Option<u16>| given.unwrap_or(int(&saved, name, 0) as u16);
    let panel_port = u16::try_from(int(&handoff, "port", 0)).ok().filter(|port| *port > 0).unwrap_or_else(|| port("port", options.port));
    let overrides = Overrides { socks: options.socks.as_deref().map(socks_address).transpose()?, all_domains: options.all_domains };

    let busy = |host: Ipv4Addr, port: u16| {
        move |e: std::io::Error| {
            format!("Cannot listen on {host}:{port}: {e}. Is another panel running (vpn4hound-server stop)? Choose other ports with --port and --proxy-port.")
        }
    };
    let proxy_port = port("proxy_port", options.proxy_port);
    let listener = TcpListener::bind((proxy_host, proxy_port)).map_err(busy(proxy_host, proxy_port))?;
    let real_port = |address: std::io::Result<std::net::SocketAddr>| address.map_or(0, |address| address.port());
    let proxy_address = SocketAddrV4::new(proxy_host, real_port(listener.local_addr()));

    let secret = handoff.get("token").and_then(Json::as_str).map_or_else(|| token(32), String::from);
    let mfa = std::env::var("VPN4HOUND_MFA_SECRET").ok();
    let program = std::env::current_exe().map_err(|e| format!("Cannot find this program: {e}"))?;
    // The address is known only after binding, and the application needs it before.
    let probe = TcpListener::bind((host, panel_port)).map_err(busy(host, panel_port))?;
    let address = SocketAddrV4::new(host, real_port(probe.local_addr()));
    drop(probe);
    let access = Access::new(secret, address.port(), mfa.as_deref())?;
    access.import(handoff.get("sessions").unwrap_or(&Json::Null));
    let panel = Panel::new(address, proxy_address, access, overrides, Services::new(program))?;
    panel.analyst.autoload();
    let limits = ServerConfig { max_request_body_bytes: routes::MAX_UPLOAD, max_keepalive_requests: 1, enable_http2: false, ..ServerConfig::default() };
    let app = routes::app(&panel);
    let server = Server::bind(app.clone(), address, limits).map_err(busy(host, address.port()))?;

    handle_signals();
    let stop = Arc::new(AtomicBool::new(false));
    let (proxy, stopped) = (panel.proxy.clone(), stop.clone());
    let browsing = std::thread::spawn(move || proxy.run(&listener, &stopped));
    let inside = panel.tunnel.follow(app, stop.clone());
    let (handle, _, serving) = server.spawn();
    emit("web", Level::Info, "service.started", obj! { "port" => i64::from(address.port()) });
    codes::announce(&host.to_string(), address.port());
    update::forget_old_name();
    // A one-time link would skip the authenticator of who set one, and would stay in the journal of a service.
    let code = (!options.service && !panel.access.has_mfa()).then(|| codes::create(codes::DEFAULT_MINUTES).ok()).flatten();
    // Unlike println!, this does not end the panel when nobody reads its output.
    let _ = writeln!(std::io::stdout(), "{}", greeting(&panel, proxy_address, options.service, code.as_deref()));
    if options.service {
        let _ = std::io::stdout().flush();
    }
    let resumed = services::names(handoff.get("services").unwrap_or(&Json::Null));
    if !resumed.is_empty() {
        let panel = panel.clone();
        std::thread::spawn(move || panel.services.resume(&resumed));
    } else if handoff.is_null() {
        let panel = panel.clone();
        std::thread::spawn(move || panel.services.start_vpn());
    }

    let successor = || panel.successor.lock().unwrap_or_else(PoisonError::into_inner).clone();
    while !is_stopping() && successor().is_none() {
        std::thread::sleep(Duration::from_millis(200));
    }
    emit("web", Level::Info, "service.stopping", Json::object());
    stop.store(true, Ordering::Relaxed);
    handle.stop();
    let _ = (browsing.join(), serving.join(), inside.join());
    panel.services.close(); // last, when no request can start them again
    if successor().is_none() {
        codes::withdraw();
    }
    match successor() {
        Some(services) => Err(format!("The new version did not start: {}. Start it by hand.", update::hand_over(&panel, &services))),
        None => Ok(()),
    }
}

/// Where the panel listens, besides the VPN: only a loopback address (the default) or every interface (`0.0.0.0`).
fn panel_host(text: &str) -> Res<Ipv4Addr> {
    match text.parse::<Ipv4Addr>() {
        Ok(address) if address.is_unspecified() || address.is_loopback() => Ok(address),
        _ => Err("The panel listens on a loopback address such as 127.0.0.1, or on 0.0.0.0 (every interface; choose them in the panel).".into()),
    }
}

/// The addresses where other devices open the panel, one per line, with the one-time code if there is one: its name
/// inside the VPN and, only with `--host 0.0.0.0`, the networks of this computer.
fn panel_links(everywhere: bool, choice: &Choice, port: u16, code: Option<&str>) -> String {
    let mut rows = Vec::new();
    if config::load().is_ok() && settings::load().get("tunnel_panel") != Some(&Json::Bool(false)) {
        rows.push((format!("https://{}", dns::panel_name()), "inside the VPN".to_string()));
    }
    if everywhere {
        let table = Table::read();
        let networks = links(&table, choice, port);
        let name = table.local_name().filter(|_| !networks.is_empty());
        rows.extend(networks);
        rows.extend(name.map(|name| (format!("http://{name}:{port}"), "same networks, by name".into())));
    }
    let query = code.map(|code| format!("?code={code}")).unwrap_or_default();
    rows.iter().map(|(link, place)| format!("  {link}/{query}   ({place})\n")).collect()
}

/// How a device gets to the panel, which only answers inside the VPN.
fn how_to_enter() -> &'static str {
    if config::load().is_ok() {
        "A device enters with its profile: vpn4hound-server add NAME makes it (view NAME shows it again). On the device, \
         vpn4hound-cli --trust-panel NAME.json once, and vpn4hound-cli NAME.json to connect."
    } else {
        "There is no VPN yet, so only this computer can open the panel. Create it in the panel (Map, node 14) or with: \
         vpn4hound-server init, vpn4hound-server add NAME, and start this again."
    }
}

/// Makes a one-time code for the panel that runs, and prints its links.
pub fn print_code(minutes: u64) -> Res<()> {
    let panel = codes::running().ok_or("The Web Manager is not running. Start it with: vpn4hound-server start")?;
    let port = u16::try_from(int(&panel, "port", 0)).map_err(|_| "The Web Manager did not say its port.")?;
    let code = codes::create(minutes)?;
    let everywhere = text(&panel, "host").parse::<Ipv4Addr>().is_ok_and(|host| host.is_unspecified());
    let host = if everywhere { "127.0.0.1" } else { text(&panel, "host") };
    println!("One-time link: administrator, no password. Open one of these addresses: the code works once and expires in {minutes} min.\n");
    print!("{}", panel_links(everywhere, &settings::interfaces(&settings::load()), port, Some(&code)));
    println!("  http://{host}:{port}/?code={code}   (only on this computer)\n\n{}\nSigning out ends the session.", how_to_enter());
    Ok(())
}

/// What the panel prints when it starts. A service never prints the token or a code, which would stay in the journal.
fn greeting(panel: &Panel, proxy: SocketAddrV4, is_service: bool, code: Option<&str>) -> String {
    let port = panel.address.port();
    let everywhere = panel.address.ip().is_unspecified();
    let local = if everywhere { SocketAddrV4::new(Ipv4Addr::LOCALHOST, port) } else { panel.address };
    let mut text = if is_service {
        format!("Vpn4Hound Web Manager: http://{local}/ (only on this computer)\n")
    } else {
        format!(
            "vpn4hound-server: http://{local}/?token={}\n\
             That URL only works on this computer, and carries the access token of this run. Over SSH, forward the same local port number.\n",
            panel.access.token
        )
    };
    let addresses = panel_links(everywhere, &panel.gate.choice(), port, code);
    if !addresses.is_empty() {
        text += &format!("\nPanel for other devices:\n\n{addresses}\n");
        text += &match code {
            Some(_) => format!(
                "The code works once, as administrator and without a password, and expires in {} min. Another one: vpn4hound-server code\n",
                codes::DEFAULT_MINUTES
            ),
            None => "Sign in with the one-time link that this command prints: vpn4hound-server code\n".into(),
        };
    }
    text += &format!("{}\n\n", how_to_enter());
    let proxy_local = panel.proxy.local();
    let mut proxies = vec![proxy_local.to_string()];
    if proxy.ip().is_unspecified() {
        let others = links(&Table::read(), &panel.proxy.gate.choice(), proxy.port());
        proxies.extend(others.iter().map(|(link, interface)| format!("{} ({interface})", link.trim_start_matches("http://"))));
    }
    text + &format!(
        "Browser HTTP/HTTPS proxy: {}. Trust the public CA in your test browser to read HTTPS.{}",
        proxies.join(", "),
        if is_service { "" } else { " Ctrl+C stops this service." }
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::Sandbox;

    #[test]
    fn the_links_of_a_code_follow_what_can_be_reached() {
        let _sandbox = Sandbox::new();
        assert_eq!(panel_links(false, &Choice::All, 8765, Some("abc")), "", "only this computer, and no VPN yet");
        assert!(how_to_enter().contains("init"));
        config::init_server(&config::Init::default()).unwrap();
        assert_eq!(panel_links(false, &Choice::All, 8765, Some("abc")), "  https://panel.vpn4hound.internal/?code=abc   (inside the VPN)\n");
        assert_eq!(panel_links(false, &Choice::All, 8765, None), "  https://panel.vpn4hound.internal/   (inside the VPN)\n");
    }
}

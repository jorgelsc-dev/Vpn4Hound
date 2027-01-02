//! Requests of the panel: who may make them, and what they do.

use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{Arc, Mutex, PoisonError};

use wsbuilder::app::App;
use wsbuilder::http::{CookieOptions, Request, Response, SameSite};
use wsbuilder::logs::{Level as LogLevel, Logger};
use wsbuilder::{obj, Json};

use crate::analyst::{self, models};

/// Pieces of a GGUF model sent by the panel, as raw bytes.
const MODEL_UPLOAD: &str = "/api/manage/analyst/upload";
use crate::capture::query;
use crate::events::{emit, recent, Level};
use crate::files::{flag, int, items, mitm_db, only_fields, packet_db, text, token};
use crate::mitm::store::{self, Kind};
use crate::mitm::{ca, keylog};
use crate::policy::{self, Policy};
use crate::security::{self, commands};
use crate::tunnel::blocklists;
use crate::tunnel::config::{self, Init};
use crate::tunnel::dns::Zone;
use crate::tunnel::network;
use crate::tunnel::server::live_status;
use crate::web::access::{audit, is_audited, needed, read_audit, Permission, Session};
use crate::web::services::{self, Service};
use crate::web::cache::Plan;
use crate::web::gate::Choice;
use crate::web::{settings, update, views, Panel};
use crate::{changes, db, diagnostics, evidence, mitm, sniffer, snapshots, Res};

/// Only a key log is this large.
pub const MAX_UPLOAD: usize = 6 * 1024 * 1024;
const MAX_BODY: usize = 32 * 1024;

const PAGE: &str = include_str!("../../assets/index.html");
const ICON: &[u8] = include_bytes!("../../assets/icon.svg");
const SCRIPT: &[u8] = include_bytes!("../../assets/viewer/viewer.js");
const STYLE: &[u8] = include_bytes!("../../assets/viewer/viewer.css");

/// Status and explanation of a request that was not served.
struct Failure(u16, String);

impl From<String> for Failure {
    fn from(reason: String) -> Failure {
        Failure(400, reason)
    }
}

impl From<&str> for Failure {
    fn from(reason: &str) -> Failure {
        Failure(400, reason.into())
    }
}

type Answer = Result<Response, Failure>;

impl From<Failure> for Response {
    fn from(Failure(status, reason): Failure) -> Response {
        Response::json(&obj! { "error" => reason }).status(status)
    }
}

fn json(value: Json) -> Answer {
    Ok(Response::json(&value))
}

fn done(message: impl Into<String>) -> Answer {
    json(obj! { "ok" => true, "message" => message.into() })
}

fn missing(what: &str) -> Failure {
    Failure(404, what.into())
}

/// Destructive requests repeat what they do, so that none happens by accident.
fn confirm(data: &Json, fields: &[&str], word: &str) -> Res<()> {
    let confirmed = only_fields(data, &[fields, &["confirm"]].concat()) && text(data, "confirm") == word;
    confirmed.then_some(()).ok_or_else(|| format!("Confirm with \"confirm\": {word:?}."))
}

fn accept(data: &Json, fields: &[&str]) -> Res<()> {
    only_fields(data, fields).then_some(()).ok_or_else(|| format!("Only these fields are accepted: {}.", fields.join(", ")))
}

/// The token or one-time code in the address of the page.
fn credential(request: &Request) -> Option<&str> {
    request.query_param("code").or_else(|| request.query_param("token"))
}

fn number(request: &Request, name: &str, default: usize) -> Res<usize> {
    request.query_param(name).map_or(Ok(default), |text| text.parse().map_err(|_| format!("Invalid {name}.")))
}

pub fn app(panel: &Arc<Panel>) -> Arc<App> {
    let mut app = App::new();
    app.logs = Arc::new(Logger::console(LogLevel::Warning));
    let (guard, answer, finish) = (panel.clone(), panel.clone(), panel.clone());
    app.before(move |request| guard.guard(request).err().map(|failure| guard.refusal(request, failure)));
    app.fallback(move |request: &Request| answer.answer(request));
    app.after(move |request, response| finish.finish(request, response));
    app.finalize()
}

impl Panel {
    /// A signed-in browser or script, or a peer of the VPN that may use the panel without signing in.
    fn authenticate(&self, request: &Request) -> Option<Session> {
        self.access.authenticate(request).or_else(|| request.tls.then(|| self.tunnel.peer_session(request.client.ip()))?)
    }

    fn is_presenting(&self, request: &Request) -> bool {
        credential(request).is_some() || request.header("authorization").is_some() || request.cookie(&self.access.cookie).is_some()
    }

    /// Browsers that open the page get a sentence instead of JSON.
    fn refusal(&self, request: &Request, Failure(status, reason): Failure) -> Response {
        if !(request.method == "GET" && request.path == "/") {
            return Failure(status, reason).into();
        }
        let page = format!(
            "<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"utf-8\"><title>Vpn4Hound Web Manager</title></head><body>\
             <h1>Vpn4Hound Web Manager</h1><p>{}</p><p>To sign in, run <code>vpn4hound-server code</code> on the server and open the link it \
             prints: it works once, without a password.</p></body></html>",
            wsbuilder::app::html_escape(&reason)
        );
        Response::bytes(status, page, "text/html; charset=utf-8")
    }

    /// Runs with only the headers read, so nothing is accepted from a stranger.
    fn guard(&self, request: &Request) -> Result<(), Failure> {
        let host = request.header("host").unwrap_or("");
        // Only the listeners in the tunnel speak TLS; the panel of this computer is plain HTTP.
        if request.tls {
            // What a request starts or reads belongs to the network of this computer, not to that of the VPN.
            network::leave().map_err(|reason| Failure(500, reason))?;
            self.tunnel.admits(request.client.ip(), host).map_err(|reason| Failure(403, reason))?;
        } else {
            if let Err(interface) = self.gate.admits(&self.gate.choice(), request.client) {
                return Err(Failure(403, format!("The panel does not accept connections through {interface}. Allow it in the panel, from this computer.")));
            }
            if !self.gate.table().is_own_host(host, self.address.port()) {
                return Err(Failure(403, "Open the panel by an address of this computer, as vpn4hound-server prints it.".into()));
            }
        }
        let origin = request.header("origin");
        let scheme = if request.tls { "https" } else { "http" };
        if origin.is_some_and(|origin| origin != format!("{scheme}://{host}")) {
            return Err(Failure(403, "Cross-origin access denied.".into()));
        }
        let (method, path) = (request.method.as_str(), request.path.as_str());
        let is_open = matches!((method, path), ("GET", "/favicon.ico" | "/icon.svg") | ("POST", "/api/auth/redeem"))
            || method == "GET" && path == "/" && credential(request).is_some();
        if !is_open {
            let Some(session) = self.authenticate(request) else {
                if self.is_presenting(request) && self.access.is_throttled() {
                    return Err(Failure(429, "Too many invalid credentials. Wait a minute.".into()));
                }
                return Err(Failure(401, "Authentication required: open the URL printed by vpn4hound-server, or a link of vpn4hound-server code.".into()));
            };
            if method == "POST" && session.by_cookie && origin.is_none() {
                return Err(Failure(403, "Browser actions must come from the panel page (Origin required).".into()));
            }
            if !session.role.may(needed(method, path)) {
                return Err(Failure(403, format!("The role {} may not do this.", session.role.name())));
            }
        }
        if method == "POST" {
            let kind = request.header("content-type").and_then(|kind| kind.split(';').next()).map(str::trim);
            let wanted = if path == MODEL_UPLOAD { "application/octet-stream" } else { "application/json" };
            if kind != Some(wanted) {
                return Err(Failure(415, format!("Use {wanted}.")));
            }
            let most = if path == "/api/manage/keylog" || path == MODEL_UPLOAD { MAX_UPLOAD } else { MAX_BODY };
            let size = request.header("content-length").and_then(|size| size.parse::<usize>().ok());
            if !size.is_some_and(|size| (1..=most).contains(&size)) {
                return Err(Failure(413, format!("The request must have between 1 and {most} bytes.")));
            }
        }
        Ok(())
    }

    fn finish(&self, request: &Request, response: &mut Response) {
        let (status, path) = (response.status, request.path.as_str());
        let action = format!("{} {path}", request.method);
        let session = self.authenticate(request);
        let was_refused = session.is_none() && matches!(status, 401 | 429) && (path == "/api/auth/redeem" || self.is_presenting(request));
        if was_refused || is_audited(&request.method, path) && (session.is_some() || status < 400) {
            let reason = if status < 400 { String::new() } else { Json::parse(&response.body_text()).map(|body| text(&body, "error").to_string()).unwrap_or_default() };
            let parts: Vec<&str> = path.split('/').collect();
            audit(session.as_ref(), &action, if parts.len() > 5 { parts[4] } else { "" }, status, &reason);
        }
        if status >= 400 {
            let level = if status >= 500 { Level::Error } else { Level::Warning };
            emit("web", level, "request.failed", obj! { "status" => i64::from(status), "method" => request.method.as_str() });
        }
        let nonce = token(16);
        if path == "/" && status == 200 {
            let page = PAGE.replace("__CSP_NONCE__", &nonce);
            *response = Response::bytes(200, page, "text/html; charset=utf-8");
        }
        let policy = format!(
            "default-src 'self'; script-src 'self'; style-src 'self' 'nonce-{nonce}'; connect-src 'self'; frame-src 'none'; object-src 'none'; \
             base-uri 'none'; form-action 'self'"
        );
        for (name, value) in [
            ("Cache-Control", "no-store"), ("X-Content-Type-Options", "nosniff"), ("X-Frame-Options", "DENY"), ("Referrer-Policy", "no-referrer"),
            ("Content-Security-Policy", &policy),
        ] {
            response.headers.set(name, value);
        }
        if request.tls {
            response.headers.set("Alt-Svc", crate::web::tunnel::Tunnel::alt_svc());
            // A browser that remembers HSTS does not let its user past the warning of a CA that it does not have (yet).
            // It would protect nothing here: the name only exists inside the VPN. 0 clears what older versions set.
            response.headers.set("Strict-Transport-Security", "max-age=0");
        }
    }

    /// The cookie of a session; an empty one ends it. Given over TLS it never travels without it.
    fn with_cookie(&self, request: &Request, response: Response, id: &str) -> Response {
        let options = CookieOptions {
            path: Some("/".into()), http_only: true, secure: request.tls, same_site: Some(SameSite::Strict), max_age: id.is_empty().then_some(0), ..CookieOptions::default()
        };
        response.cookie(&self.access.cookie, id, &options)
    }

    fn answer(self: &Arc<Self>, request: &Request) -> Response {
        let result = match request.method.as_str() {
            "GET" => self.get(request),
            "POST" => self.post(request),
            _ => Err(Failure(405, "Use GET or POST.".into())),
        };
        result.unwrap_or_else(|Failure(status, reason)| {
            let is_managed = request.path.starts_with("/api/manage/");
            if status == 400 && is_managed && !config::server_path().exists() && request.path != "/api/manage/init" {
                return Failure(404, format!("Initialize the server first. {reason}")).into();
            }
            Failure(status, reason).into()
        })
    }

    fn get(&self, request: &Request) -> Answer {
        let path = request.path.as_str();
        let parts: Vec<&str> = path.trim_start_matches('/').split('/').collect();
        let id = |text: &str| text.parse::<i64>().map_err(|_| Failure::from("Invalid ID."));
        let found = |row: Option<Json>| row.map(|row| Response::json(&row)).ok_or_else(|| missing("Not found, or already removed."));
        match parts[..] {
            [""] => {
                let Some(token) = credential(request) else { return Ok(Response::new(200)) }; // the page is added at the end
                match self.access.redeem(token, "") {
                    // The token leaves the address bar and becomes a cookie.
                    Some(id) => Ok(self.with_cookie(request, Response::new(303).header("Location", "/"), &id)),
                    None if self.authenticate(request).is_some() => Ok(Response::new(303).header("Location", "/")),
                    None => Err(self.reject()),
                }
            }
            ["favicon.ico"] => Ok(Response::new(204)),
            ["icon.svg"] => Ok(Response::bytes(200, ICON, "image/svg+xml")),
            ["viewer", "viewer.js"] => Ok(Response::bytes(200, SCRIPT, "text/javascript; charset=utf-8")),
            ["viewer", "viewer.css"] => Ok(Response::bytes(200, STYLE, "text/css; charset=utf-8")),
            ["ca.pem"] => Ok(Response::bytes(200, self.ca_pem.as_str(), "application/x-pem-file")),
            ["panel-ca.pem"] => {
                let pem = std::fs::read_to_string(crate::panel_tls::dir().join("ca.pem")).map_err(|_| missing("The panel CA appears when the panel listens in the tunnel."))?;
                Ok(Response::bytes(200, pem, "application/x-pem-file"))
            }
            ["ca-next.pem"] => {
                let pem = ca::public_pem(&ca::dir().join("next")).map_err(|_| missing("No CA is prepared. Prepare a rotation first."))?;
                Ok(Response::bytes(200, pem, "application/x-pem-file"))
            }
            ["api", "status"] => json(self.state()),
            ["api", "inspection"] => json(self.inspection()),
            ["api", "coverage"] => json(diagnostics::coverage(live_status().as_ref())),
            ["api", "requests"] => {
                let search: String = request.query_param("search").unwrap_or("").chars().take(256).collect();
                json(obj! { "rows" => self.proxy.captures.list(&search) })
            }
            ["api", "requests", row] => found(self.proxy.captures.find(id(row)?)),
            ["api", "packets"] if request.query.is_empty() => json(query::latest(&packet_db())),
            ["api", "packets"] => json(query::search(&packet_db(), &request.query)?),
            ["api", "packets", row] => found(query::detail(&packet_db(), id(row)?)),
            ["api", "mitm-requests"] => json(store::list(&mitm_db(), Kind::Requests)),
            ["api", "mitm-requests", row] => found(store::read(&mitm_db(), Kind::Requests, id(row)?)),
            ["api", "flows"] => json(store::list(&mitm_db(), Kind::Connections)),
            ["api", "flows", row] => found(store::read(&mitm_db(), Kind::Connections, id(row)?)),
            ["api", "keylog", "flow", row] => {
                let stream = store::stream(&mitm_db(), id(row)?).ok_or_else(|| missing("Not found, or already removed."))?;
                json(keylog::decrypt(&stream, &keylog::load())?)
            }
            ["api", "views", view] => json(self.view(view, &request.query)?.ok_or_else(|| missing("Not found."))?),
            ["api", "manage", ref rest @ ..] => self.show(request, rest),
            _ => Err(missing("Not found.")),
        }
    }

    /// The reading half of `/api/manage`.
    fn show(&self, request: &Request, parts: &[&str]) -> Answer {
        let active = |part: &str| live_status().and_then(|status| status.get(part).cloned());
        match parts {
            ["state"] => json(self.snapshot()),
            ["diagnostics"] => json(self.diagnostics()),
            ["events"] => {
                let given = |name, default| request.query_param(name).unwrap_or(default);
                json(recent(given("component", "all"), number(request, "limit", 100)?, given("level", "INFO"))?)
            }
            ["logs", name] => json(services::log(name)?),
            ["audit"] => json(read_audit(number(request, "limit", 100)?)),
            ["sessions"] => json(self.access.list(&self.session(request)?.id)),
            ["snapshots"] => json(obj! { "snapshots" => snapshots::list() }),
            ["evidence"] => json(obj! { "evidence" => evidence::list() }),
            ["evidence", file] => {
                let (id, format) = file.rsplit_once('.').ok_or_else(|| missing("Not found."))?;
                let (manifest, capture) = evidence::verify(id)?;
                if text(&manifest, "format") != format {
                    return Err(missing("This evidence has another format."));
                }
                Ok(Response::bytes(200, capture, "application/vnd.tcpdump.pcap"))
            }
            ["changes"] => json(obj! { "staged" => changes::staged(), "window" => changes::window(), "history" => changes::history(50) }),
            ["dns"] => json(obj! { "document" => changes::document("dns.json", Json::object()), "active" => active("dns") }),
            ["dns", "blocklists"] => {
                let mut summary = blocklists::summary(&blocklists::configured()?);
                let loaded = active("dns").and_then(|dns| dns.get("blocklists").cloned());
                summary.set("job", LIST_JOB.lock().unwrap_or_else(PoisonError::into_inner).clone()).set("active", loaded.unwrap_or(Json::Null));
                json(summary)
            }
            ["security"] => {
                let document = security::document();
                let version = security::Config::compile(&document).map(|config| config.version).unwrap_or_default();
                let live = active("security").map(without_alert_details);
                json(obj! { "version" => version, "document" => document, "example" => security::example(), "active" => live })
            }
            ["sniffer"] => {
                let document = changes::document("sniffer.json", Json::object());
                let saved = sniffer::Config::compile(&document).map(|config| config.describe());
                let built_in: Vec<Json> = sniffer::signatures::BUILT_IN
                    .iter()
                    .map(|(name, category, severity, _)| obj! { "name" => *name, "category" => *category, "severity" => severity.name() })
                    .collect();
                json(obj! {
                    "document" => document, "settings" => saved.unwrap_or(Json::Null), "active" => active("sniffer"),
                    "signatures" => Json::Array(built_in), "example" => sniffer::example(),
                })
            }
            ["alerts"] => json(obj! { "alerts" => security::recent_alerts(number(request, "limit", 100)?.clamp(1, 1000)) }),
            ["analyst"] => {
                let in_use = analyst::Settings::load().map(|settings| settings.model).unwrap_or_default();
                json(obj! { "status" => self.analyst.status(), "document" => analyst::document(), "example" => analyst::example(), "files" => models::list(&in_use) })
            }
            ["analyst", "jobs"] => json(obj! { "jobs" => self.analyst.jobs() }),
            ["analyst", "jobs", id] => self.analyst.job(id).map_or_else(|| Err(missing("No such question; the panel keeps the last 32.")), json),
            ["policy"] => {
                let document = policy::edit::document();
                json(obj! { "version" => Policy::compile(&document)?.version, "document" => document, "active" => active("policy") })
            }
            ["datastore"] => json(self.datastore()),
            ["keylog"] => json(keylog::status()),
            ["update"] => json(self.updater.status(request.query_param("refresh") == Some("1"))),
            ["ca"] => json(obj! { "inventory" => ca::info(&ca::dir()) }),
            ["export"] => json(obj! { "rows" => self.proxy.captures.export() }),
            ["peers", name, "download"] => Ok(Response::bytes(200, config::export_peer(name)?, "application/json")),
            _ => Err(missing("Not found.")),
        }
    }

    fn session(&self, request: &Request) -> Result<Session, Failure> {
        self.authenticate(request).ok_or_else(|| Failure(401, "The session has ended.".into()))
    }

    fn reject(&self) -> Failure {
        Failure(if self.access.is_throttled() { 429 } else { 401 }, "Invalid credentials.".into())
    }

    /// Nobody cuts off the connection they are using; this computer always gets in.
    fn keeps_panel(&self, request: &Request, policy: &Policy) -> Res<()> {
        let client = request.client.ip();
        let peers = config::list_peers().unwrap_or_default();
        let is_client = |peer: &&Json| ["ip", "ip6"].iter().any(|field| text(peer, field).parse() == Ok(client));
        let Some(peer) = peers.iter().find(is_client) else { return Ok(()) };
        let server = config::load()?;
        let servers: Vec<IpAddr> = ["server_ip", "server_ip6"].iter().filter_map(|name| text(&server, name).parse().ok()).collect();
        let (peer, panel) = (text(peer, "name"), crate::tunnel::dns::panel_name());
        if policy::edit::keeps_panel(policy, peer, &servers, &panel) {
            return Ok(());
        }
        Err(format!("These rules would close this panel to {peer}, the device you are using. Add a rule that allows {panel} with more priority, or make the change from the server."))
    }

    fn post(self: &Arc<Self>, request: &Request) -> Answer {
        if request.path == MODEL_UPLOAD {
            // Raw pieces of a model: no JSON, no snapshot of the configuration for each one.
            let given = |name: &str| request.query_param(name).unwrap_or("").parse::<u64>().map_err(|_| format!("Invalid {name}."));
            return json(models::upload(request.query_param("name").unwrap_or(""), given("offset")?, given("size")?, &request.body)?);
        }
        let data = request.json().filter(|data| matches!(data, Json::Object(_))).ok_or("Send a JSON object.")?;
        let parts: Vec<&str> = request.path.trim_start_matches('/').split('/').collect();
        match parts[..] {
            ["api", "auth", "redeem"] => {
                accept(&data, &["token", "otp"])?;
                let id = self.access.redeem(text(&data, "token"), text(&data, "otp")).ok_or_else(|| self.reject())?;
                Ok(self.with_cookie(request, Response::json(&obj! { "ok" => true }), &id))
            }
            ["api", "auth", "logout"] => {
                accept(&data, &[])?;
                if !self.access.end(request) {
                    return Err("Scripts sign in with the token on each request: there is no session to end.".into());
                }
                Ok(self.with_cookie(request, Response::json(&obj! { "ok" => true, "message" => "Signed out. A used code does not work again." }), ""))
            }
            ["api", "clear"] => {
                confirm(&data, &[], "clear")?;
                self.proxy.captures.clear();
                self.proxy.cache.clear();
                done("Proxy captures cleared.")
            }
            ["api", "fetch"] => json(self.proxy.fetch(text(&data, "url")).map_err(|reason| Failure(502, reason))?),
            ["api", "manage", ref rest @ ..] => {
                let session = self.session(request)?;
                if matches!(rest, ["services", ..]) || matches!(rest, ["update"]) {
                    return self.act(request, rest, &data, &session);
                }
                let _editing = self.editing.lock().unwrap_or_else(PoisonError::into_inner);
                self.act(request, rest, &data, &session)
            }
            _ => Err(missing("Not found.")),
        }
    }

    /// The writing half of `/api/manage`.
    fn act(self: &Arc<Self>, request: &Request, parts: &[&str], data: &Json, session: &Session) -> Answer {
        if matches!(needed("POST", &request.path), Permission::Config | Permission::Destructive) {
            // Without a copy to go back to there is no change.
            snapshots::take(&format!("before POST {}", request.path), &session.id)?;
        }
        match parts {
            ["init"] => {
                accept(data, &["listen", "subnet", "subnet6"])?;
                let given = |name: &str| data.get(name).and_then(Json::as_str).filter(|text| !text.is_empty());
                let default = Init::default();
                config::init_server(&Init {
                    listen: given("listen").unwrap_or(default.listen),
                    subnet: given("subnet").unwrap_or(default.subnet),
                    subnet6: given("subnet6"),
                    ..default
                })?;
                done("Server initialized.")
            }
            ["peers"] => {
                accept(data, &["name", "endpoint"])?;
                config::add_peer(text(data, "name"), text(data, "endpoint"))?;
                done("Peer created.")
            }
            ["peers", name, "edit"] => {
                accept(data, &["endpoint", "dns", "panel"])?;
                config::edit_profile(name, data.get("endpoint").map(|endpoint| endpoint.as_str().unwrap_or("")), data.get("dns"))?;
                if let Some(role) = data.get("panel") {
                    config::set_panel_access(name, role.as_str().unwrap_or("?"))?;
                }
                done("Profile saved. Download it again on the device.")
            }
            ["peers", name, "remove"] => {
                confirm(data, &[], name)?;
                config::remove_peer(name)?;
                done("Peer removed.")
            }
            ["server"] => {
                let is_live = only_fields(data, &["isolate", "interfaces"]); // a running server reads them again
                if !is_live && self.services.is_vpn_active() {
                    return Err("Stop the server before changing its settings.".into());
                }
                config::edit_server(data)?;
                if is_live {
                    return done("Saved. A running server applies it in a few seconds.");
                }
                done("Server settings saved. MTU and DNS apply to new peers; edit the DNS of existing ones in their profile.")
            }
            ["mitm"] => {
                mitm::edit_settings(data)?;
                self.configure(|overrides| overrides.all_domains = false)?;
                done("Saved and used by the browser proxy. Restart MITM to use it there.")
            }
            ["web"] => {
                if let Some(value) = data.get("interfaces") {
                    // Nobody cuts off the connection they are using; this computer always gets in.
                    if let Err(interface) = self.gate.admits(&Choice::parse(value)?, request.client) {
                        return Err(format!("You are connected through {interface}: keep it, or make this change from this computer.").into());
                    }
                }
                settings::edit(data)?;
                self.configure(|overrides| overrides.socks = None)?;
                done("Saved. Interfaces apply now, new ports at the next launch and the packet quota when the server starts.")
            }
            ["services", name, action] => {
                let message = self.services.act(Service::parse(name)?, action)?;
                json(obj! { "ok" => true, "message" => message, "services" => self.services.status() })
            }
            ["policy"] => {
                accept(data, &["document"])?;
                let document = data.get("document").unwrap_or(&Json::Null);
                let new = Policy::compile(document)?;
                self.keeps_panel(request, &new)?;
                changes::replace("policy.json", document)?;
                json(obj! { "ok" => true, "version" => new.version, "message" => "Saved. The server applies it to new connections within 3 s." })
            }
            ["policy", "test"] => {
                accept(data, &["document", "query"])?;
                let document = data.get("document").cloned().unwrap_or_else(policy::edit::document);
                json(policy::edit::explain(&document, data.get("query").unwrap_or(&Json::Null))?)
            }
            ["policy", "regex"] => {
                accept(data, &["pattern", "samples"])?;
                json(policy::edit::try_regex(text(data, "pattern"), items(data, "samples")))
            }
            ["policy", "blocked"] => {
                accept(data, &[])?;
                send_to_server("show_blocked", Json::object())
            }
            ["policy", "simulate"] => {
                accept(data, &["document"])?;
                json(simulate(data.get("document").unwrap_or(&Json::Null))?)
            }
            ["security"] => {
                accept(data, &["document"])?;
                let document = data.get("document").unwrap_or(&Json::Null);
                let version = security::Config::compile(document)?.version;
                changes::replace("security.json", document)?;
                json(obj! { "ok" => true, "version" => version, "message" => "Saved. The server applies it within 3 s." })
            }
            ["security", action @ ("release" | "quarantine" | "throttle" | "unban")] => {
                accept(data, &["peer", "seconds", "reason", "ip"])?;
                let fields = match *action {
                    "unban" => obj! { "ip" => text(data, "ip") },
                    "release" => obj! { "peer" => text(data, "peer") },
                    _ => obj! { "peer" => text(data, "peer"), "seconds" => int(data, "seconds", 600), "reason" => text(data, "reason") },
                };
                if *action != "unban" && !config::list_peers()?.iter().any(|peer| text(peer, "name") == text(data, "peer")) {
                    return Err(missing("There is no such device."));
                }
                send_to_server(action, fields)
            }
            ["analyst"] => {
                accept(data, &["document"])?;
                let document = data.get("document").unwrap_or(&Json::Null);
                analyst::Settings::compile(document)?;
                changes::replace("analyst.json", document)?;
                json(obj! { "ok" => true, "status" => self.analyst.status(), "message" => "Saved. The model is opened again at the next question." })
            }
            ["analyst", "download"] => {
                accept(data, &["url", "name", "sha256", "use"])?;
                json(obj! { "ok" => true, "download" => models::start_download(text(data, "url"), text(data, "name"), text(data, "sha256"), flag(data, "use"))?,
                    "message" => "Downloading in the background." })
            }
            ["analyst", "download", "cancel"] => {
                accept(data, &[])?;
                json(obj! { "ok" => true, "download" => models::cancel_download(), "message" => "Cancelling the download." })
            }
            ["analyst", "upload", "finish"] => {
                accept(data, &["name", "size", "use"])?;
                json(models::finish_upload(text(data, "name"), int(data, "size", 0).max(0) as u64, flag(data, "use"))?)
            }
            ["analyst", "models", "delete"] => {
                confirm(data, &["name"], "delete")?;
                let in_use = analyst::Settings::load().map(|settings| settings.model).unwrap_or_default();
                models::delete(text(data, "name"), &in_use)?;
                done("Deleted.")
            }
            ["analyst", "load"] => {
                accept(data, &[])?;
                json(obj! { "ok" => true, "status" => self.analyst.load()?, "message" => "Loading the model in the background." })
            }
            ["analyst", "unload"] => {
                accept(data, &[])?;
                json(obj! { "ok" => true, "status" => self.analyst.unload()?, "message" => "The model is closed and its memory freed." })
            }
            ["analyst", "ask"] => {
                accept(data, &["task", "question", "minutes", "alert"])?;
                let task = analyst::Task::parse(data)?;
                let job = self.analyst.ask(task, session.role.name()).map_err(|error| Failure(409, error))?;
                json(obj! { "ok" => true, "job" => job })
            }
            ["dns", "flush"] => {
                accept(data, &[])?;
                send_to_server("flush_dns", Json::object())
            }
            ["dns", "cache"] => {
                accept(data, &[])?;
                send_to_server("show_dns_cache", Json::object())
            }
            ["dns", "forget"] => {
                accept(data, &["name"])?;
                let name = crate::tunnel::dns::normalize(text(data, "name"))?;
                send_to_server("forget_dns", obj! { "name" => name })
            }
            ["dns", "rule"] => {
                accept(data, &["suffix", "action", "device"])?;
                done(views::set_dns_rule(data)?)
            }
            ["dns", "record"] => {
                accept(data, &["name", "type", "value", "ttl", "remove"])?;
                done(views::set_dns_record(data)?)
            }
            ["http-cache"] => {
                let plan = Plan::compile(data)?;
                settings::save_http_cache(&plan)?;
                self.configure(|_| ())?;
                done("Saved. The browser proxy uses these caches from now on.")
            }
            ["http-cache", "forget"] => {
                accept(data, &["url", "rule", "all"])?;
                if flag(data, "all") {
                    self.proxy.cache.clear();
                    return done("The HTTP cache is empty.");
                }
                let count = self.proxy.cache.forget(text(data, "url"), text(data, "rule"));
                done(format!("{count} cached {} forgotten.", if count == 1 { "page" } else { "pages" }))
            }
            ["dns", "blocklists", "update"] => {
                accept(data, &["id"])?;
                let only = Some(text(data, "id").to_string()).filter(|id| !id.is_empty());
                start_list_update(blocklists::configured()?, only)
            }
            ["sniffer"] => {
                accept(data, &["document"])?;
                let document = data.get("document").unwrap_or(&Json::Null);
                let config = sniffer::Config::compile(document)?;
                changes::replace("sniffer.json", document)?;
                let message = if config.honeypot.enabled {
                    "Saved. The server applies it within 3 s; the decoys answer only devices of the VPN."
                } else {
                    "Saved. The server applies it within 3 s."
                };
                json(obj! { "ok" => true, "settings" => config.describe(), "message" => message })
            }
            ["dns"] => {
                accept(data, &["document"])?;
                let document = data.get("document").unwrap_or(&Json::Null);
                let is_enabled = Zone::compile(document)?.enabled;
                changes::replace("dns.json", document)?;
                let message = "Saved. The server applies it within 3 s. Download the profiles again so that the devices use this DNS.";
                json(obj! { "ok" => true, "enabled" => is_enabled, "message" => message })
            }
            ["changes"] => {
                accept(data, &["file", "document", "reason"])?;
                let document = data.get("document").unwrap_or(&Json::Null);
                let mut staged = changes::prepare(text(data, "file"), document, &session.id, text(data, "reason"))?;
                if text(data, "file") == "policy.json" {
                    staged.set("simulation", simulate(document)?);
                }
                json(staged)
            }
            ["changes", "activate"] => {
                confirm(data, &["id"], "activate")?;
                if let Some(document) = changes::staged_policy(text(data, "id")) {
                    self.keeps_panel(request, &Policy::compile(&document)?)?;
                }
                json(changes::activate(text(data, "id"), &session.id, i64::from(self.address.port()))?)
            }
            ["snapshots", "restore"] => {
                confirm(data, &["id"], "restore")?;
                let result = snapshots::restore(text(data, "id"), &session.id)?;
                self.configure(|_| ())?;
                json(result)
            }
            ["evidence"] => {
                accept(data, &["reason", "peer", "flow", "redaction", "format", "alert_id"])?;
                json(evidence::request(data, &session.id, session.role.name())?)
            }
            ["evidence", "delete"] => {
                confirm(data, &["id"], "delete")?;
                json(evidence::delete(text(data, "id"))?)
            }
            ["ca"] => {
                confirm(data, &["step"], "rotate")?;
                let inventory = ca::rotate(&ca::dir(), text(data, "step"))?;
                json(obj! { "ok" => true, "inventory" => inventory, "message" => "Restart MITM and this panel to use the change." })
            }
            ["keylog"] => {
                accept(data, &["text", "clear"])?;
                if flag(data, "clear") {
                    keylog::clear()?;
                    return done("Key log removed from the server.");
                }
                let mut status = keylog::store(text(data, "text"))?;
                let message = format!("Key log stored: {} secrets for {} connections.", int(&status, "secrets", 0), int(&status, "connections", 0));
                status.set("ok", true).set("message", message);
                json(status)
            }
            ["sessions"] => json(self.access.invite(data)?),
            ["sessions", "revoke"] => json(self.access.revoke(data, &session.id)?),
            ["update"] => json(update::start(self, data)?),
            _ => Err(missing("Not found.")),
        }
    }

    /// The state of the traffic view: no profiles, commands or bodies.
    fn inspection(&self) -> Json {
        let (saved, state) = (mitm::settings(), self.state());
        let count = |value: &Json| items(value, "domains").len() as i64;
        obj! {
            "transparent" => obj! {
                "allDomains" => flag(&saved, "all_domains"), "domainCount" => count(&saved), "retainBodies" => flag(&saved, "retain_bodies"),
                "bodyLimit" => int(&saved, "body_limit", 0), "managedRunning" => self.services.is_active(Service::Mitm),
            },
            "proxy" => obj! {
                "allDomains" => flag(&state, "allDomains"), "domainCount" => count(&state), "retainBodies" => true, "bodyLimit" => int(&state, "bodyLimit", 0),
            },
            "coverage" => diagnostics::coverage(live_status().as_ref()),
        }
    }

    fn datastore(&self) -> Json {
        let (packets, inspected) = (packet_db(), mitm_db());
        obj! {
            "packets" => obj! { "path" => packets.to_string_lossy().into_owned(), "bytes" => db::size(&packets), "rows" => query::count(&packets) },
            "mitm" => obj! {
                "path" => inspected.to_string_lossy().into_owned(), "bytes" => db::size(&inspected),
                "requests" => store::count(&inspected, Kind::Requests), "connections" => store::count(&inspected, Kind::Connections),
                "bodiesRetained" => flag(&mitm::settings(), "retain_bodies"),
            },
            "proxy" => obj! { "requests" => self.proxy.captures.list("").len() as i64, "storage" => "memory only" },
        }
    }
}

/// Alerts name destinations and domains, which only roles that see traffic may read (`/api/manage/alerts`).
fn without_alert_details(mut security: Json) -> Json {
    let kept = ["id", "time", "at", "peer", "kind", "severity", "message", "action"];
    let alerts: Vec<Json> = items(&security, "alerts")
        .iter()
        .map(|alert| Json::Object(kept.iter().filter_map(|name| alert.get(name).map(|value| (name.to_string(), value.clone()))).collect()))
        .collect();
    if matches!(security, Json::Object(_)) {
        security.set("alerts", alerts);
    }
    security
}

/// The last download of block lists started from the panel.
static LIST_JOB: Mutex<Json> = Mutex::new(Json::Null);

/// Downloads in a thread of its own: the panel keeps answering, and the server loads the lists when it ends.
fn start_list_update(sources: Vec<blocklists::Source>, only: Option<String>) -> Answer {
    {
        let mut job = LIST_JOB.lock().unwrap_or_else(PoisonError::into_inner);
        if flag(&job, "running") {
            return Err(Failure(409, "The block lists are already being downloaded.".into()));
        }
        *job = obj! { "running" => true, "started" => crate::files::unix_now() };
    }
    let worker = std::thread::Builder::new().name("blocklist-update".into()).spawn(move || {
        let result = blocklists::update(&sources, only.as_deref());
        let reloaded = result.is_ok() && live_status().is_some() && commands::send("reload_blocklists", Json::object()).is_ok();
        let mut job = LIST_JOB.lock().unwrap_or_else(PoisonError::into_inner);
        *job = match result {
            Ok(report) => obj! { "running" => false, "finished" => crate::files::unix_now(), "report" => report, "reloaded" => reloaded },
            Err(error) => obj! { "running" => false, "finished" => crate::files::unix_now(), "error" => error },
        };
        emit("web", Level::Info, "blocklists.updated", obj! { "reloaded" => reloaded });
    });
    if let Err(error) = worker {
        *LIST_JOB.lock().unwrap_or_else(PoisonError::into_inner) = Json::Null;
        return Err(Failure(500, format!("Cannot start the download: {error}")));
    }
    json(obj! { "ok" => true, "message" => "Downloading the block lists; the server loads them when they are ready." })
}

/// Requests for the running server, which applies them within 3 s.
fn send_to_server(action: &str, fields: Json) -> Answer {
    if live_status().is_none() {
        return Err(Failure(409, "The VPN server is not running.".into()));
    }
    commands::send(action, fields)?;
    done("Sent. The server applies it within 3 s.")
}

/// What a policy would have done with the latest connections.
fn simulate(document: &Json) -> Res<Json> {
    let peers = config::list_peers()?;
    let names: HashMap<String, String> = peers.iter().map(|peer| (text(peer, "ip").into(), text(peer, "name").into())).collect();
    policy::simulate(document, &query::conversations(&packet_db()), &names)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::{home, mitm_db, write_json};
    use crate::mitm::exchange::Exchange;
    use crate::mitm::store::{Kind, Store};
    use crate::testkit::Sandbox;
    use crate::web::access::Access;
    use crate::web::{services::Services, Overrides};
    use crate::web::codes;

    const OWN: &str = "http://127.0.0.1:7000";

    struct Bench {
        app: Arc<App>,
        panel: Arc<Panel>,
        _sandbox: Sandbox,
    }

    fn bench() -> Bench {
        let sandbox = Sandbox::new();
        let access = Access::new("t".repeat(64), 7000, None).unwrap();
        let services = Services::new("/bin/false".into());
        let panel = Panel::new("127.0.0.1:7000".parse().unwrap(), "127.0.0.1:1".parse().unwrap(), access, Overrides::default(), services).unwrap();
        Bench { app: app(&panel), panel, _sandbox: sandbox }
    }

    impl Bench {
        fn send(&self, mut request: Request) -> (u16, Json, Response) {
            let response = self.app.dispatch(&mut request, false);
            (response.status, Json::parse(&response.body_text()).unwrap_or(Json::Null), response)
        }

        fn admin(&self, method: &str, target: &str) -> Request {
            Request::new(method, target).with_header("Host", &OWN[7..]).with_header("Authorization", &format!("Bearer {}", self.panel.access.token))
        }

        fn get(&self, target: &str) -> (u16, Json) {
            let (status, body, _) = self.send(self.admin("GET", target));
            (status, body)
        }

        fn post(&self, target: &str, body: &str) -> (u16, Json) {
            let (status, body, _) = self.send(with_body(self.admin("POST", target), body));
            (status, body)
        }
    }

    fn with_body(request: Request, body: &str) -> Request {
        request.with_header("Content-Type", "application/json").with_header("Content-Length", &body.len().to_string()).with_body(body)
    }

    #[test]
    fn the_panel_in_the_tunnel_answers_only_peers_and_signs_in_the_chosen_ones() {
        let bench = bench();
        let identity = crate::panel_tls::Identity { name: "vpn.internal".into(), addresses: vec!["10.77.0.1".parse().unwrap()] };
        bench.panel.tunnel.pretend(identity, "10.77.0.0/24", &[("10.77.0.2", "laptop", crate::web::access::Role::Analyst)]);
        let over_tls = |client: &str, host: &str, method: &str, target: &str| {
            let mut request = Request::new(method, target).with_header("Host", host);
            request.tls = true;
            request.client = format!("{client}:40000").parse().unwrap();
            request
        };
        let (status, body, response) = bench.send(over_tls("10.77.0.2", "vpn.internal", "GET", "/api/manage/state"));
        assert_eq!(status, 200, "{}", body.dump());
        assert!(response.headers.get("Alt-Svc").is_some_and(|value| value.contains("h3")) && response.headers.get("Strict-Transport-Security").is_some_and(|value| value.contains("max-age=0")));
        assert_eq!(bench.send(over_tls("10.77.0.3", "vpn.internal", "GET", "/api/manage/state")).0, 401, "a peer without a role signs in");
        assert_eq!(bench.send(over_tls("192.168.1.5", "vpn.internal", "GET", "/api/manage/state")).0, 403, "only the VPN");
        assert_eq!(bench.send(over_tls("10.77.0.2", "evil.example", "GET", "/api/manage/state")).0, 403, "DNS rebinding");
        assert_eq!(bench.send(over_tls("10.77.0.2", "10.77.0.1:443", "GET", "/api/manage/state")).0, 403, "only by its name");
        let foreign = with_body(over_tls("10.77.0.2", "vpn.internal", "POST", "/api/manage/web"), "{}").with_header("Origin", "https://evil.example");
        assert_eq!(bench.send(foreign).0, 403, "other sites cannot act with the address of the peer");
        let blind = with_body(over_tls("10.77.0.2", "vpn.internal", "POST", "/api/manage/web"), "{}");
        assert_eq!(bench.send(blind).0, 403, "a POST needs the Origin of the panel");
        let own = with_body(over_tls("10.77.0.2", "vpn.internal", "POST", "/api/manage/web"), "{}").with_header("Origin", "https://vpn.internal");
        assert_eq!(bench.send(own).0, 403, "an analyst may not change settings");
        let cookie = |request: Request| bench.send(request).2.headers.get("Set-Cookie").unwrap().to_string();
        let target = format!("/?token={}", bench.panel.access.token);
        assert!(cookie(over_tls("10.77.0.3", "vpn.internal", "GET", &target)).contains("Secure"));
        assert!(!cookie(Request::new("GET", &target).with_header("Host", &OWN[7..])).contains("Secure"), "the loopback has no TLS");
    }

    #[test]
    fn strangers_and_other_sites_are_refused() {
        let bench = bench();
        let status = |request: Request| bench.send(request).0;
        let local = |method: &str, target: &str| Request::new(method, target).with_header("Host", &OWN[7..]);
        assert_eq!(status(Request::new("GET", "/").with_header("Host", "evil.example:7000")), 403);
        assert_eq!(status(bench.admin("GET", "/").with_header("Origin", "http://evil.example")), 403);
        for (request, expected) in [
            (local("GET", "/"), 401), (local("GET", "/api/status"), 401), (local("GET", "/viewer/viewer.js"), 401), (local("GET", "/?token=bad"), 401),
            (local("GET", "/icon.svg"), 200), (local("GET", "/favicon.ico"), 204), (with_body(local("POST", "/api/auth/redeem"), r#"{"token": "bad"}"#), 401),
        ] {
            assert_eq!(status(request), expected);
        }
        let (code, _, opened) = bench.send(local("GET", &format!("/?token={}", bench.panel.access.token)));
        let cookie = opened.headers.get("Set-Cookie").unwrap().to_string();
        assert!(code == 303 && cookie.contains("HttpOnly") && cookie.contains("SameSite=Strict") && opened.headers.get("Location") == Some("/"));
        let cookie = cookie.split(';').next().unwrap();
        let page = bench.send(local("GET", "/").with_header("Cookie", cookie)).2;
        let policy = page.headers.get("Content-Security-Policy").unwrap();
        let nonce = policy.split("'nonce-").nth(1).unwrap().split('\'').next().unwrap();
        assert!(page.status == 200 && page.body_text().contains(nonce) && page.headers.get("X-Frame-Options") == Some("DENY"));
        // A browser must say that the action comes from this page.
        let clear = || with_body(local("POST", "/api/clear").with_header("Cookie", cookie), r#"{"confirm": "clear"}"#);
        assert_eq!((status(clear()), status(clear().with_header("Origin", OWN))), (403, 200));
        for _ in 0..20 {
            status(local("GET", "/api/status").with_header("Authorization", "Bearer bad"));
        }
        assert_eq!(status(local("GET", "/api/status").with_header("Authorization", "Bearer bad")), 429);
        assert_eq!(status(bench.admin("GET", "/api/status")), 200, "valid credentials still work");
    }

    #[test]
    fn root_codes_sign_in_once_and_signing_out_ends_it() {
        let bench = bench();
        let local = |method: &str, target: &str| Request::new(method, target).with_header("Host", &OWN[7..]);
        let code = codes::create(1).unwrap();
        let (status, _, opened) = bench.send(local("GET", &format!("/?code={code}")));
        assert_eq!((status, opened.headers.get("Location")), (303, Some("/")));
        let cookie = opened.headers.get("Set-Cookie").unwrap().split(';').next().unwrap().to_string();
        let page = |cookie: &str| bench.send(local("GET", "/").with_header("Cookie", cookie)).2;
        assert_eq!(page(&cookie).status, 200);
        let sessions = bench.send(local("GET", "/api/manage/sessions").with_header("Cookie", &cookie)).1;
        assert_eq!(text(&items(&sessions, "sessions")[0], "via"), "code", "an administrator session");
        let logout = || with_body(local("POST", "/api/auth/logout").with_header("Cookie", &cookie).with_header("Origin", OWN), "{}");
        let (status, _, ended) = bench.send(logout());
        assert!(status == 200 && ended.headers.get("Set-Cookie").unwrap().contains("Max-Age=0"));
        let refused = page(&cookie);
        assert!(refused.status == 401 && refused.headers.get("Content-Type").unwrap().starts_with("text/html"));
        assert!(refused.body_text().contains("vpn4hound-server code"));
        assert_eq!(bench.send(logout()).0, 401, "the session is gone");
        assert_eq!(bench.send(local("GET", &format!("/?code={code}"))).0, 401, "the code works once");
        assert_eq!(bench.post("/api/auth/logout", "{}").0, 400, "scripts have no session");
    }

    #[test]
    fn only_the_chosen_interfaces_reach_the_panel() {
        let bench = bench();
        let from = |client: &str, request: Request| Request { client: client.parse().unwrap(), ..request };
        let outside = || from("203.0.113.9:4000", Request::new("GET", "/api/status").with_header("Host", &OWN[7..]));
        assert_eq!(bench.send(outside()).0, 401, "every interface by default");
        let send = |client: &str, body: &str| bench.send(from(client, with_body(bench.admin("POST", "/api/manage/web"), body)));
        let choose = |client: &str, body: &str| send(client, body).0;
        let (_, refused, _) = send("203.0.113.9:4000", r#"{"interfaces": ["none0"]}"#);
        assert!(text(&refused, "error").contains("keep it"), "nobody cuts off their own connection: {refused:?}");
        assert_ne!(choose("127.0.0.1:4000", r#"{"interfaces": ["bad name"]}"#), 200);
        assert_eq!(choose("127.0.0.1:4000", r#"{"interfaces": ["none0"]}"#), 200);
        assert_eq!(bench.send(outside()).0, 403);
        assert_eq!(bench.get("/api/status").0, 200, "this computer always gets in");
        let state = bench.get("/api/manage/state").1;
        let panel = state.get("access").and_then(|access| access.get("panel")).unwrap();
        assert_eq!((text(panel, "host"), panel.get("everywhere"), panel.get("choice")), ("127.0.0.1", Some(&Json::Bool(false)), Some(&Json::parse(r#"["none0"]"#).unwrap())));
        assert_eq!(choose("127.0.0.1:4000", r#"{"interfaces": "all"}"#), 200);
        assert_eq!(bench.send(outside()).0, 401);

        // The proxy and the VPN listener have their own choice; it never locks anybody out of the panel.
        assert_eq!(choose("203.0.113.9:4000", r#"{"proxy_interfaces": []}"#), 200);
        assert_eq!(bench.panel.proxy.gate.choice(), Choice::Only(vec![]));
        assert!(!bench.panel.proxy.gate.allows("203.0.113.9:1".parse().unwrap()) && bench.panel.proxy.gate.allows("127.0.0.1:1".parse().unwrap()));
        bench.post("/api/manage/init", "{}");
        assert_eq!(bench.post("/api/manage/server", r#"{"interfaces": ["eth9"]}"#).0, 200);
        let state = bench.get("/api/manage/state").1;
        assert_eq!(state.get("access").and_then(|access| access.get("vpn")).and_then(|vpn| vpn.get("choice")), Some(&Json::parse(r#"["eth9"]"#).unwrap()));
        assert_ne!(bench.post("/api/manage/server", r#"{"interfaces": "some"}"#).0, 200);
    }

    #[test]
    fn views_by_protocol_and_their_changes() {
        let bench = bench();
        assert_eq!(bench.post("/api/manage/init", "{}").0, 200);
        crate::capture::tests::fill(crate::files::unix_now());
        let (status, traffic) = bench.get("/api/views/traffic?seconds=300");
        assert!(status == 200 && flag(&traffic, "available") && items(&traffic, "devices").len() > 1, "{traffic:?}");
        for view in ["dns", "http", "tls", "messages?protocol=ssh,tls"] {
            assert_eq!(bench.get(&format!("/api/views/{view}")).0, 200, "{view}");
        }
        assert!(bench.get("/api/views/tls").1.dump().contains("not inspected") && bench.get("/api/views/http").1.dump().contains("plain.example"));
        assert_eq!((bench.get("/api/views/nope").0, bench.get("/api/views/dns?seconds=1").0), (404, 400));

        // What was inspected belongs to the device that sent it.
        let store = Store::open(&mitm_db(), 100, 1 << 30).unwrap();
        for client in ["10.77.0.2", "10.77.0.3"] {
            let mut seen = Exchange::new("GET", "https://shop.example/", "HTTPS decrypted", 100);
            seen.facts.set("client", client).set("status", 200);
            store.add(Kind::Requests, &seen.finish(""));
        }
        let count = |query: &str| items(&bench.get(&format!("/api/views/http{query}")).1, "requests").len();
        assert_eq!((count(""), count("?device=10.77.0.3"), count("?device=10.77.0.9"), count("?search=shop")), (2, 1, 0, 2));

        // Caches of the browser proxy.
        let rules = r#"{"quota_mb": 32, "rules": [{"name": "news", "host": "news.example", "action": "keep", "ttl": 120}]}"#;
        assert_eq!(bench.post("/api/manage/http-cache", rules).0, 200);
        assert_eq!(bench.post("/api/manage/http-cache", r#"{"rules": [{"name": "x"}]}"#).0, 400);
        bench.panel.proxy.cache.put("http://news.example/a", 200, &vec![], &vec![], b"page");
        let cache = bench.get("/api/views/http").1.get("cache").cloned().unwrap();
        assert_eq!((text(&items(&cache, "entries")[0], "rule"), int(cache.get("plan").unwrap(), "quota_mb", 0)), ("news", 32));
        assert!(text(&bench.post("/api/manage/http-cache/forget", r#"{"rule": "news"}"#).1, "message").starts_with("1 "));
        assert_eq!(bench.post("/api/manage/http-cache/forget", r#"{"all": true}"#).0, 200);

        // Rules and records of the DNS.
        assert_eq!(bench.post("/api/manage/dns/cache", "{}").0, 409, "no server runs");
        assert_eq!(bench.get("/api/views/dns-cache").1.get("available"), Some(&Json::Bool(false)));
        write_json(&home().join("dns.json"), &Json::parse(r#"{"rules": [{"suffix": "corp.example", "action": "upstream", "upstream": "10.0.0.1"}]}"#).unwrap()).unwrap();
        for action in ["deny", "allow"] {
            assert_eq!(bench.post("/api/manage/dns/rule", &format!(r#"{{"suffix": "Ads.example.", "action": "{action}"}}"#)).0, 200);
        }
        assert_eq!(bench.post("/api/manage/dns/record", r#"{"name": "nas.home", "type": "a", "value": "10.0.0.5"}"#).0, 200);
        let document = || bench.get("/api/manage/dns").1.get("document").cloned().unwrap();
        assert_eq!((items(&document(), "rules").len(), text(&items(&document(), "rules")[1], "action")), (2, "allow"));
        assert_eq!(text(&items(&document(), "records")[0], "value"), "10.0.0.5");
        assert_eq!(bench.post("/api/manage/dns/rule", r#"{"suffix": "corp.example", "action": "remove"}"#).0, 400, "a rule with an upstream is edited by hand");
        assert_eq!(bench.post("/api/manage/dns/rule", r#"{"suffix": "ads.example", "action": "remove"}"#).0, 200);
        assert_eq!(bench.post("/api/manage/dns/record", r#"{"name": "nas.home", "type": "A", "value": "10.0.0.5", "remove": true}"#).0, 200);
        assert_eq!((items(&document(), "rules").len(), items(&document(), "records").len()), (1, 0));
        for bad in [r#"{"name": "x", "type": "A", "value": "nope"}"#, r#"{"name": "", "type": "A", "value": "1.1.1.1"}"#] {
            assert_eq!(bench.post("/api/manage/dns/record", bad).0, 400, "{bad}");
        }
        for (method, path, allowed) in [
            ("GET", "/api/views/dns", Permission::Evidence), ("POST", "/api/manage/dns/cache", Permission::Evidence), ("POST", "/api/manage/dns/forget", Permission::Services),
            ("POST", "/api/manage/http-cache/forget", Permission::Services), ("POST", "/api/manage/http-cache", Permission::Config), ("POST", "/api/manage/dns/rule", Permission::Config),
        ] {
            assert_eq!(needed(method, path), allowed, "{path}");
        }
    }

    #[test]
    fn roles_limit_what_a_guest_can_do() {
        let bench = bench();
        let (_, invite) = bench.post("/api/manage/sessions", r#"{"role": "auditor"}"#);
        let request = |method: &str, target: &str| Request::new(method, target).with_header("Host", &OWN[7..]);
        let opened = bench.send(request("GET", text(&invite, "path"))).2;
        let cookie = opened.headers.get("Set-Cookie").unwrap().split(';').next().unwrap().to_string();
        let guest = |target: &str| bench.send(request("GET", target).with_header("Cookie", &cookie)).0;
        assert_eq!((guest("/api/status"), guest("/api/packets"), guest("/api/manage/audit"), guest("/api/manage/sessions")), (200, 403, 200, 403));
        assert_eq!((guest("/api/manage/alerts"), guest("/api/manage/security")), (403, 200), "alerts name destinations: they are traffic");
        let (_, audit) = bench.get("/api/manage/audit?limit=50");
        let rows = items(&audit, "events");
        assert!(rows.iter().any(|row| text(row, "role") == "auditor" && text(row, "action") == "GET /api/manage/sessions" && int(row, "result", 0) == 403));
        assert!(!audit.dump().contains(&bench.panel.access.token));
    }

    #[test]
    fn the_security_view_hides_what_alerts_say_about_traffic() {
        let alert = obj! { "id" => "a", "kind" => "port_scan", "severity" => "high", "details" => obj! { "target" => "192.0.2.9" } };
        let shown = without_alert_details(obj! { "alerts" => vec![alert], "holds" => Json::array() });
        assert!(!shown.dump().contains("192.0.2.9") && text(&items(&shown, "alerts")[0], "kind") == "port_scan" && shown.get("holds").is_some());
        assert_eq!(without_alert_details(Json::Null), Json::Null);
    }

    #[test]
    fn the_sniffer_and_its_honeypot_are_set_from_the_panel() {
        let bench = bench();
        let (status, view) = bench.get("/api/manage/sniffer");
        assert_eq!(status, 200);
        assert!(!items(&view, "signatures").is_empty() && view.get("settings").and_then(|s| s.get("honeypot")).and_then(|h| h.get("enabled")) == Some(&Json::Bool(false)));
        // Without a server yet, a refused document answers 404 with the reason.
        let refused = bench.post("/api/manage/sniffer", r#"{"document": {"honeypot": {"enabled": true, "tcp": [443]}}}"#);
        assert!(refused.0 == 404 && refused.1.dump().contains("Port 443"), "{}", refused.1.dump());
        assert_ne!(bench.post("/api/manage/sniffer", r#"{"document": {"surprise": 1}}"#).0, 200);
        let (status, saved) = bench.post("/api/manage/sniffer", r#"{"document": {"signatures": false, "honeypot": {"enabled": true, "tcp": [22, 3389]}}}"#);
        assert_eq!(status, 200, "{}", saved.dump());
        let stored = crate::files::read_object(&crate::files::home().join("sniffer.json"));
        assert_eq!(stored.get("signatures"), Some(&Json::Bool(false)));
        assert!(crate::snapshots::FILES.contains(&"sniffer.json"));
    }

    #[test]
    fn the_analyst_reads_its_settings_and_only_queues_questions_with_a_model() {
        let bench = bench();
        assert_eq!(bench.post("/api/manage/init", "{}").0, 200);
        let (status, shown) = bench.get("/api/manage/analyst");
        assert_eq!((status, flag(shown.get("status").unwrap(), "configured")), (200, false));
        assert_eq!(bench.post("/api/manage/analyst/ask", r#"{"task": "triage"}"#).0, 409, "no model yet");
        let refused = bench.post("/api/manage/analyst", r#"{"document": {"model": "relative.gguf"}}"#);
        assert_eq!(refused.0, 400, "{}", refused.1.dump());
        assert_eq!(bench.post("/api/manage/analyst/ask", r#"{"task": "rm"}"#).0, 400);
        assert_eq!(bench.post("/api/manage/analyst", r#"{"document": {"model": "/nowhere/model.gguf"}}"#).0, 200);
        assert!(home().join("analyst.json").exists());
        let (status, asked) = bench.post("/api/manage/analyst/ask", r#"{"task": "search", "question": "DNS of the phone"}"#);
        assert_eq!(status, 200);
        let id = text(asked.get("job").unwrap(), "id").to_string();
        let mut job = Json::Null;
        for _ in 0..300 {
            job = bench.get(&format!("/api/manage/analyst/jobs/{id}")).1;
            if text(&job, "state") == "failed" {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(text(&job, "error").contains("no .gguf file"), "{}", job.dump());
        assert_eq!(bench.get("/api/manage/analyst/jobs/none").0, 404);
        assert_eq!(items(&bench.get("/api/manage/analyst/jobs").1, "jobs").len(), 1);
        assert_eq!(needed("GET", "/api/manage/analyst"), Permission::Telemetry);
        assert_eq!(needed("GET", &format!("/api/manage/analyst/jobs/{id}")), Permission::Evidence);
        assert_eq!(needed("POST", "/api/manage/analyst/ask"), Permission::Evidence);
        assert_eq!(needed("POST", "/api/manage/analyst/load"), Permission::Services);
        assert_eq!(needed("POST", "/api/manage/analyst"), Permission::Config);
        assert!(is_audited("POST", "/api/manage/analyst/ask"));
    }

    #[test]
    fn a_model_is_uploaded_in_pieces_chosen_and_deleted_from_the_panel() {
        let bench = bench();
        assert_eq!(bench.post("/api/manage/init", "{}").0, 200);
        let model = b"GGUF\x03\0\0\0weights".to_vec();
        let piece = |target: &str, body: &[u8], kind: &str| {
            let request = bench.admin("POST", target).with_header("Content-Type", kind).with_header("Content-Length", &body.len().to_string()).with_body(body);
            let (status, body, _) = bench.send(request);
            (status, body)
        };
        let target = |offset: usize| format!("{MODEL_UPLOAD}?name=small.gguf&offset={offset}&size={}", model.len());
        assert_eq!(piece(&target(0), &model[..6], "application/json").0, 415);
        assert_eq!(piece(&target(0), &model[..6], "application/octet-stream").0, 200);
        assert_eq!(piece(&format!("{MODEL_UPLOAD}?name=../x.gguf&offset=0&size=9"), &model, "application/octet-stream").0, 400);
        assert_eq!(piece(&target(6), &model[6..], "application/octet-stream").0, 200);
        let size = model.len();
        let (status, done) = bench.post("/api/manage/analyst/upload/finish", &format!(r#"{{"name": "small.gguf", "size": {size}, "use": true}}"#));
        assert_eq!(status, 200, "{}", done.dump());
        let files = bench.get("/api/manage/analyst").1;
        let listed = &items(files.get("files").unwrap(), "models")[0];
        assert!(flag(listed, "inUse") && text(listed, "name") == "small.gguf");
        assert_eq!(bench.post("/api/manage/analyst/models/delete", r#"{"name": "small.gguf", "confirm": "delete"}"#).0, 400, "in use");
        assert_eq!(bench.post("/api/manage/analyst", r#"{"document": {}}"#).0, 200);
        assert_eq!(bench.post("/api/manage/analyst/models/delete", r#"{"name": "small.gguf"}"#).0, 400, "needs confirm");
        assert_eq!(bench.post("/api/manage/analyst/models/delete", r#"{"name": "small.gguf", "confirm": "delete"}"#).0, 200);
        assert_eq!(bench.post("/api/manage/analyst/download", r#"{"url": "http://example.com/m.gguf"}"#).0, 400);
        assert!(!is_audited("POST", MODEL_UPLOAD) && is_audited("POST", "/api/manage/analyst/upload/finish"));
        assert_eq!(needed("POST", "/api/manage/analyst/models/delete"), Permission::Destructive);
        assert_eq!(needed("POST", MODEL_UPLOAD), Permission::Config);
    }

    #[test]
    fn bodies_are_checked_before_they_are_read() {
        let bench = bench();
        let status = |request: Request| bench.send(request).0;
        assert_eq!(status(bench.admin("POST", "/api/clear").with_body("{}")), 415);
        let post = || bench.admin("POST", "/api/clear").with_header("Content-Type", "application/json; charset=utf-8");
        assert_eq!((status(post()), status(post().with_header("Content-Length", "40000"))), (413, 413));
        assert_eq!((bench.post("/api/clear", "[]").0, bench.post("/api/clear", "{").0, bench.post("/api/clear", "{}").0), (400, 400, 400));
        assert_eq!((bench.get("/api/nothing").0, bench.post("/api/manage/nothing", "{}").0, bench.get("/api/flows/x").0, bench.get("/api/flows/9").0), (404, 404, 400, 404));
        assert_eq!(status(bench.admin("DELETE", "/api/status")), 405);
    }

    #[test]
    fn a_server_is_managed_from_start_to_end() {
        let bench = bench();
        assert_eq!(bench.get("/api/manage/peers/phone/download").0, 404);
        assert!(!flag(&bench.get("/api/manage/state").1, "initialized"));
        assert_eq!(bench.post("/api/manage/init", r#"{"listen": "0.0.0.0:51821"}"#).0, 200);
        assert_eq!(bench.post("/api/manage/init", "{}").0, 400, "keys are never replaced from the panel");
        assert_eq!(bench.post("/api/manage/peers", r#"{"name": "phone", "endpoint": "vpn.example:51821"}"#).0, 200);
        assert_eq!(bench.post("/api/manage/peers/phone/edit", r#"{"dns": ["9.9.9.9"]}"#).0, 200);
        assert_eq!(bench.post("/api/manage/server", r#"{"mtu": 1300}"#).0, 200);
        assert_eq!(bench.post("/api/manage/server", r#"{"private_key": "x"}"#).0, 400);
        assert_eq!((bench.post("/api/manage/server", r#"{"isolate": true}"#).0, bench.post("/api/manage/server", r#"{"isolate": 1}"#).0), (200, 400));
        assert_eq!(bench.post("/api/manage/mitm", r#"{"domains": ["a.example"]}"#).0, 200);
        assert_eq!(bench.post("/api/manage/web", r#"{"request_limit": 20, "socks": "127.0.0.1:9"}"#).0, 200);
        let (_, state) = bench.get("/api/manage/state");
        let part = |name: &str| state.get(name).unwrap();
        assert_eq!((int(part("server"), "mtu", 0), int(part("web"), "requestLimit", 0), text(part("web"), "socks")), (1300, 20, "127.0.0.1:9"));
        assert_eq!(
            part("peers").at(0).unwrap().dump(),
            r#"{"name":"phone","ip":"10.77.0.2","endpoint":"vpn.example:51821","dns":["9.9.9.9"],"full_tunnel":true,"panel":"off","trustsPanel":true}"#
        );
        assert_eq!(bench.post("/api/manage/peers/phone/edit", r#"{"panel": "root"}"#).0, 400);
        assert_eq!(bench.post("/api/manage/peers/phone/edit", r#"{"panel": "analyst"}"#).0, 200);
        assert_eq!(text(bench.get("/api/manage/state").1.get("peers").unwrap().at(0).unwrap(), "panel"), "analyst");
        let server = config::load().unwrap();
        assert!(!state.dump().contains(text(&server, "private_key")));
        let (status, profile) = bench.get("/api/manage/peers/phone/download");
        assert!(status == 200 && !text(&profile, "private_key").is_empty());

        assert_eq!(bench.post("/api/manage/policy", r#"{"document": {"default": "nope"}}"#).0, 400);
        assert!(!home().join("policy.json").exists());
        let document = r#"{"document": {"default": "drop", "rules": []}}"#;
        assert_eq!((bench.post("/api/manage/policy/simulate", document).0, bench.post("/api/manage/policy", document).0), (200, 200));
        assert_eq!(text(bench.get("/api/manage/policy").1.get("document").unwrap(), "default"), "drop");
        let (_, answer) = bench.post("/api/manage/policy/test", r#"{"query": {"peer": "phone", "name": "a.example"}}"#);
        assert_eq!((flag(&answer, "allowed"), text(&answer, "rule")), (false, "default"));
        assert!(flag(&bench.post("/api/manage/policy/regex", r#"{"pattern": "^a", "samples": ["ab"]}"#).1, "valid"));
        assert_eq!(bench.post("/api/manage/policy/blocked", "{}").0, 409, "no server runs");
        let mut from_phone = Request::new("POST", "/");
        from_phone.client = "10.77.0.2:4000".parse().unwrap();
        let rules = |text: &str| Policy::compile(&Json::parse(text).unwrap()).unwrap();
        assert!(bench.panel.keeps_panel(&from_phone, &rules(r#"{"default": "drop"}"#)).unwrap_err().contains("phone"));
        assert!(bench.panel.keeps_panel(&from_phone, &rules("{}")).is_ok() && bench.panel.keeps_panel(&Request::new("POST", "/"), &rules(r#"{"default": "drop"}"#)).is_ok());
        assert_eq!(bench.post("/api/manage/dns", r#"{"document": {"enabled": true, "upstreams": ["1.1.1.1"]}}"#).0, 200);
        let staged = bench.post("/api/manage/changes", r#"{"file": "policy.json", "document": {"default": "allow", "rules": []}, "reason": "test"}"#);
        assert!(staged.0 == 200 && staged.1.get("simulation").is_some());

        assert_eq!(bench.post("/api/manage/security", r#"{"document": {"rate_limits": [{"id": "x"}]}}"#).0, 400);
        assert!(!home().join("security.json").exists());
        let rules = r#"{"document": {"rate_limits": [{"id": "all", "peers": ["*"], "packets_per_second": 1000}], "response": {"enabled": true}}}"#;
        assert_eq!(bench.post("/api/manage/security", rules).0, 200);
        let (_, security) = bench.get("/api/manage/security");
        assert!(!text(&security, "version").is_empty() && security.get("example").is_some());
        let staged = bench.post("/api/manage/changes", r#"{"file": "security.json", "document": {"cooldown": 60}, "reason": "test"}"#);
        assert_eq!(staged.0, 200);
        assert_eq!(bench.post("/api/manage/security/quarantine", r#"{"peer": "ghost"}"#).0, 404);
        assert_eq!(bench.post("/api/manage/security/quarantine", r#"{"peer": "phone", "seconds": 60}"#).0, 409, "no server runs");
        assert_eq!((bench.post("/api/manage/dns/flush", "{}").0, bench.post("/api/manage/security/format", "{}").0), (409, 404));
        assert_eq!(bench.post("/api/manage/dns/blocklists/update", r#"{"id": "nope"}"#).0, 200, "the download runs in the background");
        let job = || bench.get("/api/manage/dns/blocklists").1.get("job").cloned().unwrap_or(Json::Null);
        let end = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while flag(&job(), "running") && std::time::Instant::now() < end {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(text(&job(), "error").contains("nope"));

        assert_eq!(bench.post("/api/manage/peers/phone/remove", r#"{"confirm": "other"}"#).0, 400);
        assert_eq!(bench.post("/api/manage/peers/phone/remove", r#"{"confirm": "phone"}"#).0, 200);
        let (_, list) = bench.get("/api/manage/snapshots");
        let newest = text(&items(&list, "snapshots")[0], "id").to_string();
        assert_eq!(bench.post("/api/manage/snapshots/restore", &format!(r#"{{"id": "{newest}", "confirm": "restore"}}"#)).0, 200);
        assert_eq!(items(&bench.get("/api/manage/state").1, "peers").len(), 1, "the removed peer is back");
    }

    #[test]
    fn every_view_answers_without_data() {
        let bench = bench();
        for path in [
            "/api/status", "/api/inspection", "/api/coverage", "/api/requests", "/api/packets", "/api/packets?limit=1", "/api/mitm-requests", "/api/flows",
            "/api/manage/state", "/api/manage/diagnostics", "/api/manage/events?limit=5", "/api/manage/logs/vpn", "/api/manage/audit",
            "/api/manage/sessions", "/api/manage/snapshots", "/api/manage/evidence", "/api/manage/changes", "/api/manage/dns", "/api/manage/policy",
            "/api/manage/datastore", "/api/manage/keylog", "/api/manage/ca", "/api/manage/export", "/api/manage/security", "/api/manage/alerts",
            "/api/manage/dns/blocklists", "/api/manage/sniffer",
        ] {
            let (status, body) = bench.get(path);
            assert!(status == 200 && !body.is_null(), "{path}: {status} {}", body.dump());
        }
        let pem = bench.send(bench.admin("GET", "/ca.pem")).2.body_text();
        assert!(pem.starts_with("-----BEGIN CERTIFICATE") && !pem.contains("PRIVATE"));
        assert_eq!(bench.send(bench.admin("GET", "/ca-next.pem")).0, 404);
        assert_eq!(bench.post("/api/manage/ca", r#"{"step": "prepare", "confirm": "rotate"}"#).0, 200);
        assert_eq!(bench.send(bench.admin("GET", "/ca-next.pem")).0, 200);
        for (path, body, expected) in [
            ("/api/manage/services/vpn/start", "{}", 400), ("/api/manage/services/x/start", "{}", 400), ("/api/manage/services/vpn/stop", "{}", 200),
            ("/api/manage/evidence", r#"{"reason": "x"}"#, 400), ("/api/manage/keylog", r#"{"clear": true}"#, 200), ("/api/fetch", r#"{"url": "ftp://x"}"#, 502),
        ] {
            let status = bench.post(path, body).0;
            assert!(status == expected || expected == 400 && status == 404, "{path}: {status}");
        }
    }
}

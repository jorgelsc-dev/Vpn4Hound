//! Commands of `vpn4hound-server`. Without one it runs the control panel.

use std::ffi::CString;
use std::io::ErrorKind;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command as Process, ExitCode};
use std::time::Duration;

use vpn4hound_common::process::is_root;
use vpn4hound_common::VERSION;
use wsbuilder::crypto::{base64_decode, hex, sha256};
use wsbuilder::ec::ed25519_verify;
use wsbuilder::Json;

use crate::events::{emit, recent, Level};
use crate::files::{flag, home, int, items, mitm_db, num, packet_db, read_json, read_limited, read_object, run_dir, text, unix_now, MAX_JSON};
use crate::mitm::ca;
use crate::mitm::store::{self, Kind};
use crate::policy::edit;
use crate::security::{self, commands};
use crate::tunnel::blocklists;
use crate::tunnel::config::{self, Init, OldPeers};
use crate::tunnel::server::{blocked_path, live_status, serve, status_path};
use crate::analyst::{self, Task};
use crate::web::{codes, unit};
use crate::{assistant, changes, diagnostics, evidence, mitm, panel_tls, snapshots, web, Res};

struct Command {
    name: &'static str,
    /// Values and options, as the help shows them. `[x]` is optional.
    usage: &'static str,
    help: &'static str,
    run: fn(&Given) -> Res<()>,
}

const COMMANDS: &[Command] = &[
    Command { name: "web", usage: "[--host IP] [--port N] [--proxy-port N] [--socks IP:PORT] [--all-domains] [--service] [--packets-db PATH]", help: "control panel (Web Manager): on this computer and, by its name, inside the VPN, which it starts. --host 0.0.0.0 also opens it to the networks of this computer. --service: started by systemd, prints no token", run: run_panel },
    Command { name: "enable", usage: "", help: "start the Web Manager with the computer (systemd)", run: |_| unit::control("enable") },
    Command { name: "disable", usage: "", help: "do not start the Web Manager with the computer", run: |_| unit::control("disable") },
    Command { name: "start", usage: "", help: "start the Web Manager as a service now", run: |_| unit::control("start") },
    Command { name: "stop", usage: "", help: "stop the Web Manager service and what it started", run: |_| unit::control("stop") },
    Command { name: "code", usage: "[--minutes N]", help: "one-time link to sign in to the Web Manager as administrator, without a password (10 min)", run: sign_in_code },
    Command { name: "chat", usage: "", help: "assistant that asks what to do", run: |_| assistant::chat() },
    Command { name: "up", usage: "", help: "VPN server; creates its configuration the first time", run: up },
    Command { name: "init", usage: "[--listen IP:PORT] [--subnet CIDR] [--subnet6 CIDR] [--force] [--backup] [--discard-peers]", help: "create the server keys and configuration", run: init },
    Command { name: "list-peers", usage: "[--json]", help: "where the VPN listens, and the devices with their VPN addresses (also list)", run: list_peers },
    Command { name: "suggest-endpoint", usage: "[--json]", help: "local address and UDP port of this server", run: suggest_endpoint },
    Command { name: "add-peer", usage: "NAME [ADDRESS:PORT]", help: "create the profile of a device, for the address of this server that it will call; the local one by default (also add)", run: add_peer },
    Command { name: "show-peer", usage: "NAME", help: "profile of a device, with its private key (also view, export-peer)", run: show_peer },
    Command { name: "ca", usage: "[panel|inspection]", help: "public CA to copy to a device, where vpn4hound-cli ca trusts it; the one of the panel by default", run: copy_ca },
    Command { name: "show-ca", usage: "", help: "public CA of the inspection", run: |_| show_ca(&ca::dir()) },
    Command { name: "show-client", usage: "NAME", help: "public CA and profile of a device", run: show_client },
    Command { name: "remove-peer", usage: "NAME", help: "delete a device (also del)", run: remove_peer },
    Command { name: "revoke-peer", usage: "NAME [--reason TEXT]", help: "refuse a device but keep its record", run: revoke_peer },
    Command { name: "peer-panel", usage: "NAME off|admin|operator|analyst|auditor", help: "let a device open https://vpn.internal in the VPN without signing in, with that role", run: peer_panel },
    Command { name: "rotate-peer", usage: "NAME [--grace SECONDS]", help: "new key for a device; the old one works for a while (300 s)", run: rotate_peer },
    Command { name: "isolate", usage: "on|off", help: "devices reach only the Internet: not each other, this computer or its networks", run: isolate },
    Command { name: "mitm", usage: "add|remove|list|ca|ca-info|ca-rotate|log|run [VALUE] [--all-domains]", help: "HTTPS inspection of chosen domains; ca-rotate takes prepare, activate or retire", run: run_mitm },
    Command { name: "snapshots", usage: "list|take|verify|restore [ID]", help: "copies of the configuration", run: run_snapshots },
    Command { name: "changes", usage: "list|history|prepare|activate [FILE|ID] [--file JSON] [--reason TEXT]", help: "policy and DNS changes that undo themselves if something breaks", run: run_changes },
    Command { name: "evidence", usage: "list|verify|replay|delete [ID]", help: "sealed packet captures", run: run_evidence },
    Command { name: "security", usage: "show|alerts|release|quarantine|throttle|unban [VALUE] [--seconds N] [--reason TEXT] [--limit N] [--json]", help: "rate limits, anomaly alerts and quarantines of the devices (security.json)", run: run_security },
    Command { name: "rules", usage: "list|add|remove|enable|disable|test|blocked|default|strict [VALUE] [MODE] [--action allow|drop|reject|limit|watch] [--peers A,B] [--domains A,B] [--domain-regex R] [--url-regex R] [--methods A,B] [--payload-regex R] [--dst CIDR,CIDR] [--proto A,B] [--ports N,N-N] [--direction in|out] [--days mon,tue] [--from HH:MM] [--to HH:MM] [--minutes N] [--down BYTES] [--up BYTES] [--packets N] [--flows N] [--alert low|medium|high] [--priority N] [--reason TEXT] [--address IP] [--name SITE] [--url URL] [--terminate] [--json]", help: "what each device may open: by site, address, port, hour or regular expression, with speed limits (policy.json). test DEVICE says what would happen", run: run_rules },
    Command { name: "analyst", usage: "status|model|models|download|search|ask|triage|explain [TEXT] [--name FILE] [--sha256 HEX] [--use] [--minutes N] [--fast] [--json]", help: "a local GGUF model that turns questions into traffic searches, triages alerts and explains them (analyst.json)", run: run_analyst },
    Command { name: "dns", usage: "status|flush|blocklists|update [ID] [--json]", help: "DNS of the server: cache and block lists", run: run_dns },
    Command { name: "status", usage: "", help: "devices and their traffic", run: |_| status() },
    Command { name: "diagnostics", usage: "[--json]", help: "why something does not work", run: run_diagnostics },
    Command { name: "logs", usage: "[--component all|web|vpn|capture|mitm|security] [--level INFO|WARNING|ERROR] [--limit N] [--follow] [--json]", help: "events, without traffic or keys", run: logs },
    Command { name: "update-verify", usage: "FILE SIGNATURE [--key PEM]", help: "check an Ed25519 signature; installs nothing", run: update_verify },
    Command { name: "watchdog", usage: "", help: "watch the change being applied (started by changes activate)", run: |_| watchdog() },
];

const ALIASES: [(&str, &str); 6] =
    [("asistente", "chat"), ("export-peer", "show-peer"), ("list", "list-peers"), ("add", "add-peer"), ("view", "show-peer"), ("del", "remove-peer")];

fn full_name(name: &str) -> &str {
    ALIASES.iter().find(|(alias, _)| *alias == name).map_or(name, |(_, name)| name)
}

/// What was written after a command.
#[derive(Debug, Default, PartialEq)]
struct Given {
    values: Vec<String>,
    options: Vec<(String, String)>,
}

impl Given {
    fn value(&self, at: usize) -> &str {
        self.values.get(at).map_or("", String::as_str)
    }

    fn option(&self, name: &str) -> Option<&str> {
        self.options.iter().rev().find(|(known, _)| known == name).map(|(_, value)| value.as_str())
    }

    fn has(&self, name: &str) -> bool {
        self.option(name).is_some()
    }

    fn number<T: std::str::FromStr>(&self, name: &str) -> Res<Option<T>> {
        self.option(name).map(|value| value.parse().map_err(|_| format!("{name} needs a valid number, not {value:?}."))).transpose()
    }
}

/// Reads arguments as the usage text of the command describes them.
fn parse(usage: &str, arguments: &[String]) -> Res<Given> {
    let words: Vec<&str> = usage.split(' ').collect();
    let find = |name: &str| words.iter().find(|word| word.trim_matches(['[', ']']) == name);
    let (mut given, mut arguments, mut only_values) = (Given::default(), arguments.iter(), false);
    while let Some(argument) = arguments.next() {
        if only_values || !argument.starts_with('-') || argument == "-" {
            given.values.push(argument.clone());
            continue;
        }
        if argument == "--" {
            only_values = true;
            continue;
        }
        let (name, attached) = argument.split_once('=').map_or((argument.as_str(), None), |(name, value)| (name, Some(value)));
        let word = find(name).ok_or_else(|| format!("Unknown option {name}."))?;
        // In the usage, "[--force]" stands alone and "[--port N]" does not.
        let value = match (word.ends_with(']'), attached) {
            (true, None) => String::new(),
            (true, Some(_)) => return Err(format!("{name} takes no value.")),
            (false, Some(value)) => value.into(),
            (false, None) => arguments.next().ok_or_else(|| format!("{name} needs a value."))?.clone(),
        };
        given.options.push((name.into(), value));
    }
    let values = words.iter().enumerate().filter(|(at, word)| {
        let is_value = word.trim_matches('[').starts_with(|c: char| c.is_alphabetic());
        is_value && !(*at > 0 && words[at - 1].starts_with("[--"))
    });
    let (required, optional): (Vec<_>, Vec<_>) = values.partition(|(_, word)| !word.starts_with('['));
    if given.values.len() < required.len() || given.values.len() > required.len() + optional.len() {
        return Err(format!("Expected: {usage}"));
    }
    Ok(given)
}

fn usage() -> String {
    let mut text = String::from("usage: vpn4hound-server [command]\n\nWithout a command it starts the control panel and prints its address. The client is vpn4hound-cli.\n\ncommands:\n");
    for command in COMMANDS {
        text += &format!("  {:<17} {}\n", command.name, command.help);
    }
    text + "\noptions:\n  -h, --help        this help, or that of a command\n  --version         show the version"
}

/// Runs one command in this process; the assistant uses it too.
pub fn run(name: &str, arguments: &[String]) -> Res<()> {
    let name = full_name(name);
    let command = COMMANDS.iter().find(|command| command.name == name).ok_or_else(|| format!("Unknown command {name:?}. See vpn4hound-server --help."))?;
    (command.run)(&parse(command.usage, arguments)?)
}

fn is_denied(path: &Path, access: libc::c_int) -> bool {
    let Ok(path) = CString::new(path.as_os_str().as_bytes()) else { return false };
    // SAFETY: a valid null-terminated path.
    unsafe { libc::access(path.as_ptr(), access) != 0 && std::io::Error::last_os_error().kind() == ErrorKind::PermissionDenied }
}

/// True when this user cannot do what the command needs.
fn needs_sudo(name: &str, arguments: &[String]) -> bool {
    match name {
        _ if is_root() => false,
        "update-verify" => false,
        "status" => is_denied(&status_path(), libc::R_OK),
        "up" | "enable" | "disable" | "start" | "stop" => true,
        "code" => {
            let folder = run_dir();
            is_denied(folder.ancestors().find(|folder| folder.exists()).unwrap_or(&folder), libc::W_OK | libc::X_OK)
        }
        "mitm" if arguments.first().is_some_and(|action| action == "run") => true,
        _ => {
            let folder = home();
            // Before the first run only the parent exists.
            let folder = folder.ancestors().find(|folder| folder.exists()).unwrap_or(&folder);
            is_denied(folder, libc::R_OK | libc::W_OK | libc::X_OK)
        }
    }
}

/// Replaces this process with itself under sudo, which asks for the password on the terminal. Returns on failure.
fn sudo(arguments: &[String]) -> String {
    let program = match std::env::current_exe() {
        Ok(program) => program,
        Err(error) => return format!("Cannot find this program: {error}"),
    };
    eprintln!("This needs administrator rights; asking sudo…");
    let variables = ["VPN4HOUND_HOME", "VPN4HOUND_RUN", "VPN4HOUND_DATA"].iter().filter_map(|name| Some(format!("{name}={}", std::env::var(name).ok()?)));
    let error = Process::new("sudo").args(["--", "/usr/bin/env"]).args(variables).arg(program).args(arguments).exec();
    format!("Cannot run sudo: {error}")
}

pub fn main() -> ExitCode {
    let mut arguments: Vec<String> = std::env::args().skip(1).filter(|argument| !matches!(argument.as_str(), "-v" | "--verbose")).collect();
    let first = arguments.first().cloned().unwrap_or_default();
    let is_help = |argument: &String| argument == "-h" || argument == "--help";
    if is_help(&first) {
        println!("{}", usage());
        return ExitCode::SUCCESS;
    }
    if first == "--version" {
        println!("vpn4hound-server {VERSION}");
        return ExitCode::SUCCESS;
    }
    if first.is_empty() || first.starts_with('-') {
        arguments.insert(0, "web".into());
    }
    let (name, rest) = (arguments[0].clone(), &arguments[1..]);
    if let Some(command) = COMMANDS.iter().find(|command| command.name == full_name(&name)).filter(|_| rest.iter().any(is_help)) {
        println!("usage: vpn4hound-server {name} {}\n\n{}", command.usage, command.help);
        return ExitCode::SUCCESS;
    }
    let is_service = matches!(name.as_str(), "up" | "web" | "watchdog") || name == "mitm" && rest.first().is_some_and(|action| action == "run");
    if !is_service {
        // Commands end quietly when nobody reads the rest (`logs | head`), like any other program. A service goes on.
        // SAFETY: no handler is installed and no other thread runs yet.
        unsafe { libc::signal(libc::SIGPIPE, libc::SIG_DFL) };
    }
    let result = if needs_sudo(&name, rest) { Err(sudo(&arguments)) } else { run(&name, rest) };
    let Err(error) = result else { return ExitCode::SUCCESS };
    let service = match name.as_str() {
        "up" => Some("vpn"),
        "web" => Some("web"),
        "mitm" if rest.first().is_some_and(|action| action == "run") => Some("mitm"),
        _ => None,
    };
    if let Some(service) = service.filter(|_| is_root()) {
        emit(service, Level::Error, "service.failed", Json::object());
    }
    eprintln!("error: {error}");
    ExitCode::FAILURE
}

// ---------------------------------------------------------------- Services

fn run_panel(given: &Given) -> Res<()> {
    // The Python panel starts this program with its own options after an update.
    if given.has("--packets-db") {
        eprintln!("--packets-db is ignored: packets are always in {}.", packet_db().display());
    }
    web::run(&web::Options {
        host: given.option("--host").map(String::from),
        port: given.number("--port")?,
        proxy_port: given.number("--proxy-port")?,
        socks: given.option("--socks").filter(|socks| !socks.is_empty()).map(String::from),
        all_domains: given.has("--all-domains"),
        service: given.has("--service"),
    })
}

fn sign_in_code(given: &Given) -> Res<()> {
    web::print_code(given.number("--minutes")?.unwrap_or(codes::DEFAULT_MINUTES))
}

fn up(_: &Given) -> Res<()> {
    if is_root() && !config::server_path().exists() {
        config::init_server(&Init::default())?;
        println!("Configuration created in {}.", home().display());
    }
    serve()
}

fn run_mitm(given: &Given) -> Res<()> {
    let (action, value) = (given.value(0), given.value(1));
    if given.has("--all-domains") && action != "run" {
        return Err("--all-domains goes with mitm run.".into());
    }
    match action {
        "add" | "remove" if value.is_empty() => Err(format!("Which domain? For example: mitm {action} example.com")),
        "add" | "remove" => mitm::edit_domains(value, action == "add"),
        "list" => {
            let domains = mitm::names(&mitm::settings(), "domains");
            println!("{}", if domains.is_empty() { "No domains: HTTPS stays encrypted.".into() } else { domains.join("\n") });
            Ok(())
        }
        "ca" if value == "next" => show_ca(&ca::dir().join("next")),
        "ca" => show_ca(&ca::dir()),
        "ca-info" => print_json(&ca::info(&ca::dir())),
        "ca-rotate" => {
            print_json(&ca::rotate(&ca::dir(), value)?)?;
            eprintln!("Restart MITM and the panel to use the change.");
            Ok(())
        }
        "log" => {
            for row in items(&store::list(&mitm_db(), Kind::Requests), "rows").iter().take(30) {
                let field = |name: &str| row.get(name).map_or("-".into(), |value| value.as_str().map_or_else(|| value.dump(), String::from));
                println!("{} {} {} {} {}", clock(num(row, "time")), field("client"), field("status"), field("method"), field("url"));
            }
            Ok(())
        }
        "run" => mitm::run(given.has("--all-domains")),
        _ => Err("Use mitm add, remove, list, ca, ca-info, ca-rotate, log or run.".into()),
    }
}

// ------------------------------------------------------------------- Peers

fn init(given: &Given) -> Res<()> {
    let old_peers = match (given.has("--backup"), given.has("--discard-peers")) {
        (true, true) => return Err("Choose --backup or --discard-peers, not both.".into()),
        (true, false) => Some(OldPeers::Backup),
        (false, true) => Some(OldPeers::Discard),
        _ => None,
    };
    let default = Init::default();
    let server = config::init_server(&Init {
        listen: given.option("--listen").unwrap_or(default.listen),
        subnet: given.option("--subnet").unwrap_or(default.subnet),
        subnet6: given.option("--subnet6"),
        force: given.has("--force"),
        old_peers,
    })?;
    println!("Server created in {}\nPublic key: {}", home().display(), text(&server, "public_key"));
    Ok(())
}

fn list_peers(given: &Given) -> Res<()> {
    let peers = config::list_peers()?;
    if given.has("--json") {
        println!("{}", Json::Array(peers).dump());
        return Ok(());
    }
    let state = if live_status().is_some() { "running" } else { "stopped; start it with: systemctl enable --now vpn4hound-server" };
    println!("VPN: UDP {} ({state})\n", text(&config::load()?, "listen"));
    if peers.is_empty() {
        println!("No devices yet. Add one with: vpn4hound-server add phone ADDRESS:PORT");
    }
    for peer in peers {
        let row = format!("{:<20} {:<15} {}", text(&peer, "name"), text(&peer, "ip"), if flag(&peer, "revoked") { "revoked" } else { "" });
        println!("{}", row.trim_end());
    }
    Ok(())
}

fn isolate(given: &Given) -> Res<()> {
    let is_on = match given.value(0) {
        "on" => true,
        "off" => false,
        _ => return Err("Use isolate on or isolate off.".into()),
    };
    config::isolate(is_on)?;
    println!("{}", if is_on { "Devices can reach only the Internet." } else { "Devices can also reach each other, this computer and its networks." });
    Ok(())
}

fn suggest_endpoint(given: &Given) -> Res<()> {
    let found = config::endpoint_suggestion(&config::load()?);
    if given.has("--json") {
        println!("{}", found.dump());
        return Ok(());
    }
    match text(&found, "suggestedHost") {
        "" => println!("No local address was found. Look for it with: ip -4 addr"),
        host => println!("Local address: {host}:{}", int(&found, "suggestedPort", 0)),
    }
    println!("From outside your network, clients need your public address or name instead.");
    Ok(())
}

fn warn_about_key() {
    eprintln!("WARNING: the profile has the private key of the device. Share it only through a safe channel.");
}

fn add_peer(given: &Given) -> Res<()> {
    let (name, mut endpoint) = (given.value(0), given.value(1).to_string());
    if endpoint.is_empty() {
        let found = config::endpoint_suggestion(&config::load()?);
        let host = Some(text(&found, "suggestedHost")).filter(|host| !host.is_empty()).ok_or("No local address was found: write ADDRESS:PORT after the name.")?;
        let host = if host.contains(':') { format!("[{host}]") } else { host.into() };
        endpoint = format!("{host}:{}", int(&found, "suggestedPort", 0));
        println!("The device will call {endpoint}. From outside your network it needs your public address: del {name}, then add {name} ADDRESS:PORT.");
    }
    let client = config::add_peer(name, &endpoint)?;
    println!("Device {name} created ({}): {}", text(&client, "address"), home().join(format!("peers/{name}.json")).display());
    warn_about_key();
    Ok(())
}

fn show_peer(given: &Given) -> Res<()> {
    let profile = config::export_peer(given.value(0))?;
    warn_about_key();
    print!("{profile}");
    Ok(())
}

fn remove_peer(given: &Given) -> Res<()> {
    let name = given.value(0);
    let is_known = config::find_peer(&config::load()?, name).is_some();
    // Also when it is not registered: it cleans up a leftover profile.
    config::remove_peer(name)?;
    println!("{}", if is_known { format!("Device {name} deleted.") } else { format!("There was no device {name}.") });
    Ok(())
}

fn show_ca(folder: &Path) -> Res<()> {
    print!("{}", ca::public_pem(folder)?);
    Ok(())
}

/// The certificate on standard output, alone, and what to do with it for the person who reads.
fn copy_ca(given: &Given) -> Res<()> {
    let pem = match given.value(0) {
        "" | "panel" => panel_tls::ca_pem()?,
        "inspection" => ca::public_pem(&ca::dir())?,
        _ => return Err("Use ca, ca panel or ca inspection.".into()),
    };
    let one_line: String = pem.lines().filter(|line| !line.starts_with('-')).collect();
    print!("{pem}");
    eprintln!("\nSHA-256 {}\nTo trust it on a device, run there (not as root; it asks for sudo):\n\nvpn4hound-cli ca {one_line}", panel_tls::fingerprint(&pem)?);
    Ok(())
}

fn show_client(given: &Given) -> Res<()> {
    // Both are read first, so an error never leaves half of it printed.
    let (profile, ca) = (config::export_peer(given.value(0))?, ca::public_pem(&ca::dir())?);
    warn_about_key();
    print!("=== Public CA (PEM) ===\n{ca}\n=== Profile of {} (JSON, with its private key) ===\n{profile}", given.value(0));
    Ok(())
}

fn revoke_peer(given: &Given) -> Res<()> {
    config::revoke_peer(given.value(0), given.option("--reason").unwrap_or("operator"))
}

fn peer_panel(given: &Given) -> Res<()> {
    let (name, role) = (given.value(0), given.value(1));
    config::set_panel_access(name, role)?;
    let panel = crate::tunnel::dns::panel_name();
    match role {
        "off" => println!("{name} signs in to the panel like anyone else."),
        _ => println!("{name} opens https://{panel}/ as {role} while connected. Copy its profile to the device again: it trusts the panel CA."),
    }
    Ok(())
}

fn rotate_peer(given: &Given) -> Res<()> {
    let name = given.value(0);
    config::rotate_peer(name, given.number("--grace")?.unwrap_or(300))?;
    println!("New key for {name}. Copy its profile to the device again: {}", home().join(format!("peers/{name}.json")).display());
    warn_about_key();
    Ok(())
}

// ----------------------------------------------------------- Configuration

fn print_json(value: &Json) -> Res<()> {
    println!("{}", value.dump_indent(2));
    Ok(())
}

/// Date and time in UTC.
fn clock(time: f64) -> String {
    wsbuilder::timeutil::iso_utc(time).chars().take(19).collect::<String>().replace('T', " ")
}

fn needs_id(given: &Given) -> Res<&str> {
    let command = given.value(0);
    Some(given.value(1)).filter(|id| !id.is_empty()).ok_or_else(|| format!("{command} needs an id; list shows them."))
}

fn run_snapshots(given: &Given) -> Res<()> {
    match given.value(0) {
        "list" => {
            for row in snapshots::list() {
                println!("{}  {}  {:<16}  {}", text(&row, "id"), clock(num(&row, "created")), text(&row, "author"), text(&row, "reason"));
            }
        }
        "take" => println!("{}", snapshots::take("manual", "cli")?.unwrap_or_else(|| "There is no configuration yet.".into())),
        "verify" => println!("{}: intact", text(&snapshots::verify(needs_id(given)?)?, "id")),
        "restore" => println!("{}", text(&snapshots::restore(needs_id(given)?, "cli")?, "message")),
        _ => return Err("Use snapshots list, take, verify or restore.".into()),
    }
    Ok(())
}

fn run_changes(given: &Given) -> Res<()> {
    match given.value(0) {
        "list" => {
            for row in changes::staged() {
                println!("{}  {}  {:<16}  {}", text(&row, "id"), text(&row, "file"), text(&row, "author"), text(&row, "reason"));
            }
            changes::window().map_or(Ok(()), |window| print_json(&window))
        }
        "history" => {
            changes::history(200).iter().for_each(|row| println!("{}", row.dump()));
            Ok(())
        }
        "prepare" => {
            let file = given.option("--file").ok_or("Use changes prepare policy.json|dns.json --file DOCUMENT.")?;
            print_json(&changes::prepare(given.value(1), &read_json(Path::new(file))?, "cli", given.option("--reason").unwrap_or(""))?)
        }
        "activate" => {
            println!("{}", text(&changes::activate(needs_id(given)?, "cli", 0)?, "message"));
            Ok(())
        }
        _ => Err("Use changes list, history, prepare or activate.".into()),
    }
}

fn watchdog() -> Res<()> {
    match changes::watch()? {
        Some(window) => print_json(&window),
        None => Err("No change is being watched.".into()),
    }
}

/// The key inside a `BEGIN PUBLIC KEY` file, if it is Ed25519.
fn ed25519_key(pem: &str) -> Option<Vec<u8>> {
    const HEADER: [u8; 12] = [0x30, 0x2a, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x03, 0x21, 0x00];
    let body = pem.split_once("-----BEGIN PUBLIC KEY-----")?.1.split_once("-----END PUBLIC KEY-----")?.0;
    let der = base64_decode(&body.split_whitespace().collect::<String>())?;
    der.strip_prefix(&HEADER).filter(|key| key.len() == 32).map(<[u8]>::to_vec)
}

fn update_verify(given: &Given) -> Res<()> {
    let read = |path: &Path, limit: usize| read_limited(path, limit).map_err(|e| format!("Cannot read {}: {e}", path.display()));
    let key = given.option("--key").map_or_else(|| home().join("update-signing.pub"), Into::into);
    let key = ed25519_key(&String::from_utf8_lossy(&read(&key, MAX_JSON)?)).ok_or("The key must be an Ed25519 public key in PEM.")?;
    let (data, raw) = (read(Path::new(given.value(0)), 1 << 30)?, read(Path::new(given.value(1)), MAX_JSON)?);
    // 64 raw bytes, or their base64 text.
    let signature = if raw.len() == 64 { Some(raw) } else { base64_decode(String::from_utf8_lossy(&raw).trim()) };
    if !signature.is_some_and(|signature| ed25519_verify(&key, &data, &signature)) {
        return Err("The signature does not match: do not install this file.".into());
    }
    println!("{}  {} bytes\nThe signature is valid. Take a snapshot before you install it.", hex(&sha256(&data)), data.len());
    Ok(())
}

// -------------------------------------------------------------------- State

fn run_evidence(given: &Given) -> Res<()> {
    match given.value(0) {
        "list" => {
            for row in evidence::list() {
                let truncated = if flag(&row, "truncated") { "  truncated" } else { "" };
                println!("{}  {} packets  {} bytes{truncated}  {}", text(&row, "id"), int(&row, "packets", 0), int(&row, "bytes", 0), text(&row, "reason"));
            }
        }
        "verify" => println!("{}: intact", text(&evidence::verify(needs_id(given)?)?.0, "sha256")),
        "replay" => evidence::replay(needs_id(given)?)?.iter().for_each(|line| println!("{line}")),
        "delete" => {
            evidence::delete(needs_id(given)?)?;
            println!("Deleted.");
        }
        _ => return Err("Use evidence list, verify, replay or delete.".into()),
    }
    Ok(())
}

fn status() -> Res<()> {
    if !status_path().exists() {
        return Err("The server is not running. Start it with: sudo vpn4hound-server up".into());
    }
    let status = read_json(&status_path())?;
    let age = unix_now() - num(&status, "updated");
    println!("Updated {age:.0} s ago{}", if live_status().is_none() { ": the server no longer runs" } else { "" });
    for peer in items(&status, "peers") {
        let endpoint = Some(text(peer, "endpoint")).filter(|endpoint| !endpoint.is_empty()).unwrap_or("-");
        let state = if flag(peer, "online") { "online" } else { "offline" };
        println!("{state:<8} {:<16} {:<15} {endpoint:<16} rx={} tx={}", text(peer, "name"), text(peer, "ip"), int(peer, "rx", 0), int(peer, "tx", 0));
    }
    Ok(())
}

/// A request for the running server.
fn ask_server(action: &str, fields: Json) -> Res<()> {
    if live_status().is_none() {
        return Err("The VPN server is not running.".into());
    }
    commands::send(action, fields)?;
    println!("Sent: the server applies it within 3 s (see vpn4hound-server security show).");
    Ok(())
}

fn run_analyst(given: &Given) -> Res<()> {
    let action = given.value(0);
    let rest = given.values.iter().skip(1).cloned().collect::<Vec<_>>().join(" ");
    let minutes = given.number::<i64>("--minutes")?.unwrap_or(15);
    let task = match action {
        "status" | "" => {
            let settings = analyst::Settings::load();
            if given.has("--json") {
                return print_json(&wsbuilder::obj! { "document" => analyst::document(), "valid" => settings.is_ok() });
            }
            match settings {
                Ok(settings) if settings.model.as_os_str().is_empty() => println!("No model. Choose one: vpn4hound-server analyst model /path/model.gguf"),
                Ok(settings) => println!(
                    "Model {} ({}), context {} tokens, answers up to {} tokens{}",
                    settings.model.display(), if analyst::is_model_file(&settings.model) { "found" } else { "missing" },
                    settings.max_context, settings.max_tokens, if settings.fast { ", fast int8" } else { "" }
                ),
                Err(error) => println!("analyst.json is invalid: {error}"),
            }
            return Ok(());
        }
        "model" => {
            let mut document = analyst::document();
            document.set("model", rest.as_str());
            if given.has("--fast") {
                document.set("fast", true);
            }
            analyst::Settings::compile(&document)?;
            changes::replace("analyst.json", &document)?;
            println!("Saved in analyst.json. The panel opens it at the next question.");
            return Ok(());
        }
        "models" => {
            let in_use = analyst::Settings::load().map(|settings| settings.model).unwrap_or_default();
            let listed = analyst::models::list(&in_use);
            if given.has("--json") {
                return print_json(&listed);
            }
            println!("{} ({} MiB free)", text(&listed, "dir"), int(&listed, "freeMb", 0));
            for model in items(&listed, "models") {
                println!("{} {:>8} MiB  {}", if flag(model, "inUse") { "*" } else { " " }, int(model, "sizeMb", 0), text(model, "name"));
            }
            return Ok(());
        }
        "download" => {
            let started = analyst::models::start_download(&rest, given.option("--name").unwrap_or(""), given.option("--sha256").unwrap_or(""), given.has("--use"))?;
            println!("Downloading {} to {}", text(&started, "name"), analyst::models::dir().display());
            loop {
                std::thread::sleep(Duration::from_secs(2));
                let job = analyst::models::download();
                match text(&job, "state") {
                    "running" => eprint!("\r{} of {} MiB   ", int(&job, "bytes", 0) >> 20, job.get("total").and_then(Json::as_i64).map_or("?".into(), |total| (total >> 20).to_string())),
                    "done" => {
                        println!("\nReady: {}{}", text(&job, "path"), if flag(&job, "chosen") { " (chosen in analyst.json)" } else { "" });
                        return Ok(());
                    }
                    _ => return Err(format!("Download {}: {}", text(&job, "state"), text(&job, "error"))),
                }
            }
        }
        "search" | "ask" => wsbuilder::obj! { "task" => action, "question" => rest.as_str(), "minutes" => minutes },
        "explain" => wsbuilder::obj! { "task" => action, "alert" => rest.as_str() },
        "triage" => wsbuilder::obj! { "task" => action, "minutes" => minutes },
        other => return Err(format!("Unknown analyst action {other:?}: status, model, search, ask, triage or explain.")),
    };
    let task = Task::parse(&task)?;
    eprintln!("Loading the model and thinking; it runs at low priority and may take a while...");
    let result = analyst::ask_now(&task, &analyst::gguf())?;
    if given.has("--json") {
        return print_json(&result);
    }
    let show_search = |search: Option<&Json>| {
        let query = search.map(|search| text(search, "query")).unwrap_or("");
        if !query.is_empty() {
            println!("Search: {query}  (in {})", search.map(|search| text(search, "source")).unwrap_or("packets"));
        }
    };
    match task {
        Task::Search { .. } => {
            show_search(Some(&result));
            println!("{}", text(&result, "why"));
        }
        Task::Ask { .. } => {
            println!("{}", text(&result, "answer"));
            show_search(result.get("search"));
        }
        Task::Triage { .. } => {
            println!("{}", text(&result, "summary"));
            for finding in items(&result, "findings") {
                println!("- [{}] {} ({}): {}", text(finding, "severity"), text(finding, "title"), text(finding, "device"), text(finding, "why"));
                show_search(finding.get("search"));
            }
            for line in items(&result, "next") {
                println!("Next: {}", line.as_str().unwrap_or(""));
            }
            for lead in items(&result, "leads") {
                println!("Alert {} [{}] {}", text(lead, "alert"), text(lead, "severity"), text(lead, "title"));
            }
        }
        Task::Explain { .. } => {
            println!("{}", text(&result, "explanation"));
            for (title, name) in [("Harmless", "benign"), ("Risky", "risky"), ("Check", "check")] {
                for line in items(&result, name) {
                    println!("{title}: {}", line.as_str().unwrap_or(""));
                }
            }
            show_search(result.get("search"));
        }
    }
    println!("({} in {} s; suggestions only, nothing was changed)", text(&result, "model"), num(&result, "seconds"));
    Ok(())
}

fn run_security(given: &Given) -> Res<()> {
    let (action, value) = (given.value(0), given.value(1));
    let needs = |what: &str| if value.is_empty() { Err(format!("Which {what}? For example: security {action} {}", if what == "device" { "phone" } else { "203.0.113.7" })) } else { Ok(()) };
    match action {
        "show" => {
            let active = live_status().and_then(|status| status.get("security").cloned());
            let saved = security::Config::compile(&security::document());
            if given.has("--json") {
                return print_json(&wsbuilder::obj! { "active" => active, "document" => security::document() });
            }
            match &saved {
                Ok(config) => println!(
                    "security.json {}: {} rate limits, detection {}, automatic response {}",
                    config.version, config.limits.len(), if config.detection { "on" } else { "off" },
                    if config.response.enabled { format!("{} from {} severity", config.response.action.name(), config.response.min_severity.name()) } else { "off".into() }
                ),
                Err(error) => println!("security.json is invalid: {error}"),
            }
            let Some(active) = active else {
                println!("The VPN server is not running.");
                return Ok(());
            };
            for hold in items(&active, "holds") {
                println!("HELD   {:<16} {:<10} {} s left ({}, by {})", text(hold, "peer"), text(hold, "action"), int(hold, "secondsLeft", 0), text(hold, "reason"), text(hold, "by"));
            }
            for ban in items(&active, "bans") {
                println!("BANNED {:<16} {} s left", text(ban, "ip"), int(ban, "secondsLeft", 0));
            }
            if let Some(Json::Object(counts)) = active.get("counts") {
                let counts: Vec<String> = counts.iter().map(|(kind, count)| format!("{kind}={}", count.as_i64().unwrap_or(0))).collect();
                println!("Alerts since the start: {}", if counts.is_empty() { "none".into() } else { counts.join(" ") });
            }
            Ok(())
        }
        "alerts" => {
            let alerts = security::recent_alerts(given.number("--limit")?.unwrap_or(20));
            if given.has("--json") {
                return print_json(&Json::Array(alerts));
            }
            if alerts.is_empty() {
                println!("No alerts.");
            }
            for alert in alerts {
                let details = alert.get("details").map(Json::dump).unwrap_or_default();
                println!("{} {:<6} {:<18} {:<16} {:<13} {details}", clock(num(&alert, "time")), text(&alert, "severity"), text(&alert, "kind"), text(&alert, "peer"), text(&alert, "action"));
            }
            Ok(())
        }
        "release" => needs("device").and_then(|_| ask_server("release", wsbuilder::obj! { "peer" => value })),
        "quarantine" | "throttle" => {
            needs("device")?;
            let seconds: i64 = given.number("--seconds")?.unwrap_or(600);
            ask_server(action, wsbuilder::obj! { "peer" => value, "seconds" => seconds, "reason" => given.option("--reason").unwrap_or("operator") })
        }
        "unban" => needs("address").and_then(|_| ask_server("unban", wsbuilder::obj! { "ip" => value })),
        _ => Err("Use security show, alerts, release NAME, quarantine NAME, throttle NAME or unban IP.".into()),
    }
}

/// The rule that the options of `rules add` describe.
fn rule_of(given: &Given) -> Res<Json> {
    let id = Some(given.value(1)).filter(|id| !id.is_empty()).ok_or("Name the rule: rules add no-games --action reject --domains games.example")?;
    let list = |name: &str| given.option(name).map(|text| text.split(',').map(str::trim).filter(|part| !part.is_empty()).map(String::from).collect::<Vec<_>>());
    let mut rule = wsbuilder::obj! { "id" => id, "action" => given.option("--action").ok_or("Say what it does with --action allow, drop, reject, limit or watch.")? };
    for (option, field) in [("--peers", "peers"), ("--domains", "domains"), ("--methods", "methods"), ("--dst", "dst"), ("--proto", "proto")] {
        if let Some(values) = list(option) {
            rule.set(field, values.into_iter().map(Json::from).collect::<Vec<_>>());
        }
    }
    let texts = [("--domain-regex", "domain_regex"), ("--url-regex", "url_regex"), ("--payload-regex", "payload_regex"), ("--direction", "direction"), ("--alert", "alert"), ("--reason", "reason")];
    for (option, field) in texts {
        if let Some(value) = given.option(option) {
            rule.set(field, value);
        }
    }
    if let Some(ports) = list("--ports") {
        let range = |text: &String| {
            let (low, high) = text.split_once('-').unwrap_or((text, text));
            Some(Json::Array(vec![Json::Int(low.parse().ok()?), Json::Int(high.parse().ok()?)]))
        };
        rule.set("ports", ports.iter().map(range).collect::<Option<Vec<_>>>().ok_or("--ports are numbers or ranges: 80,443,8000-8100")?);
    }
    if let Some(priority) = given.number::<i64>("--priority")? {
        rule.set("priority", priority);
    }
    if let Some(minutes) = given.number::<u32>("--minutes")? {
        rule.set("until", unix_now() + f64::from(minutes) * 60.0);
    }
    if given.has("--terminate") {
        rule.set("terminate", true);
    }
    if ["--days", "--from", "--to"].iter().any(|name| given.has(name)) {
        let mut schedule = Json::object();
        if let Some(days) = list("--days") {
            schedule.set("days", days.into_iter().map(Json::from).collect::<Vec<_>>());
        }
        for (option, field) in [("--from", "from"), ("--to", "to")] {
            if let Some(time) = given.option(option) {
                schedule.set(field, time);
            }
        }
        rule.set("schedule", schedule);
    }
    let mut limit = Json::object();
    for (option, field) in [("--down", "download_bytes_per_second"), ("--up", "upload_bytes_per_second"), ("--packets", "packets_per_second"), ("--flows", "new_flows_per_second")] {
        if let Some(rate) = given.number::<f64>(option)? {
            limit.set(field, rate);
        }
    }
    if limit != Json::object() {
        rule.set("limit", limit);
    }
    Ok(rule)
}

/// What a rule looks at, in a line.
fn describe_rule(rule: &Json) -> String {
    let skip = ["id", "action", "state", "author", "reason", "priority"];
    let Json::Object(fields) = rule else { return String::new() };
    let shown = fields.iter().filter(|(name, _)| !skip.contains(&name.as_str())).map(|(name, value)| match value {
        Json::Array(values) if values.iter().all(|value| value.as_str().is_some()) => format!("{name}={}", values.iter().filter_map(Json::as_str).collect::<Vec<_>>().join(",")),
        Json::Str(value) => format!("{name}={value}"),
        value => format!("{name}={}", value.dump()),
    });
    let shown = shown.collect::<Vec<_>>().join(" ");
    if shown.is_empty() { "everything".into() } else { shown }
}

fn run_rules(given: &Given) -> Res<()> {
    let (action, id) = (given.value(0), given.value(1));
    let saved = |version: String| {
        println!("Saved (version {version}).{}", if live_status().is_some() { " The server applies it within 3 s." } else { " It applies when the VPN server starts." });
    };
    match action {
        "list" => {
            let document = edit::document();
            let active = live_status().and_then(|status| status.get("policy").cloned()).unwrap_or(Json::Null);
            if given.has("--json") {
                return print_json(&wsbuilder::obj! { "document" => document, "active" => active });
            }
            let or = |name: &str| Some(text(&document, name)).filter(|value| !value.is_empty()).unwrap_or("allow").to_string();
            println!("Without a rule: {} (incoming: {}). Strict: {}.", or("default"), or("default_in"), if flag(&document, "strict") { "on" } else { "off" });
            let mut rules: Vec<&Json> = items(&document, "rules").iter().filter(|rule| text(rule, "state") != "deleted").collect();
            rules.sort_by(|a, b| int(b, "priority", 0).cmp(&int(a, "priority", 0)).then_with(|| text(a, "id").cmp(text(b, "id"))));
            for rule in rules {
                let hits = active.get("decisions").map_or(0, |decisions| int(decisions, text(rule, "id"), 0));
                let state = if text(rule, "state") == "disabled" { "off" } else { "on" };
                println!("{:>5} {:<20} {:<3} {:<7} {hits:>8} packets  {}", int(rule, "priority", 0), text(rule, "id"), state, text(rule, "action"), describe_rule(rule));
            }
            if let Some(error) = active.get("error").and_then(Json::as_str) {
                println!("policy.json was refused, the previous rules stay active: {error}");
            }
            Ok(())
        }
        "add" => {
            let rule = rule_of(given)?;
            edit::change(|document| edit::add(document, rule)).map(saved)
        }
        "remove" | "enable" | "disable" => {
            let state = match action {
                "remove" => "deleted",
                "enable" => "active",
                _ => "disabled",
            };
            edit::change(|document| edit::set_state(document, id, state)).map(saved)
        }
        "default" => {
            let field = match given.value(2) {
                "" | "out" => "default",
                "in" => "default_in",
                _ => return Err("Use rules default allow|drop [in].".into()),
            };
            edit::change(|document| {
                document.set(field, id);
                Ok(())
            })
            .map(saved)
        }
        "strict" if matches!(id, "on" | "off") => edit::change(|document| {
            document.set("strict", id == "on");
            Ok(())
        })
        .map(saved),
        "test" => {
            let mut query = wsbuilder::obj! { "peer" => id };
            for (option, field) in [("--address", "address"), ("--name", "name"), ("--url", "url"), ("--methods", "method"), ("--proto", "protocol"), ("--direction", "direction")] {
                if let Some(value) = given.option(option) {
                    query.set(field, value);
                }
            }
            if let Some(port) = given.number::<i64>("--ports")? {
                query.set("port", port);
            }
            let answer = edit::explain(&edit::document(), &query)?;
            if given.has("--json") {
                return print_json(&answer);
            }
            println!("{}: {}", if flag(&answer, "allowed") { "ALLOWED" } else { "BLOCKED" }, match text(&answer, "rule") {
                "default" => "no rule applies".into(),
                rule => format!("by {rule}"),
            });
            for (field, what) in [("limits", "slowed down by"), ("watches", "watched by")] {
                let rules: Vec<&str> = items(&answer, field).iter().filter_map(Json::as_str).collect();
                if !rules.is_empty() {
                    println!("  {what} {}", rules.join(", "));
                }
            }
            Ok(())
        }
        "blocked" => {
            let before = unix_now();
            if live_status().is_none() {
                return Err("The VPN server is not running.".into());
            }
            commands::send("show_blocked", Json::object())?;
            let end = std::time::Instant::now() + Duration::from_secs(8);
            let shown = loop {
                let shown = read_object(&blocked_path());
                if num(&shown, "at") >= before {
                    break shown;
                }
                if std::time::Instant::now() > end {
                    return Err("The server did not answer.".into());
                }
                std::thread::sleep(Duration::from_millis(200));
            };
            if given.has("--json") {
                return print_json(&shown);
            }
            if items(&shown, "rows").is_empty() {
                println!("Nothing was blocked since the server started.");
            }
            for row in items(&shown, "rows") {
                let port = row.get("port").and_then(Json::as_i64).map_or(String::new(), |port| format!(" port {port}"));
                println!("{} {:<16} {:<20} {:<5} {}{port} {} x{}", clock(num(row, "time")), text(row, "peer"), text(row, "rule"), text(row, "protocol"), text(row, "address"), text(row, "name"), int(row, "count", 1));
            }
            Ok(())
        }
        _ => Err("Use rules list, add ID, remove ID, enable ID, disable ID, test DEVICE, blocked, default allow|drop [in] or strict on|off.".into()),
    }
}

fn run_dns(given: &Given) -> Res<()> {
    let sources = blocklists::configured()?;
    match given.value(0) {
        "status" => {
            let dns = live_status().and_then(|status| status.get("dns").cloned()).ok_or("The VPN server is not running.")?;
            print_json(&dns)
        }
        "flush" => ask_server("flush_dns", Json::object()),
        "blocklists" => {
            let summary = blocklists::summary(&sources);
            if given.has("--json") {
                return print_json(&summary);
            }
            if sources.is_empty() {
                println!("No block lists in dns.json. Add one to \"blocklists\", for example {{\"id\": \"malware\", \"url\": \"https://…\", \"category\": \"malware\"}}.");
            }
            for list in items(&summary, "lists") {
                let updated = list.get("updated").and_then(Json::as_f64).map_or("never downloaded".into(), clock);
                let origin = Some(text(list, "url")).filter(|url| !url.is_empty()).unwrap_or(text(list, "file"));
                println!("{:<16} {:<9} {:>8} domains  {updated}  {origin}", text(list, "id"), text(list, "category"), int(list, "domains", 0));
            }
            Ok(())
        }
        "update" => {
            let report = blocklists::update(&sources, Some(given.value(1)).filter(|id| !id.is_empty()))?;
            for list in items(&report, "lists") {
                match flag(list, "ok") {
                    true => println!("{}: {} domains", text(list, "id"), int(list, "domains", 0)),
                    false => println!("{}: {}", text(list, "id"), text(list, "error")),
                }
            }
            if live_status().is_some() {
                commands::send("reload_blocklists", Json::object())?;
                println!("The running server loads them within a few seconds.");
            }
            Ok(())
        }
        _ => Err("Use dns status, flush, blocklists or update [ID].".into()),
    }
}

fn run_diagnostics(given: &Given) -> Res<()> {
    let report = diagnostics::diagnose(None);
    if given.has("--json") {
        return print_json(&report);
    }
    for check in items(&report, "checks") {
        println!("[{}] {}", text(check, "level").to_uppercase(), text(check, "message"));
    }
    println!("Recent events: vpn4hound-server logs --follow");
    Ok(())
}

fn logs(given: &Given) -> Res<()> {
    let (component, level) = (given.option("--component").unwrap_or("all"), given.option("--level").unwrap_or("INFO"));
    let limit = given.number("--limit")?.unwrap_or(100);
    let mut shown: Vec<Json> = Vec::new();
    loop {
        let found = recent(component, limit, level)?;
        let rows = items(&found, "rows");
        for row in rows.iter().filter(|row| !shown.contains(row)) {
            if given.has("--json") {
                println!("{}", row.dump());
                continue;
            }
            let Json::Object(fields) = row else { continue };
            let more = fields.iter().filter(|(name, _)| !["time", "level", "component", "event"].contains(&name.as_str()));
            let more: String = more.map(|(name, value)| format!(" {name}={}", value.dump())).collect();
            println!("{} {} {} {}{more}", text(row, "time"), text(row, "level"), text(row, "component"), text(row, "event"));
        }
        if !given.has("--follow") {
            return Ok(());
        }
        shown = rows.to_vec();
        std::thread::sleep(Duration::from_secs(1));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::Sandbox;

    fn words(line: &str) -> Vec<String> {
        line.split_whitespace().map(String::from).collect()
    }

    fn command(line: &str) -> Res<()> {
        let words = words(line);
        run(&words[0], &words[1..])
    }

    #[test]
    fn arguments_follow_the_usage() {
        let usage = COMMANDS.iter().find(|command| command.name == "web").unwrap().usage;
        let given = parse(usage, &words("--port 9000 --packets-db /old.db --all-domains --socks=127.0.0.1:1 --port 9001")).unwrap();
        assert_eq!((given.number::<u16>("--port").unwrap(), given.has("--all-domains"), given.option("--socks")), (Some(9001), true, Some("127.0.0.1:1")));
        for bad in ["--port", "--nope", "--all-domains=1", "value"] {
            assert!(parse(usage, &words(bad)).is_err(), "{bad}");
        }
        assert!(parse(usage, &words("--port 99999")).unwrap().number::<u16>("--port").is_err());
        assert_eq!(parse("NAME [--reason TEXT]", &words("-- -x")).unwrap().value(0), "-x");
        for (usage, line, is_valid) in [
            ("NAME ADDRESS:PORT", "a", false), ("NAME ADDRESS:PORT", "a b", true), ("NAME ADDRESS:PORT", "a b c", false), ("list|take [ID]", "list", true),
            ("list|take [ID]", "take x", true), ("list|take [ID]", "", false), ("NAME [--reason TEXT]", "a TEXT", false), ("", "a", false), ("", "", true),
        ] {
            assert_eq!(parse(usage, &words(line)).is_ok(), is_valid, "{usage}: {line}");
        }
        for command in COMMANDS {
            assert!(usage_is_readable(command), "{}", command.name);
        }
    }

    fn usage_is_readable(command: &Command) -> bool {
        super::usage().contains(command.help) && !command.usage.contains("  ")
    }

    #[test]
    fn a_configuration_is_managed() {
        let _sandbox = Sandbox::new();
        assert!(command("status").is_err() && command("list-peers").is_err() && command("nothing").is_err());
        for line in [
            "init --listen 0.0.0.0:5000", "add-peer phone vpn.example:5000", "list-peers", "list-peers --json", "suggest-endpoint", "isolate on", "isolate off", "show-peer phone",
            "export-peer phone", "rotate-peer phone --grace 60", "revoke-peer phone --reason lost", "mitm add Example.com", "mitm list", "mitm log", "ca", "ca panel",
            "snapshots take", "snapshots list", "changes list", "changes history", "evidence list", "diagnostics", "diagnostics --json", "logs --limit 5",
            "remove-peer phone", "add laptop 192.0.2.1:5000", "list", "view laptop", "revoke-peer laptop", "list", "del laptop",
        ] {
            command(line).unwrap_or_else(|error| panic!("{line}: {error}"));
        }
        assert_eq!(mitm::names(&mitm::settings(), "domains"), ["example.com"]);
        for line in [
            "init", "init --backup --discard-peers", "show-peer phone", "view laptop", "add", "del", "view", "mitm add", "mitm list --all-domains", "mitm fly", "snapshots verify",
            "snapshots verify nope", "changes prepare policy.json", "changes activate", "evidence verify x", "logs --limit 0", "watchdog", "rotate-peer x --grace soon",
        ] {
            assert!(command(line).is_err(), "{line}");
        }
    }

    #[test]
    fn signatures_are_checked() {
        // RFC 8032, test 2.
        let sandbox = Sandbox::new();
        let file = |name: &str| sandbox.root.join(name);
        let der = [&b"\x30\x2a\x30\x05\x06\x03\x2b\x65\x70\x03\x21\x00"[..], &unhex("3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c")].concat();
        let pem = format!("-----BEGIN PUBLIC KEY-----\n{}\n-----END PUBLIC KEY-----\n", wsbuilder::crypto::base64_encode(&der));
        std::fs::write(home().join("update-signing.pub"), &pem).unwrap();
        let signature = unhex("92a009a9f0d4cab8720e820b5f642540a2b27b5416503f8fb3762223ebdb69da085ac1e43e15996e458f3613d0f11d8c387b2eaeb4302aeeb00d291612bb0c00");
        std::fs::write(file("artifact"), [0x72]).unwrap();
        std::fs::write(file("raw"), &signature).unwrap();
        std::fs::write(file("text"), wsbuilder::crypto::base64_encode(&signature) + "\n").unwrap();
        std::fs::write(file("other"), [0x73]).unwrap();
        let verify = |data: &str, signature: &str| command(&format!("update-verify {} {}", file(data).display(), file(signature).display()));
        assert!(verify("artifact", "raw").is_ok() && verify("artifact", "text").is_ok());
        assert!(verify("other", "raw").is_err() && verify("artifact", "artifact").is_err());
        assert!(ed25519_key("-----BEGIN PUBLIC KEY-----\nAAAA\n-----END PUBLIC KEY-----").is_none());
    }

    fn unhex(text: &str) -> Vec<u8> {
        (0..text.len()).step_by(2).map(|at| u8::from_str_radix(&text[at..at + 2], 16).unwrap()).collect()
    }
}

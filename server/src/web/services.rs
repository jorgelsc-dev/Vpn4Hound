//! The VPN server and MITM as child processes of the panel. Only processes started here are ever stopped.

use std::fs::OpenOptions;
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use wsbuilder::{obj, Json};

use crate::events::{emit, logs_dir, tail, Level};
use crate::files::{create_private_dir, int, items, read_object};
use crate::tunnel::config;
use crate::tunnel::network;
use crate::tunnel::server::live_status;
use crate::{mitm, Res};

const STOP_TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Service {
    Vpn,
    Mitm,
}

impl Service {
    pub const ALL: [Service; 2] = [Service::Vpn, Service::Mitm];

    pub fn name(self) -> &'static str {
        if self == Service::Vpn { "vpn" } else { "mitm" }
    }

    fn unit(self) -> &'static str {
        if self == Service::Vpn { "vpn4hound-server.service" } else { "vpn4hound-mitm.service" }
    }

    pub fn parse(name: &str) -> Res<Service> {
        Service::ALL.into_iter().find(|service| service.name() == name).ok_or_else(|| "Unknown service.".into())
    }
}

pub struct Services {
    /// This same executable, which also has the commands of the services.
    program: PathBuf,
    children: Mutex<[Option<Child>; 2]>,
    /// Held during a whole action; `children` only for moments, so the panel keeps answering.
    acting: Mutex<()>,
}

fn is_alive(child: &mut Child) -> bool {
    matches!(child.try_wait(), Ok(None))
}

fn is_process(pid: i64) -> bool {
    pid > 0 && std::path::Path::new(&format!("/proc/{pid}")).exists()
}

/// Whether nobody holds this process in a terminal: systemd runs it, or what started it is gone.
fn is_detached(pid: i64) -> bool {
    // The name, in parentheses, may have spaces; the parent is the second field after it.
    let stat = |pid: &str| std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default();
    let own = stat(&pid.to_string());
    let Some(parent) = own.rsplit_once(')').and_then(|(_, rest)| rest.split_whitespace().nth(1)) else { return false };
    parent == "1" || stat(parent).contains("(systemd)")
}

fn terminate(pid: i64) {
    // SAFETY: plain kill(2).
    unsafe { libc::kill(pid as libc::pid_t, libc::SIGTERM) };
}

fn wait_end(service: Service, mut is_running: impl FnMut() -> bool) -> Res<()> {
    let end = Instant::now() + STOP_TIMEOUT;
    while is_running() {
        if Instant::now() > end {
            return Err(format!("{} is still stopping. Wait and try again.", service.name()));
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    Ok(())
}

fn held(service: Service, pid: i64) -> String {
    let what = if service == Service::Vpn { "This server" } else { "MITM" };
    format!("{what} was not started by the panel. Stop or restart it from its own terminal (process {pid}).")
}

/// Stops a service that this panel did not start, if nobody else is in charge of it. True if systemd did it, and
/// then with `restart` it runs again.
fn act_on_external(service: Service, pid: i64, action: &str) -> Res<bool> {
    let unit = service.unit();
    if network::run(&["systemctl", "show", "--property=MainPID", "--value", unit]).is_ok_and(|main| main.trim() == pid.to_string()) {
        return network::run(&["systemctl", action, unit]).map(|_| true);
    }
    if !is_detached(pid) || !network::is_server_process(pid) {
        return Err(held(service, pid));
    }
    terminate(pid);
    wait_end(service, || network::is_server_process(pid)).map(|_| false)
}

impl Services {
    pub fn new(program: PathBuf) -> Services {
        Services { program, children: Mutex::default(), acting: Mutex::default() }
    }

    fn children(&self) -> MutexGuard<'_, [Option<Child>; 2]> {
        self.children.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn pid(&self, service: Service) -> Option<u32> {
        self.children()[service as usize].as_mut().and_then(|child| is_alive(child).then(|| child.id()))
    }

    pub fn is_running(&self, service: Service) -> bool {
        self.pid(service).is_some()
    }

    /// The process of a service that this panel did not start.
    fn external(&self, service: Service) -> Option<i64> {
        let own = self.children()[service as usize].as_ref().map(|child| i64::from(child.id()));
        let owner = match service {
            Service::Vpn => live_status(),
            Service::Mitm => Some(read_object(&network::inspection_journal())).filter(|owner| network::is_server_process(int(owner, "pid", 0))),
        };
        owner.map(|owner| int(&owner, "pid", 0)).filter(|pid| own != Some(*pid) && is_process(*pid))
    }

    /// Runs, no matter who started it.
    pub fn is_active(&self, service: Service) -> bool {
        self.is_running(service) || self.external(service).is_some()
    }

    pub fn is_vpn_active(&self) -> bool {
        self.is_active(Service::Vpn)
    }

    pub fn status(&self) -> Json {
        let mut result = Json::object();
        for service in Service::ALL {
            let external = self.external(service).filter(|_| !self.is_running(service));
            let pid = self.pid(service);
            let mut children = self.children();
            let child = children[service as usize].as_mut();
            let is_owned = child.is_some();
            let exit = child.and_then(|child| child.try_wait().ok().flatten()?.code());
            result.set(service.name(), obj! {
                "running" => pid.is_some(), "owned" => is_owned, "pid" => pid.map(i64::from), "exitCode" => exit.map(i64::from),
                "external" => external.is_some(), "controllable" => external.is_none_or(is_detached),
            });
        }
        let status = live_status().unwrap_or_else(Json::object);
        let copy = |peer: &Json| {
            let field = |name: &&str| (name.to_string(), peer.get(name).cloned().unwrap_or(Json::Null));
            Json::Object(["name", "ip", "endpoint", "last_handshake", "rx", "tx", "online", "shared", "clockBehind"].iter().map(field).collect())
        };
        let security = status.get("security").map(|security| {
            let counts = |value: &Json| if let Some(Json::Object(counts)) = value.get("counts") { counts.iter().filter_map(|(_, count)| count.as_i64()).sum() } else { 0 };
            let high = items(security, "alerts").iter().filter(|alert| alert.get("severity").and_then(Json::as_str) == Some("high")).count();
            obj! {
                "alerts" => counts(security), "high" => high as i64, "holds" => items(security, "holds").len() as i64,
                "error" => security.get("error").filter(|error| !error.is_null()).is_some(),
            }
        });
        let mut vpn = result.get("vpn").cloned().unwrap_or_else(Json::object);
        vpn.set("security", security.unwrap_or(Json::Null));
        vpn.set("role", "server")
            .set("networkNamespace", status.get("network_namespace").cloned().unwrap_or(Json::Null))
            .set("hostRouting", "default route, policy rules and DNS unchanged; private gateway link only")
            .set("peers", items(&status, "peers").iter().map(copy).collect::<Vec<_>>());
        result.set("vpn", vpn);
        result
    }

    /// `start`, `stop` or `restart`; returns what to tell the operator.
    pub fn act(&self, service: Service, action: &str) -> Res<String> {
        if !["start", "stop", "restart"].contains(&action) {
            return Err("Unknown service action.".into());
        }
        let _acting = self.acting.lock().unwrap_or_else(PoisonError::into_inner);
        emit("web", Level::Info, "service.action", obj! { "state" => service.name(), "action" => action });
        if action != "start" {
            let external = self.external(service).filter(|_| !self.is_running(service));
            if let Some(pid) = external.filter(|pid| !is_detached(*pid)) {
                return Err(held(service, pid));
            }
            if service == Service::Vpn {
                self.stop(Service::Mitm)?; // it lives in the network that goes away
            }
            if let Some(pid) = external {
                let is_systemd = act_on_external(service, pid, action)?;
                if action == "stop" {
                    return Ok("Stopped.".into());
                } else if is_systemd {
                    return Ok(if service == Service::Vpn { "Server restarted. Start MITM again if it does not start at boot." } else { "MITM restarted." }.into());
                }
            }
            let was_running = self.stop(service)?;
            if action == "stop" {
                return Ok(if was_running { "Stopped." } else { "It was not running." }.into());
            }
        }
        if self.is_running(service) || service == Service::Mitm && self.is_active(service) {
            return Ok("It is already running.".into());
        }
        self.start(service)?;
        Ok(match service {
            Service::Vpn if action == "restart" => "Server restarted. Start MITM again when it is ready.",
            Service::Vpn => "Server started. Connect from vpn4hound-cli.",
            Service::Mitm if mitm::has_scope(&mitm::settings_path()) => "MITM started with the saved domains. The clients must trust the public CA.",
            Service::Mitm => "MITM started, but no domain is chosen, so HTTPS stays encrypted. Choose domains in the settings and restart MITM.",
        }
        .into())
    }

    fn start(&self, service: Service) -> Res<()> {
        config::load()?;
        match service {
            Service::Vpn if self.external(service).is_some() => {
                return Err("A server that this panel did not start is already running.".into());
            }
            Service::Mitm if !self.is_vpn_active() => return Err("Start the server first: MITM works inside its network.".into()),
            _ => {}
        }
        let explain = |e: std::io::Error| format!("Cannot start {}: {e}", service.name());
        create_private_dir(&logs_dir()).map_err(explain)?;
        let path = logs_dir().join(format!("{}.log", service.name()));
        let log = OpenOptions::new().append(true).create(true).mode(0o600).custom_flags(libc::O_NOFOLLOW).open(path).map_err(explain)?;
        let arguments: &[&str] = if service == Service::Vpn { &["up"] } else { &["mitm", "run"] };
        let mut command = Command::new(&self.program);
        command.args(arguments).stdin(Stdio::null()).stdout(log.try_clone().map_err(explain)?).stderr(log);
        let child = command.spawn().map_err(explain)?;
        self.children()[service as usize] = Some(child);
        Ok(())
    }

    /// Asks a child to end and waits for it. False if it was not running.
    fn stop(&self, service: Service) -> Res<bool> {
        let Some(pid) = self.pid(service) else { return Ok(false) };
        terminate(i64::from(pid)); // not reaped yet, so the pid is still its own
        wait_end(service, || self.is_running(service)).map(|_| true)
    }

    /// Starts the server with the panel: other devices open the panel only through it. Not when there is none yet, or
    /// when systemd starts it by itself.
    pub fn start_vpn(&self) {
        let by_systemd = || network::run(&["systemctl", "is-enabled", "--quiet", Service::Vpn.unit()]).is_ok();
        if config::load().is_err() || self.is_vpn_active() || by_systemd() {
            return;
        }
        if let Err(error) = self.act(Service::Vpn, "start") {
            eprintln!("The VPN did not start, so only this computer can open the panel: {error}");
        }
    }

    /// Starts what ran before an update. MITM waits for the network of the server.
    pub fn resume(&self, services: &[Service]) {
        for service in Service::ALL.into_iter().filter(|service| services.contains(service)) {
            let end = Instant::now() + Duration::from_secs(30);
            while service == Service::Mitm && live_status().is_none() && Instant::now() < end {
                std::thread::sleep(Duration::from_millis(500));
            }
            if let Err(error) = self.act(service, "start") {
                eprintln!("{} did not start again after the update: {error}", service.name());
                emit("web", Level::Error, "update.resume_failed", obj! { "state" => service.name() });
            }
        }
    }

    pub fn close(&self) {
        for service in [Service::Mitm, Service::Vpn] {
            if let Err(error) = self.stop(service) {
                eprintln!("{error}");
            }
        }
    }
}

/// The end of the output of a service.
pub fn log(name: &str) -> Res<Json> {
    let path = logs_dir().join(format!("{}.log", Service::parse(name)?.name()));
    Ok(obj! { "text" => tail(&path, 16 * 1024).unwrap_or_else(|_| "No service log yet.".into()) })
}

/// Services by their names, as an updated panel receives them.
pub fn names(list: &Json) -> Vec<Service> {
    list.as_array().into_iter().flatten().filter_map(|name| Service::parse(name.as_str()?).ok()).collect()
}

pub fn running(services: &Services) -> Vec<Service> {
    Service::ALL.into_iter().filter(|service| services.is_running(*service)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::{flag, text, unix_now, write_json};
    use crate::testkit::{mode, Sandbox};
    use crate::tunnel::server::status_path;
    use std::os::unix::fs::PermissionsExt;

    fn services(sandbox: &Sandbox, script: &str) -> Services {
        let program = sandbox.root.join("program");
        std::fs::write(&program, format!("#!/bin/sh\n{script}")).unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
        Services::new(program)
    }

    fn pretend_server(pid: i64) {
        write_json(&status_path(), &obj! { "role" => "server", "updated" => unix_now(), "pid" => pid, "peers" => vec![obj! { "name" => "a", "secret" => 1 }] }).unwrap();
    }

    #[test]
    fn children_start_log_and_stop_in_order() {
        let sandbox = Sandbox::new();
        let services = services(&sandbox, "echo \"run $*\"\nexec sleep 60\n");
        assert!(services.act(Service::Vpn, "start").is_err(), "not initialized");
        config::init_server(&config::Init::default()).unwrap();
        assert!(services.act(Service::Mitm, "start").unwrap_err().contains("server first"));
        services.act(Service::Vpn, "start").unwrap();
        assert!(services.act(Service::Mitm, "start").unwrap().contains("no domain"));
        assert!(services.act(Service::Vpn, "start").unwrap().contains("already"));
        assert_eq!(running(&services).len(), 2);
        let end = Instant::now() + Duration::from_secs(5);
        while !text(&log("mitm").unwrap(), "text").contains("run mitm run") && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(text(&log("mitm").unwrap(), "text"), "run mitm run\n");
        assert_eq!(mode(&logs_dir().join("vpn.log")), 0o600);
        services.act(Service::Vpn, "stop").unwrap();
        assert!(running(&services).is_empty());
        let vpn = services.status().get("vpn").cloned().unwrap();
        assert!(flag(&vpn, "owned") && !flag(&vpn, "running") && !flag(&vpn, "external"));
        assert!(services.act(Service::Vpn, "stop").is_ok() && services.act(Service::Vpn, "fly").is_err() && log("../x").is_err());
    }

    #[test]
    fn a_server_of_someone_else_is_left_alone() {
        let sandbox = Sandbox::new();
        config::init_server(&config::Init::default()).unwrap();
        let services = services(&sandbox, "exec sleep 60\n");
        pretend_server(1);
        assert!(flag(services.status().get("vpn").unwrap(), "external"));
        assert_eq!(services.status().get("vpn").unwrap().get("peers").unwrap().at(0).unwrap().get("secret"), None);
        for action in ["start", "stop", "restart"] {
            assert!(services.act(Service::Vpn, action).is_err());
        }
        services.act(Service::Mitm, "start").unwrap();
        services.close();
        assert!(running(&services).is_empty());

        // An inspection that runs somewhere else, such as its systemd unit.
        let mut other = Command::new("sh").args(["-c", "sleep 60; true", "vpn4hound"]).spawn().unwrap();
        write_json(&network::inspection_journal(), &obj! { "pid" => i64::from(other.id()) }).unwrap();
        let mitm = services.status().get("mitm").cloned().unwrap();
        assert!(flag(&mitm, "external") && !flag(&mitm, "running") && !flag(&mitm, "controllable"));
        assert!(services.act(Service::Mitm, "start").unwrap().contains("already"));
        assert!(services.act(Service::Mitm, "stop").unwrap_err().contains("own terminal"));
        other.kill().unwrap();
        other.wait().unwrap();
        assert!(!services.is_active(Service::Mitm));
    }

    #[test]
    fn a_child_that_died_is_reported() {
        let sandbox = Sandbox::new();
        config::init_server(&config::Init::default()).unwrap();
        let services = services(&sandbox, "exit 3\n");
        services.act(Service::Vpn, "start").unwrap();
        let end = Instant::now() + Duration::from_secs(5);
        while services.is_running(Service::Vpn) && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(5));
        }
        let vpn = services.status().get("vpn").cloned().unwrap();
        assert_eq!((int(&vpn, "exitCode", 0), vpn.get("pid")), (3, Some(&Json::Null)));
    }
}

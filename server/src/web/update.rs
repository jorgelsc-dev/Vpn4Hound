//! Update of the installed package from the panel. The new version takes the place of this process and keeps its
//! address, sessions and services.

use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::process::CommandExt;
use std::process::Command;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use vpn4hound_common::updates::{self, Package, Release};
use vpn4hound_common::VERSION;
use wsbuilder::{obj, Json};

use crate::events::{emit, Level};
use crate::files::{only_fields, text, unix_now};
use crate::web::services::{running, Service};
use crate::web::Panel;
use crate::Res;

pub const PACKAGE: Package = Package { name: "vpn4hound-server" };
/// Seconds that the answer of GitHub is used again.
const FRESH: f64 = 6.0 * 3600.0;
/// Environment variable with the descriptor of the handoff. Its content never goes in arguments or variables.
const HANDOFF: &str = "VPN4HOUND_PANEL_HANDOFF_FD";

struct State {
    checked: f64,
    result: Json,
    release: Option<Release>,
    job: Json,
}

pub struct Updater(Mutex<State>);

impl Default for Updater {
    fn default() -> Updater {
        Updater(Mutex::new(State { checked: 0.0, result: Json::Null, release: None, job: obj! { "state" => "idle" } }))
    }
}

impl Updater {
    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn check(&self) {
        let mut result = obj! {
            "current" => VERSION, "latest" => Json::Null, "available" => false, "installable" => false, "reason" => "", "releaseUrl" => "",
            "notes" => "", "package" => PACKAGE.name,
        };
        let mut release = None;
        match updates::check(PACKAGE, Duration::from_secs(5)) {
            Ok(status) => {
                let found = status.release;
                result.set("latest", found.version.as_str()).set("releaseUrl", found.url.as_str()).set("notes", found.notes.as_str());
                result.set("published", found.published.as_str()).set("reason", status.reason);
                result.set("available", status.available).set("installable", status.installable);
                release = Some(found);
            }
            Err(error) => drop(result.set("error", error)),
        }
        let mut state = self.state();
        (state.checked, state.result, state.release) = (unix_now(), result, release);
    }

    pub fn status(&self, refresh: bool) -> Json {
        if refresh || unix_now() - self.state().checked > FRESH {
            self.check(); // without the lock: the network may be slow
        }
        let state = self.state();
        let mut result = state.result.clone();
        result.set("checked", state.checked).set("job", state.job.clone());
        result
    }

    fn step(&self, name: &str) {
        self.state().job.set("state", name);
    }
}

/// Starts the update that the operator confirmed, in the background.
pub fn start(panel: &Arc<Panel>, data: &Json) -> Res<Json> {
    if !only_fields(data, &["confirm", "version"]) || text(data, "confirm") != "install" {
        return Err("Send {\"confirm\": \"install\", \"version\": \"X.Y.Z\"}.".into());
    }
    let status = panel.updater.status(true);
    let mut state = panel.updater.state();
    if !["idle", "failed"].contains(&text(&state.job, "state")) {
        return Err("An update is already in progress.".into());
    }
    let version = text(&status, "latest").to_string();
    let release = state.release.take().filter(|_| status.get("installable").is_some_and(Json::truthy) && version == text(data, "version"));
    let Some(release) = release else {
        let reason = [text(&status, "error"), text(&status, "reason")].into_iter().find(|reason| !reason.is_empty());
        return Err(reason.unwrap_or("That version is not the latest one that can be installed.").into());
    };
    state.job = obj! { "state" => "downloading", "version" => version.as_str(), "from" => VERSION, "started" => unix_now() };
    let answer = obj! {
        "ok" => true, "job" => state.job.clone(),
        "message" => format!("Updating to {version}: the panel restarts and starts again the services that run now."),
    };
    drop(state);
    let panel = panel.clone();
    std::thread::spawn(move || {
        if let Err(error) = install(&panel, &release) {
            emit("web", Level::Error, "update.failed", obj! { "version" => version });
            let mut state = panel.updater.state();
            state.job.set("state", "failed").set("error", error.chars().take(600).collect::<String>());
            state.checked = 0.0; // the release was taken
        }
    });
    Ok(answer)
}

fn install(panel: &Panel, release: &Release) -> Res<()> {
    let file = updates::download(PACKAGE, release, Duration::from_secs(120))?;
    let services = running(&panel.services);
    panel.updater.step("stopping");
    for service in services.iter().rev() {
        panel.services.act(*service, "stop")?;
    }
    panel.updater.step("installing");
    if let Err(error) = updates::install(&file, Duration::from_secs(600)) {
        panel.services.resume(&services); // the previous version is still there
        return Err(error);
    }
    emit("web", Level::Info, "update.installed", obj! { "version" => release.version.as_str() });
    panel.updater.step("restarting");
    panel.restart(services);
    Ok(())
}

/// Deletes the link by which a panel up to 0.13.3 finds this version (see packaging/server/postinst).
pub fn forget_old_name() {
    let link = std::path::Path::new("/usr/bin/Vpn4HoundServer");
    if link.is_symlink() {
        let _ = std::fs::remove_file(link);
    }
}

/// What the previous version left for this process.
pub fn receive() -> Json {
    let Some(fd) = std::env::var(HANDOFF).ok().and_then(|text| text.parse().ok()).filter(|fd| *fd > 2) else { return Json::Null };
    std::env::remove_var(HANDOFF);
    // SAFETY: the previous version opened this descriptor for us and nobody else knows about it.
    let pipe = std::fs::File::from(unsafe { OwnedFd::from_raw_fd(fd) });
    let mut text = String::new();
    let _ = std::io::Read::read_to_string(&mut std::io::Read::take(pipe, 1 << 20), &mut text);
    Json::parse(&text).unwrap_or(Json::Null)
}

/// Replaces this process with the installed version. Returns only on failure.
pub fn hand_over(panel: &Panel, services: &[Service]) -> String {
    let services = Json::Array(services.iter().map(|service| service.name().into()).collect());
    let (host, port) = (panel.address.ip().to_string(), i64::from(panel.address.port()));
    let state = obj! { "token" => panel.access.token.as_str(), "host" => host, "port" => port, "sessions" => panel.access.export(), "services" => services };
    // SAFETY: a plain call with a valid name; without MFD_CLOEXEC the new version inherits it.
    let fd = unsafe { libc::memfd_create(c"handoff".as_ptr(), 0) };
    if fd < 0 {
        return std::io::Error::last_os_error().to_string();
    }
    // SAFETY: just created and owned here.
    let mut file = std::fs::File::from(unsafe { OwnedFd::from_raw_fd(fd) });
    let written = std::io::Write::write_all(&mut file, state.dump().as_bytes()).and_then(|()| std::io::Seek::rewind(&mut file));
    if let Err(error) = written {
        return error.to_string();
    }
    println!("Update installed. Starting the new version…");
    let mut command = Command::new(format!("/usr/bin/{}", PACKAGE.name));
    command.args(std::env::args_os().skip(1)).env(HANDOFF, file.as_raw_fd().to_string()).exec().to_string()
}

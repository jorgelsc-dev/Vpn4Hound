//! The Web Manager as a systemd service: `vpn4hound-server enable|disable|start|stop`.
//!
//! The .deb ships `vpn4hound-web.service`. Without it (a copy built by hand) the first `enable` or `start` writes
//! one in /etc/systemd/system that runs this same executable.

use std::path::Path;
use std::time::{Duration, Instant};

use crate::files::int;
use crate::tunnel::network;
use crate::web::codes;
use crate::Res;

pub const UNIT: &str = "vpn4hound-web.service";
const SHIPPED: [&str; 3] = ["/etc/systemd/system", "/usr/lib/systemd/system", "/lib/systemd/system"];

/// The unit, for an executable at `program`.
pub fn text(program: &Path) -> String {
    format!(
        "# Vpn4Hound Web Manager: the control panel, on this computer and, by its name, inside the VPN.\n\
         # Sign in with the one-time link of: vpn4hound-server code\n\
         [Unit]\n\
         Description=Vpn4Hound Web Manager\n\
         Documentation=https://github.com/jorgelsc-dev/vpn4hound\n\
         Wants=network-online.target\n\
         After=network-online.target\n\
         StartLimitIntervalSec=0\n\
         \n\
         [Service]\n\
         ExecStart={} web --service\n\
         # The panel stops the services it started before it ends.\n\
         KillMode=mixed\n\
         Restart=on-failure\n\
         RestartSec=5\n\
         \n\
         [Install]\n\
         WantedBy=multi-user.target\n",
        program.display()
    )
}

fn systemctl(arguments: &[&str]) -> Res<String> {
    network::run(&[&["systemctl"], arguments].concat())
}

fn ensure_unit() -> Res<()> {
    if SHIPPED.iter().any(|folder| Path::new(folder).join(UNIT).exists()) {
        return Ok(());
    }
    let program = std::env::current_exe().map_err(|e| format!("Cannot find this program: {e}"))?;
    let path = Path::new(SHIPPED[0]).join(UNIT);
    std::fs::write(&path, text(&program)).map_err(|e| format!("Cannot write {}: {e}", path.display()))?;
    println!("Created {}.", path.display());
    systemctl(&["daemon-reload"]).map(drop)
}

/// The panel that runs outside systemd, if one does.
fn foreground_panel() -> Option<i64> {
    let pid = int(&codes::running()?, "pid", 0);
    let main = systemctl(&["show", "--property=MainPID", "--value", UNIT]).ok()?;
    (main.trim() != pid.to_string()).then_some(pid)
}

pub fn control(action: &str) -> Res<()> {
    if !Path::new("/run/systemd/system").exists() {
        return Err("systemd does not run on this computer: start the Web Manager with vpn4hound-server (it stops with Ctrl+C).".into());
    }
    match action {
        "enable" => {
            ensure_unit()?;
            systemctl(&["enable", UNIT])?;
            println!("The Web Manager starts with the computer. Start it now with: vpn4hound-server start");
        }
        "disable" => {
            systemctl(&["disable", UNIT])?;
            println!("The Web Manager no longer starts with the computer. It keeps running until: vpn4hound-server stop");
        }
        "start" => {
            ensure_unit()?;
            if let Some(pid) = foreground_panel() {
                return Err(format!("A panel already runs outside systemd (process {pid}). Stop it with Ctrl+C first."));
            }
            systemctl(&["start", UNIT])?;
            let started = Instant::now();
            let main = || systemctl(&["show", "--property=MainPID", "--value", UNIT]).unwrap_or_default().trim().to_string();
            let listening = || codes::running().filter(|panel| int(panel, "pid", 0).to_string() == main());
            while listening().is_none() && started.elapsed() < Duration::from_secs(10) {
                std::thread::sleep(Duration::from_millis(200));
            }
            match listening() {
                Some(_) => {
                    println!("The Web Manager runs.");
                    crate::web::print_code(codes::DEFAULT_MINUTES)?;
                }
                None => return Err(format!("It did not start listening. See: journalctl -u {UNIT} -n 30")),
            }
        }
        "stop" => {
            systemctl(&["stop", UNIT])?;
            println!("The Web Manager stopped, and with it the services that it had started.");
        }
        _ => return Err("Use enable, disable, start or stop.".into()),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_unit_runs_this_program_as_a_service() {
        let unit = text(Path::new("/opt/x/vpn4hound-server"));
        assert!(unit.contains("ExecStart=/opt/x/vpn4hound-server web --service\n") && unit.contains("WantedBy=multi-user.target"));
        let shipped = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../packaging/server/vpn4hound-web.service")).unwrap();
        assert_eq!(shipped, text(Path::new("/usr/bin/vpn4hound-server")), "the .deb ships the same unit");
    }
}

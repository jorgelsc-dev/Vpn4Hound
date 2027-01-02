//! Requests from the panel and the command line to the running VPN server: one private file each in
//! `/run/vpn4hound/commands`, taken by the server at its next round (every 3 s). A request that waited longer than
//! a minute, because no server was running, is thrown away rather than applied by surprise later.

use std::fs;
use std::path::PathBuf;

use wsbuilder::{obj, Json};

use crate::files::{create_private_dir, num, read_json, run_dir, text, token, unix_now, write_json};
use crate::Res;

const MAX_PENDING: usize = 64;
const MAX_AGE: f64 = 60.0;
pub const ACTIONS: [&str; 10] = ["release", "quarantine", "throttle", "unban", "flush_dns", "forget_dns", "show_dns_cache", "show_blocked", "rule_matches", "reload_blocklists"];

fn dir() -> PathBuf {
    run_dir().join("commands")
}

/// Queues a request; the server says what it did in its log and status.
pub fn send(action: &str, fields: Json) -> Res<()> {
    if !ACTIONS.contains(&action) {
        return Err(format!("Unknown request {action:?}."));
    }
    create_private_dir(&dir()).map_err(|e| format!("Cannot create {}: {e}", dir().display()))?;
    if fs::read_dir(dir()).map(|entries| entries.count()).unwrap_or(0) >= MAX_PENDING {
        return Err("Too many requests are waiting for the server. Is it running?".into());
    }
    let mut command = obj! { "action" => action, "time" => unix_now() };
    if let Json::Object(fields) = fields {
        for (name, value) in fields {
            command.set(&name, value);
        }
    }
    write_json(&dir().join(format!("{:020}-{}.json", (unix_now() * 1e6) as u64, token(4))), &command)
}

/// The waiting requests, oldest first; each is removed as it is read.
pub fn take() -> Vec<Json> {
    let Ok(entries) = fs::read_dir(dir()) else { return Vec::new() };
    let mut paths: Vec<PathBuf> = entries.filter_map(|entry| entry.ok().map(|entry| entry.path())).filter(|path| path.extension().is_some_and(|e| e == "json")).collect();
    paths.sort();
    let now = unix_now();
    let mut found = Vec::new();
    for path in paths.into_iter().take(MAX_PENDING) {
        let command = read_json(&path);
        let _ = fs::remove_file(&path);
        let Ok(command) = command else { continue };
        if now - num(&command, "time") <= MAX_AGE && ACTIONS.contains(&text(&command, "action")) {
            found.push(command);
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::Sandbox;

    #[test]
    fn requests_are_taken_once_in_order_and_stale_ones_are_dropped() {
        let _sandbox = Sandbox::new();
        send("release", obj! { "peer" => "phone" }).unwrap();
        send("flush_dns", Json::object()).unwrap();
        assert!(send("format_disk", Json::object()).is_err());
        write_json(&dir().join("00000000000000000001-old.json"), &obj! { "action" => "release", "time" => 1.0 }).unwrap();
        let taken = take();
        assert_eq!(taken.iter().map(|command| text(command, "action")).collect::<Vec<_>>(), ["release", "flush_dns"]);
        assert_eq!(text(&taken[0], "peer"), "phone");
        assert!(take().is_empty());
    }
}

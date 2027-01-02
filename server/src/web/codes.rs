//! One-time sign-in codes: `vpn4hound-server code` makes one, the panel that runs as a service accepts it once.
//!
//! Each code is a file in a directory only root can read, named by the SHA-256 of the code, with the time it
//! expires. Taking a code deletes its file first, so two browsers can never both use it. The panel also writes
//! where it listens, so that the command can print the links.

use std::io::ErrorKind;
use std::path::PathBuf;

use wsbuilder::crypto::{hex, sha256};
use wsbuilder::{obj, Json};

use crate::files::{create_private_dir, int, read_object, remove_if_exists, run_dir, token, unix_now, write_private};
use crate::Res;

pub const DEFAULT_MINUTES: u64 = 10;
pub const MAX_MINUTES: u64 = 24 * 60;
/// More waiting codes than this are refused: each one is a way in.
const MAX_WAITING: usize = 20;

fn dir() -> PathBuf {
    run_dir().join("panel-codes")
}

fn file(code: &str) -> PathBuf {
    dir().join(hex(&sha256(code.as_bytes())))
}

/// Deletes the codes that expired, and says how many still wait.
fn prune() -> usize {
    let now = unix_now();
    let Ok(entries) = std::fs::read_dir(dir()) else { return 0 };
    let mut waiting = 0;
    for entry in entries.flatten() {
        let expires = std::fs::read_to_string(entry.path()).ok().and_then(|text| text.trim().parse::<f64>().ok()).unwrap_or(0.0);
        if expires > now {
            waiting += 1;
        } else {
            let _ = std::fs::remove_file(entry.path());
        }
    }
    waiting
}

/// A new code that is valid for `minutes`.
pub fn create(minutes: u64) -> Res<String> {
    if !(1..=MAX_MINUTES).contains(&minutes) {
        return Err(format!("--minutes must be between 1 and {MAX_MINUTES}."));
    }
    if prune() >= MAX_WAITING {
        return Err(format!("{MAX_WAITING} codes are waiting already. Use one, or wait until they expire."));
    }
    create_private_dir(&dir()).map_err(|e| format!("Cannot create {}: {e}", dir().display()))?;
    let code = token(20);
    let expires = unix_now() + minutes as f64 * 60.0;
    write_private(&file(&code), format!("{expires}").as_bytes()).map_err(|e| format!("Cannot save the code: {e}"))?;
    Ok(code)
}

/// True once for a code that exists and has not expired; the code is gone afterwards either way.
pub fn take(code: &str) -> bool {
    if !(16..=128).contains(&code.len()) || !code.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return false;
    }
    let path = file(code);
    let expires = std::fs::read_to_string(&path).ok().and_then(|text| text.trim().parse::<f64>().ok());
    // Only the request that removes the file may use it.
    let removed = std::fs::remove_file(&path).is_ok();
    removed && expires.is_some_and(|expires| expires > unix_now())
}

// ------------------------------------------------------- Where the panel is

fn panel_file() -> PathBuf {
    run_dir().join("panel.json")
}

/// Written by the panel when it starts listening.
pub fn announce(host: &str, port: u16) {
    let state = obj! { "pid" => i64::from(std::process::id()), "host" => host, "port" => i64::from(port), "started" => unix_now() };
    if let Err(error) = write_private(&panel_file(), state.dump().as_bytes()) {
        eprintln!("Cannot write {}: {error}. vpn4hound-server code will not find this panel.", panel_file().display());
    }
}

/// Removed when it stops, unless another panel took its place.
pub fn withdraw() {
    if int(&read_object(&panel_file()), "pid", 0) == i64::from(std::process::id()) {
        let _ = remove_if_exists(&panel_file());
    }
}

/// The panel that runs now, if any: its process, address and port.
pub fn running() -> Option<Json> {
    let state = read_object(&panel_file());
    let pid = int(&state, "pid", 0);
    let is_alive = pid > 0 && match std::fs::metadata(format!("/proc/{pid}")) {
        Ok(_) => true,
        Err(error) => error.kind() != ErrorKind::NotFound,
    };
    is_alive.then_some(state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::{mode, Sandbox};

    #[test]
    fn codes_work_once_and_expire() {
        let _sandbox = Sandbox::new();
        let code = create(DEFAULT_MINUTES).unwrap();
        assert_eq!(code.len(), 40);
        assert_eq!(mode(&dir()), 0o700);
        assert_eq!(mode(&file(&code)), 0o600);
        assert!(!take(&code.to_uppercase()) && !take("zz") && !take(""));
        assert!(take(&code), "the first use works");
        assert!(!take(&code), "the second does not");

        let late = create(1).unwrap();
        write_private(&file(&late), b"1").unwrap();
        assert!(!take(&late) && !file(&late).exists());
        assert!(create(0).is_err() && create(MAX_MINUTES + 1).is_err());
        let old = create(1).unwrap();
        write_private(&file(&old), b"1").unwrap();
        assert_eq!(prune(), 0);
        assert!(!file(&old).exists(), "expired codes are deleted");
        for _ in 0..MAX_WAITING {
            create(1).unwrap();
        }
        assert!(create(1).is_err());
    }

    #[test]
    fn the_panel_says_where_it_listens() {
        let _sandbox = Sandbox::new();
        assert!(running().is_none());
        announce("0.0.0.0", 8765);
        assert_eq!(int(&running().unwrap(), "port", 0), 8765);
        write_private(&panel_file(), br#"{"pid": 999999999, "port": 1}"#).unwrap();
        assert!(running().is_none(), "a panel that died is not running");
        withdraw();
        assert!(panel_file().exists(), "only the panel that wrote it removes it");
        announce("0.0.0.0", 8765);
        withdraw();
        assert!(!panel_file().exists());
    }
}

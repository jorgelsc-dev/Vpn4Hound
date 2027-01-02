//! `vpn4hound-cli --trust-panel PEER`: trusts the private authority of the panel, so `https://panel.vpn4hound.internal` opens
//! without a warning while the VPN is on.
//!
//! The system store (`/usr/local/share/ca-certificates`, read by curl and most programs) needs root; browsers on Linux
//! read their own NSS databases instead (Chrome and Chromium in `~/.pki/nssdb`, each Firefox profile), which belong to
//! the user and are changed with `certutil` (libnss3-tools), without a shell. Only this authority is touched, always
//! under the same nickname, so `--untrust-panel` takes exactly it away.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Name of the authority in every database, and how it is found again.
pub const NICKNAME: &str = "Vpn4Hound Panel CA";
/// File of the authority in the system store.
pub const SYSTEM_FILE: &str = "/usr/local/share/ca-certificates/vpn4hound-panel.crt";

/// Firefox profile roots: the deb build (new installations use `~/.config`), the snap and the flatpak.
const FIREFOX_ROOTS: &[&str] = &[".mozilla/firefox", ".config/mozilla/firefox", "snap/firefox/common/.mozilla/firefox", ".var/app/org.mozilla.firefox/.mozilla/firefox"];

/// Chromium-family NSS databases besides the shared `~/.pki/nssdb`.
const CHROMIUM_DBS: &[&str] = &["snap/chromium/current/.pki/nssdb", ".var/app/org.chromium.Chromium/.pki/nssdb", ".var/app/com.google.Chrome/.pki/nssdb"];

/// The shared NSS database of Chrome and Chromium on Linux.
pub fn shared_db(home: &Path) -> PathBuf {
    home.join(".pki/nssdb")
}

fn has_db(dir: &Path) -> bool {
    dir.join("cert9.db").is_file()
}

/// Every NSS database under `home` other than the shared one.
pub fn existing_databases(home: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for root in FIREFOX_ROOTS {
        let Ok(entries) = std::fs::read_dir(home.join(root)) else { continue };
        let mut profiles: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).filter(|path| has_db(path)).collect();
        profiles.sort();
        found.extend(profiles);
    }
    found.extend(CHROMIUM_DBS.iter().map(|relative| home.join(relative)).filter(|path| has_db(path)));
    found
}

/// `certutil` on the PATH, if installed.
pub fn find_certutil() -> Option<PathBuf> {
    std::env::split_paths(&std::env::var_os("PATH")?).map(|dir| dir.join("certutil")).find(|candidate| candidate.is_file())
}

fn certutil(tool: &Path, args: &[&OsStr]) -> bool {
    Command::new(tool).args(args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|status| status.success())
}

fn db_arg(dir: &Path) -> OsString {
    let mut arg = OsString::from("sql:");
    arg.push(dir.as_os_str());
    arg
}

/// Deletes every certificate stored as [`NICKNAME`], an older authority included.
fn remove_from(tool: &Path, dir: &Path) {
    let db = db_arg(dir);
    for _ in 0..8 {
        if !certutil(tool, &["-D".as_ref(), "-n".as_ref(), NICKNAME.as_ref(), "-d".as_ref(), &db]) {
            break;
        }
    }
}

fn add_to(tool: &Path, dir: &Path, ca: &Path) -> bool {
    remove_from(tool, dir);
    let db = db_arg(dir);
    certutil(tool, &["-A".as_ref(), "-n".as_ref(), NICKNAME.as_ref(), "-t".as_ref(), "C,,".as_ref(), "-i".as_ref(), ca.as_os_str(), "-d".as_ref(), &db])
}

/// Creates the shared database that Chrome would create when it first runs.
fn create_shared_db(tool: &Path, dir: &Path) -> bool {
    use std::os::unix::fs::DirBuilderExt;
    if std::fs::DirBuilder::new().recursive(true).mode(0o700).create(dir).is_err() {
        return false;
    }
    certutil(tool, &["-N".as_ref(), "--empty-password".as_ref(), "-d".as_ref(), &db_arg(dir)])
}

/// Adds (or with `remove`, takes away) the authority at `ca` in every browser database of `home`. One line per
/// database for the user.
pub fn browsers(tool: &Path, home: &Path, ca: &Path, remove: bool) -> Vec<String> {
    let mut report = Vec::new();
    let shared = shared_db(home);
    let mut targets = Vec::new();
    if has_db(&shared) || (!remove && create_shared_db(tool, &shared)) {
        targets.push(shared);
    }
    targets.extend(existing_databases(home));
    for dir in targets {
        let shown = dir.strip_prefix(home).map_or(dir.clone(), |relative| Path::new("~").join(relative));
        if remove {
            remove_from(tool, &dir);
            report.push(format!("  removed from {}", shown.display()));
        } else if add_to(tool, &dir, ca) {
            report.push(format!("  added to {}", shown.display()));
        } else {
            report.push(format!("  could not be added to {}", shown.display()));
        }
    }
    report
}

/// Puts the authority in the system store (or takes it away) and refreshes it. Needs root.
pub fn system(pem: &str, remove: bool) -> Result<String, String> {
    let path = Path::new(SYSTEM_FILE);
    if remove {
        match std::fs::remove_file(path) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok("The system did not trust the panel CA.".into()),
            Err(error) => return Err(format!("Cannot remove {SYSTEM_FILE}: {error}")),
        }
    } else {
        use std::os::unix::fs::PermissionsExt;
        let parent = path.parent().expect("a directory");
        std::fs::create_dir_all(parent).map_err(|e| format!("Cannot create {}: {e}", parent.display()))?;
        std::fs::write(path, pem).map_err(|e| format!("Cannot write {SYSTEM_FILE}: {e}"))?;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o644)).map_err(|e| format!("Cannot share {SYSTEM_FILE}: {e}"))?;
    }
    let refreshed = Command::new("update-ca-certificates").stdin(Stdio::null()).stdout(Stdio::null()).status().is_ok_and(|status| status.success());
    let action = if remove { "no longer trusts" } else { "trusts" };
    Ok(if refreshed {
        format!("The system {action} the panel CA ({SYSTEM_FILE}).")
    } else {
        format!("{SYSTEM_FILE} written, but update-ca-certificates failed: run it by hand.")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("v4h-trust-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn db(path: &Path) {
        std::fs::create_dir_all(path).unwrap();
        std::fs::write(path.join("cert9.db"), b"").unwrap();
    }

    #[test]
    fn finds_firefox_profiles_and_sandboxed_browsers() {
        let home = scratch("find");
        db(&home.join(".mozilla/firefox/b.default-release"));
        db(&home.join(".mozilla/firefox/a.second"));
        std::fs::create_dir_all(home.join(".mozilla/firefox/no-db")).unwrap();
        db(&home.join(".config/mozilla/firefox/c.default-esr"));
        db(&home.join("snap/firefox/common/.mozilla/firefox/x.default"));
        db(&home.join("snap/chromium/current/.pki/nssdb"));
        db(&shared_db(&home));
        let found: Vec<String> = existing_databases(&home).iter().map(|path| path.strip_prefix(&home).unwrap().display().to_string()).collect();
        assert_eq!(
            found,
            [".mozilla/firefox/a.second", ".mozilla/firefox/b.default-release", ".config/mozilla/firefox/c.default-esr", "snap/firefox/common/.mozilla/firefox/x.default", "snap/chromium/current/.pki/nssdb"]
        );
        assert!(existing_databases(&scratch("empty")).is_empty());
        let _ = std::fs::remove_dir_all(&home);
    }
}

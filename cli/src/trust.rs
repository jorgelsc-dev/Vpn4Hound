//! `vpn4hound-cli ca`: makes this computer trust a CA of the server, so `https://vpn.internal` (or what the server
//! inspects) opens without a warning.
//!
//! No single place covers every program. The system store (`/usr/local/share/ca-certificates`) serves curl, git, apt,
//! Go, and Java through the hook of its Debian package; it needs root. Browsers on Linux read their own NSS databases
//! (Chrome and Chromium in `~/.pki/nssdb`, each Firefox or Thunderbird profile), which belong to the user and are
//! changed with `certutil` (libnss3-tools), without a shell. Node.js and some Python and Ruby programs carry their own
//! list and are pointed to the one of the system by variables of `/etc/environment`. Each CA always has the same
//! nickname, so removing takes exactly it away.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

use wsbuilder::crypto::{base64_decode, sha256};
use wsbuilder::x509::Certificate;

const SYSTEM_FOLDER: &str = "/usr/local/share/ca-certificates";
/// File of the CA of the panel in the system store.
pub const SYSTEM_FILE: &str = "/usr/local/share/ca-certificates/vpn4hound-panel.crt";
/// Every CA that the system trusts.
const BUNDLE: &str = "/etc/ssl/certs/ca-certificates.crt";
/// Who reads each: Node.js, `requests` and pip in Python, and OpenSSL without the paths of Debian (Conda, some Ruby).
const VARIABLES: [&str; 3] = ["NODE_EXTRA_CA_CERTS", "REQUESTS_CA_BUNDLE", "SSL_CERT_FILE"];
const ENVIRONMENT: &str = "/etc/environment";

/// A certificate that may be trusted.
pub struct Authority {
    pub pem: String,
    /// Its name in every NSS database, and how it is found again.
    pub nickname: String,
    /// Its file in the system store.
    pub file: PathBuf,
    pub fingerprint: String,
}

impl Authority {
    /// Reads what somebody copied: PEM, or only its base64, also in one line.
    pub fn read(text: &str) -> Result<Authority, String> {
        if text.contains("PRIVATE KEY") {
            return Err("This has a private key. Copy only the certificate; the key never leaves the server.".into());
        }
        let found = if text.contains("-----BEGIN") {
            Certificate::all_from_pem(text)
        } else {
            let joined: String = text.split_whitespace().collect();
            Ok(base64_decode(&joined).and_then(|der| Certificate::from_der(&der).ok()).into_iter().collect())
        };
        let found = found.map_err(|error| format!("This is not a complete certificate: {error}"))?;
        let [certificate] = &found[..] else { return Err("Give one certificate, as vpn4hound-server ca shows it.".into()) };
        if certificate.is_ca != Some(true) {
            return Err("This certificate is not a CA.".into());
        }
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() as i64;
        if certificate.not_after <= now {
            return Err("This CA has expired: ask the server for the current one.".into());
        }
        let is_plain = |c: &char| c.is_ascii_alphanumeric() || " ._-".contains(*c);
        let name: String = certificate.subject.common_name().unwrap_or("").chars().filter(is_plain).take(60).collect();
        let nickname = if name.starts_with("Vpn4Hound") { name } else { format!("Vpn4Hound: {}", if name.is_empty() { "CA" } else { &name }) };
        let words: Vec<String> = nickname.split(|c: char| !c.is_ascii_alphanumeric()).filter(|word| !word.is_empty() && *word != "CA").map(str::to_lowercase).collect();
        Ok(Authority {
            pem: certificate.to_pem(),
            file: Path::new(SYSTEM_FOLDER).join(format!("{}.crt", words.join("-"))),
            nickname,
            fingerprint: sha256(&certificate.der).iter().map(|byte| format!("{byte:02X}")).collect::<Vec<_>>().join(":"),
        })
    }
}

/// Firefox profile roots: the deb build (new installations use `~/.config`), the snap and the flatpak.
const FIREFOX_ROOTS: &[&str] = &[".mozilla/firefox", ".config/mozilla/firefox", "snap/firefox/common/.mozilla/firefox", ".var/app/org.mozilla.firefox/.mozilla/firefox", ".librewolf"];
const THUNDERBIRD_ROOTS: &[&str] = &[".thunderbird", "snap/thunderbird/common/.thunderbird"];

/// Chromium-family NSS databases besides the shared `~/.pki/nssdb`.
/// Where Chromium keeps it in new installations, if `~/.pki` does not exist.
const NEW_SHARED_DB: &str = ".local/share/pki/nssdb";

const CHROMIUM_DBS: &[&str] = &[NEW_SHARED_DB, "snap/chromium/current/.pki/nssdb", ".var/app/org.chromium.Chromium/.pki/nssdb", ".var/app/com.google.Chrome/.pki/nssdb"];

/// The shared NSS database of Chrome and Chromium on Linux.
pub fn shared_db(home: &Path) -> PathBuf {
    home.join(".pki/nssdb")
}

fn has_db(dir: &Path) -> bool {
    dir.join("cert9.db").is_file()
}

/// Firefox refuses HTTP/3 with an authority that it did not ship, such as this one, unless this preference says otherwise.
const HTTP3_PREF: &str = "network.http.http3.disable_when_third_party_roots_found";
/// Ends our line in `user.js`, which Firefox reads when it starts.
const HTTP3_MARK: &str = "// vpn4hound-cli";

/// Lets this Firefox profile use HTTP/3 with the panel, or (`remove`) gives the preference its default again. A line
/// of the user about it stays. Whether the file says what was asked.
fn allow_http3(profile: &Path, remove: bool) -> bool {
    let file = profile.join("user.js");
    let old = match std::fs::read_to_string(&file) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(_) => return false,
    };
    let is_ours = |line: &str| line.contains(HTTP3_PREF) && line.ends_with(HTTP3_MARK);
    let has_ours = old.lines().any(is_ours);
    if old.lines().any(|line| line.contains(HTTP3_PREF) && !is_ours(line)) || remove && !has_ours {
        return true;
    }
    let mut text: String = old.lines().filter(|line| !is_ours(line)).map(|line| format!("{line}\n")).collect();
    // Firefox copies it to its own file, so taking the line away would not undo it.
    text += &format!("user_pref(\"{HTTP3_PREF}\", {remove}); {HTTP3_MARK}\n");
    std::fs::write(&file, text).is_ok()
}

fn profiles(home: &Path, roots: &[&str]) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for root in roots {
        let Ok(entries) = std::fs::read_dir(home.join(root)) else { continue };
        let mut profiles: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).filter(|path| has_db(path)).collect();
        profiles.sort();
        found.extend(profiles);
    }
    found
}

/// Every NSS database under `home` other than the shared one.
pub fn existing_databases(home: &Path) -> Vec<PathBuf> {
    let mut found = profiles(home, FIREFOX_ROOTS);
    found.extend(profiles(home, THUNDERBIRD_ROOTS));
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

/// Deletes every certificate stored with that nickname, an older authority included.
fn remove_from(tool: &Path, dir: &Path, nickname: &str) {
    let db = db_arg(dir);
    for _ in 0..8 {
        if !certutil(tool, &["-D".as_ref(), "-n".as_ref(), nickname.as_ref(), "-d".as_ref(), &db]) {
            break;
        }
    }
}

fn add_to(tool: &Path, dir: &Path, nickname: &str, ca: &Path) -> bool {
    remove_from(tool, dir, nickname);
    let db = db_arg(dir);
    certutil(tool, &["-A".as_ref(), "-n".as_ref(), nickname.as_ref(), "-t".as_ref(), "C,,".as_ref(), "-i".as_ref(), ca.as_os_str(), "-d".as_ref(), &db])
}

/// Creates the shared database that Chrome would create when it first runs.
fn create_shared_db(tool: &Path, dir: &Path) -> bool {
    use std::os::unix::fs::DirBuilderExt;
    if std::fs::DirBuilder::new().recursive(true).mode(0o700).create(dir).is_err() {
        return false;
    }
    certutil(tool, &["-N".as_ref(), "--empty-password".as_ref(), "-d".as_ref(), &db_arg(dir)])
}

/// Adds (or with `remove`, takes away) the authority, whose PEM is also at `ca`, in every browser database of `home`.
/// One line per database for the user.
pub fn browsers(tool: &Path, home: &Path, authority: &Authority, ca: &Path, remove: bool) -> Vec<String> {
    let mut report = Vec::new();
    let shared = shared_db(home);
    let mut targets = Vec::new();
    if has_db(&shared) || !remove && !has_db(&home.join(NEW_SHARED_DB)) && create_shared_db(tool, &shared) {
        targets.push(shared);
    }
    targets.extend(existing_databases(home));
    for dir in targets {
        let shown = dir.strip_prefix(home).map_or(dir.clone(), |relative| Path::new("~").join(relative));
        if remove {
            remove_from(tool, &dir, &authority.nickname);
            report.push(format!("  removed from {}", shown.display()));
        } else if add_to(tool, &dir, &authority.nickname, ca) {
            report.push(format!("  added to {}", shown.display()));
        } else {
            report.push(format!("  could not be added to {}", shown.display()));
        }
    }
    let profiles = profiles(home, FIREFOX_ROOTS);
    let failed = profiles.iter().filter(|profile| !allow_http3(profile, remove)).count();
    if failed > 0 {
        report.push(format!("  {failed} Firefox profiles could not be told to use HTTP/3 with the panel (user.js): they will use HTTP/2"));
    } else if !profiles.is_empty() && !remove {
        report.push("  Quit Firefox and open it again to use it".into());
    }
    report
}

/// The text of `/etc/environment` with [`VARIABLES`] pointing to [`BUNDLE`], or without them. What somebody else set stays.
fn environment(old: &str, remove: bool) -> String {
    let ours: Vec<String> = VARIABLES.iter().map(|name| format!("{name}={BUNDLE}")).collect();
    let mut text: String = old.lines().filter(|line| !ours.iter().any(|ours| ours == line)).map(|line| format!("{line}\n")).collect();
    for (name, line) in VARIABLES.iter().zip(&ours).filter(|_| !remove) {
        let is_set = |line: &str| line.trim_start().trim_start_matches("export ").trim_start().strip_prefix(name).is_some_and(|rest| rest.trim_start().starts_with('='));
        if !text.lines().any(is_set) {
            text += &format!("{line}\n");
        }
    }
    text
}

fn change_environment(remove: bool) -> Result<(), String> {
    let explain = |error: std::io::Error| format!("Cannot change {ENVIRONMENT}: {error}");
    let old = match std::fs::read_to_string(ENVIRONMENT) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        other => other.map_err(explain)?,
    };
    let new = environment(&old, remove);
    if new == old {
        return Ok(());
    }
    // Written whole before it takes the name: every session reads it.
    let next = format!("{ENVIRONMENT}.vpn4hound");
    let permissions = std::fs::metadata(ENVIRONMENT).map_or_else(|_| std::os::unix::fs::PermissionsExt::from_mode(0o644), |info| info.permissions());
    std::fs::write(&next, new).and_then(|()| std::fs::set_permissions(&next, permissions)).and_then(|()| std::fs::rename(&next, ENVIRONMENT)).map_err(explain)
}

/// Puts the authority in the system store (or takes it away) and refreshes it. Needs root. One line per change.
pub fn system(authority: &Authority, remove: bool) -> Result<Vec<String>, String> {
    use std::os::unix::fs::PermissionsExt;
    let (path, shown) = (&authority.file, authority.file.display());
    if remove {
        match std::fs::remove_file(path) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => return Err(format!("Cannot remove {shown}: {error}")),
            _ => {}
        }
    } else {
        std::fs::create_dir_all(SYSTEM_FOLDER).map_err(|e| format!("Cannot create {SYSTEM_FOLDER}: {e}"))?;
        std::fs::write(path, &authority.pem).map_err(|e| format!("Cannot write {shown}: {e}"))?;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o644)).map_err(|e| format!("Cannot share {shown}: {e}"))?;
    }
    let refreshed = Command::new("update-ca-certificates").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
    if !refreshed.is_ok_and(|status| status.success()) {
        return Err(format!("{shown} changed, but update-ca-certificates failed: run it by hand to see why."));
    }
    // The bundle is still worth it for another CA of ours.
    let has_more = || std::fs::read_dir(SYSTEM_FOLDER).is_ok_and(|files| files.flatten().any(|file| file.file_name().to_string_lossy().starts_with("vpn4hound")));
    if remove && has_more() {
        return Ok(vec![format!("  removed from the system ({shown})")]);
    }
    change_environment(remove)?;
    let places = [format!("the system ({shown})"), format!("Node.js, Python and others that carry their own list ({ENVIRONMENT}), from the next time you sign in")];
    Ok(places.iter().map(|place| if remove { format!("  removed from {place}") } else { format!("  added to {place}") }).collect())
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

    #[test]
    fn only_one_valid_authority_is_read() {
        use wsbuilder::pki::{CaOptions, CertificateAuthority};
        let create = |name: &str| CertificateAuthority::create_with(name, &CaOptions { valid_days: 30.0, ..CaOptions::default() }).unwrap();
        let panel = create("Vpn4Hound Panel CA");
        let pem = panel.certificate_pem();
        let one_line: String = pem.lines().filter(|line| !line.starts_with('-')).collect();
        for text in [pem.to_string(), one_line.clone(), format!("some text\n{pem}\nmore"), pem.replace('\n', "\r\n"), format!("  {one_line}\n")] {
            let read = Authority::read(&text).unwrap();
            assert_eq!((read.nickname.as_str(), read.file.to_str(), read.pem.as_str()), ("Vpn4Hound Panel CA", Some(SYSTEM_FILE), pem));
        }
        let other = Authority::read(create("../x; Ñ").certificate_pem()).unwrap();
        assert_eq!((other.nickname.as_str(), other.file.to_str()), ("Vpn4Hound: ..x ", Some("/usr/local/share/ca-certificates/vpn4hound-x.crt")));
        let issued = panel.issue("vpn.internal").unwrap().certificate_pem;
        for bad in ["", "hello", "peer.json", &pem[..200], &format!("{pem}{pem}"), &format!("{pem}{}", panel.private_key_pem()), &issued] {
            assert!(Authority::read(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn the_environment_keeps_what_others_set() {
        let old = "PATH=\"/usr/bin\"\nSSL_CERT_FILE=/mine";
        let new = environment(old, false);
        assert_eq!(new, format!("{old}\nNODE_EXTRA_CA_CERTS={BUNDLE}\nREQUESTS_CA_BUNDLE={BUNDLE}\n"));
        assert_eq!((environment(&new, false), environment(&new, true)), (new.clone(), format!("{old}\n")));
    }

    #[test]
    fn firefox_is_told_to_use_http3_once() {
        let profile = scratch("http3");
        let read = || std::fs::read_to_string(profile.join("user.js")).unwrap_or_default();
        assert!(allow_http3(&profile, true) && read().is_empty(), "nothing to undo");
        std::fs::write(profile.join("user.js"), "user_pref(\"a.b\", 1);").unwrap();
        assert!(allow_http3(&profile, false) && allow_http3(&profile, false));
        assert_eq!(read(), format!("user_pref(\"a.b\", 1);\nuser_pref(\"{HTTP3_PREF}\", false); {HTTP3_MARK}\n"));
        assert!(allow_http3(&profile, true));
        assert_eq!(read(), format!("user_pref(\"a.b\", 1);\nuser_pref(\"{HTTP3_PREF}\", true); {HTTP3_MARK}\n"));
        let own = format!("user_pref(\"{HTTP3_PREF}\", true);\n");
        std::fs::write(profile.join("user.js"), &own).unwrap();
        assert!(allow_http3(&profile, false) && read() == own, "the choice of the user stays");
        let _ = std::fs::remove_dir_all(&profile);
    }
}

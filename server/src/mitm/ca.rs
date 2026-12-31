//! The local authority that signs the certificates of inspected sites. Its private key never leaves its private
//! directory; a planned rotation keeps the next and previous authorities beside it.

use std::fs::File;
use std::net::IpAddr;
use std::os::fd::AsRawFd;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use wsbuilder::crypto::{hex, sha256};
use wsbuilder::pki::{CaOptions, CertificateAuthority, IssueOptions};
use wsbuilder::timeutil::iso_utc;
use wsbuilder::tls::TlsServerConfig;
use wsbuilder::x509::Certificate;
use wsbuilder::{obj, Json};

use crate::bounded::Bounded;
use crate::files::{create_private_dir, home, read_limited, remove_if_exists, unix_now, write_private};
use crate::Res;

const MAX_HOSTS: usize = 512;
/// Certificates are signed again daily, so a long-running proxy never serves an expired one.
const RENEWAL: Duration = Duration::from_secs(24 * 3600);

pub fn dir() -> PathBuf {
    home().join("mitm")
}

fn read(path: &Path) -> Res<String> {
    let raw = read_limited(path, 64 * 1024).map_err(|e| format!("Cannot read {}: {e}", path.display()))?;
    String::from_utf8(raw).map_err(|_| format!("{} is not a PEM file.", path.display()))
}

fn save(path: &Path, content: &str) -> Res<()> {
    write_private(path, content.as_bytes()).map_err(|e| format!("Cannot write {}: {e}", path.display()))
}

/// Keeps other processes from creating or rotating the authority at the same time.
fn lock(directory: &Path) -> Res<File> {
    let explain = |e: std::io::Error| format!("Cannot use {}: {e}", directory.display());
    create_private_dir(directory).map_err(explain)?;
    let file = File::open(directory).map_err(explain)?;
    // SAFETY: `file` is an open descriptor; closing it releases the lock.
    if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX) } != 0 {
        return Err(explain(std::io::Error::last_os_error()));
    }
    Ok(file)
}

fn create(directory: &Path, name: &str) -> Res<()> {
    // The library falls back to weak randomness without this device; a signing key must not.
    File::open("/dev/urandom").map_err(|e| format!("Cannot create keys without /dev/urandom: {e}"))?;
    let options = CaOptions { valid_days: 825.0, ..CaOptions::default() };
    let authority = CertificateAuthority::create_with(name, &options).map_err(|e| format!("Cannot create the CA: {e}"))?;
    save(&directory.join("ca.key"), authority.private_key_pem())?;
    save(&directory.join("ca.pem"), authority.certificate_pem())
}

/// Moves the prepared authority into place, key first. `Ca::open` completes it after a crash in between.
fn activate_next(directory: &Path) -> Res<()> {
    let next = directory.join("next");
    let explain = |e: std::io::Error| format!("Cannot activate the prepared CA: {e}");
    if next.join("ca.key").exists() {
        std::fs::rename(next.join("ca.key"), directory.join("ca.key")).map_err(explain)?;
    }
    std::fs::rename(next.join("ca.pem"), directory.join("ca.pem")).map_err(explain)?;
    std::fs::remove_dir(next).map_err(explain)
}

/// The certificate in `directory`, and nothing else that may be in the file.
pub fn public_pem(directory: &Path) -> Res<String> {
    let certificate = Certificate::from_pem(&read(&directory.join("ca.pem"))?).map_err(|e| format!("Invalid CA certificate: {e}"))?;
    if certificate.is_ca != Some(true) {
        return Err("The certificate is not from a CA.".into());
    }
    Ok(certificate.to_pem())
}

/// Public facts of the active, next and previous authorities.
pub fn info(directory: &Path) -> Json {
    let mut info = Json::object();
    for (label, folder) in [("active", directory.to_path_buf()), ("next", directory.join("next")), ("previous", directory.join("previous"))] {
        let Some(certificate) = read(&folder.join("ca.pem")).ok().and_then(|pem| Certificate::from_pem(&pem).ok()) else { continue };
        let fingerprint: Vec<String> = sha256(&certificate.der).iter().map(|byte| format!("{byte:02X}")).collect();
        let facts = obj! {
            "fingerprintSha256" => fingerprint.join(":"), "serial" => hex(&certificate.serial), "subject" => certificate.subject.rfc4514(),
            "notBefore" => iso_utc(certificate.not_before as f64), "notAfter" => iso_utc(certificate.not_after as f64),
            "expired" => (certificate.not_after as f64) <= unix_now(), "privateKey" => folder.join("ca.key").exists(),
        };
        info.set(label, facts);
    }
    info
}

/// Planned change of authority: `prepare` creates the next one, so clients can trust it first; `activate` puts it to
/// use and keeps the old one aside; `retire` deletes the old private key.
pub fn rotate(directory: &Path, step: &str) -> Res<Json> {
    let _lock = lock(directory)?;
    let (next, previous) = (directory.join("next"), directory.join("previous"));
    match step {
        "prepare" if next.join("ca.pem").exists() => return Err("A prepared CA already exists; activate it first.".into()),
        "prepare" => {
            create_private_dir(&next).map_err(|e| format!("Cannot prepare a CA: {e}"))?;
            create(&next, &format!("Vpn4hound CA {}", &iso_utc(unix_now())[..10]))?;
        }
        "activate" if !next.join("ca.pem").exists() => {
            return Err("No CA is prepared: run prepare and install its public certificate on the clients first.".into())
        }
        "activate" if previous.join("ca.key").exists() => return Err("Retire the previous CA before activating another one.".into()),
        "activate" => {
            for name in ["ca.pem", "ca.key"] {
                save(&previous.join(name), &read(&directory.join(name))?)?;
            }
            activate_next(directory)?;
        }
        "retire" => remove_if_exists(&previous.join("ca.key")).map_err(|e| format!("Cannot delete the previous key: {e}"))?,
        _ => return Err("The rotation step must be prepare, activate or retire.".into()),
    }
    Ok(info(directory))
}

type Hosts = Bounded<(String, Option<String>), (Instant, Arc<TlsServerConfig>)>;

pub struct Ca {
    pub authority: CertificateAuthority,
    hosts: Mutex<Hosts>,
}

impl Ca {
    /// Loads the authority, creating it the first time.
    pub fn open(directory: &Path) -> Res<Ca> {
        let _lock = lock(directory)?;
        if !directory.join("ca.pem").exists() {
            create(directory, "Vpn4hound CA")?;
        }
        let key = directory.join("ca.key");
        let mode = std::fs::metadata(&key).map_err(|e| format!("Cannot read {}: {e}", key.display()))?.permissions().mode();
        if mode & 0o077 != 0 {
            let path = key.display();
            return Err(format!("{path} is readable by other users, so the CA may be compromised. Rotate it (mitm ca-rotate) or fix its permissions."));
        }
        let load = || CertificateAuthority::load(&read(&directory.join("ca.pem"))?, &read(&key)?).map_err(|e| format!("The CA cannot be used: {e}"));
        let next = directory.join("next");
        let authority = match load() {
            Err(_) if next.join("ca.pem").exists() && !next.join("ca.key").exists() => {
                activate_next(directory)?; // a crash left the new key with the old certificate
                load()?
            }
            result => result?,
        };
        Ok(Ca { authority, hosts: Mutex::new(Bounded::new(MAX_HOSTS)) })
    }

    /// Server side of an inspected connection to `host`.
    pub fn server_config(&self, host: &str, alpn: Option<&str>) -> Res<Arc<TlsServerConfig>> {
        let key = (host.to_string(), alpn.map(String::from));
        let find = |hosts: &Hosts| hosts.get(&key).filter(|(made, _)| made.elapsed() < RENEWAL).map(|(_, config)| config.clone());
        if let Some(config) = find(&self.hosts.lock().unwrap_or_else(|poisoned| poisoned.into_inner())) {
            return Ok(config);
        }
        let mut options = IssueOptions { valid_days: 90.0, ..IssueOptions::default() };
        match host.parse::<IpAddr>() {
            Ok(ip) => options.ip_addresses.push(ip),
            Err(_) => options.dns_names.push(host.into()),
        }
        let name: String = host.chars().take(64).collect(); // longest common name allowed
        let material = self.authority.issue_with(&name, &options).map_err(|e| format!("Cannot sign a certificate: {e}"))?;
        let mut config = material.server_config(&[], None);
        // The default would offer HTTP/2 to the client even when the real server chose no protocol.
        config.alpn = alpn.iter().map(|name| name.as_bytes().to_vec()).collect();
        let config = Arc::new(config);
        self.hosts.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).insert(key, (Instant::now(), config.clone()));
        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_client_gets_only_the_protocol_of_the_real_server() {
        let _sandbox = Sandbox::new();
        let ca = Ca::open(&dir()).unwrap();
        assert!(ca.server_config("a.example", None).unwrap().alpn.is_empty());
        assert_eq!(ca.server_config("a.example", Some("h2")).unwrap().alpn, [b"h2"]);
    }
    use crate::files::text;
    use crate::testkit::{mode, Sandbox};

    fn fingerprint(info: &Json, label: &str) -> String {
        info.get(label).map_or(String::new(), |facts| text(facts, "fingerprintSha256").to_string())
    }

    #[test]
    fn certificates_chain_to_the_authority_and_are_reused() {
        let _sandbox = Sandbox::new();
        let ca = Ca::open(&dir()).unwrap();
        assert_eq!((mode(&dir()), mode(&dir().join("ca.key"))), (0o700, 0o600));
        let now = unix_now() as i64;
        let long = format!("{}.example.com", "a".repeat(63));
        for host in ["shop.example", "192.0.2.7", &long] {
            let config = ca.server_config(host, Some("h2")).unwrap();
            ca.authority.trust().verify_server(&config.chain, host, now).unwrap();
            assert!(Arc::ptr_eq(&config, &ca.server_config(host, Some("h2")).unwrap()));
        }
        assert_eq!(Ca::open(&dir()).unwrap().authority.certificate_pem(), ca.authority.certificate_pem());
        assert!(public_pem(&dir()).unwrap().starts_with("-----BEGIN CERTIFICATE"));
    }

    #[test]
    fn rotation_goes_step_by_step_and_survives_a_crash() {
        let _sandbox = Sandbox::new();
        Ca::open(&dir()).unwrap();
        assert!(rotate(&dir(), "activate").is_err() && rotate(&dir(), "other").is_err());
        let first = fingerprint(&info(&dir()), "active");
        let second = fingerprint(&rotate(&dir(), "prepare").unwrap(), "next");
        assert!(rotate(&dir(), "prepare").is_err() && second != first && !second.is_empty());
        // Crash after the key moved.
        std::fs::rename(dir().join("next/ca.key"), dir().join("ca.key")).unwrap();
        Ca::open(&dir()).unwrap();
        assert_eq!(fingerprint(&info(&dir()), "active"), second);
        rotate(&dir(), "prepare").unwrap();
        let after = rotate(&dir(), "activate").unwrap();
        assert_eq!(fingerprint(&after, "previous"), second);
        rotate(&dir(), "prepare").unwrap();
        assert!(rotate(&dir(), "activate").is_err());
        let retired = rotate(&dir(), "retire").unwrap();
        assert_eq!(retired.get("previous").and_then(|facts| facts.get("privateKey")).and_then(Json::as_bool), Some(false));
        rotate(&dir(), "activate").unwrap();
        Ca::open(&dir()).unwrap();
    }

    #[test]
    fn a_readable_or_foreign_key_is_refused() {
        let _sandbox = Sandbox::new();
        Ca::open(&dir()).unwrap();
        let key = dir().join("ca.key");
        std::fs::set_permissions(&key, std::fs::Permissions::from_mode(0o640)).unwrap();
        assert!(Ca::open(&dir()).err().unwrap().contains("readable"));
        rotate(&dir(), "prepare").unwrap();
        std::fs::copy(dir().join("next/ca.key"), &key).unwrap();
        std::fs::set_permissions(&key, std::fs::Permissions::from_mode(0o600)).unwrap();
        assert!(Ca::open(&dir()).err().unwrap().contains("cannot be used"));
    }

    #[test]
    fn an_rsa_authority_of_an_older_version_still_works() {
        // Created with Python's cryptography, as versions up to 0.4 did.
        let _sandbox = Sandbox::new();
        save(&dir().join("ca.pem"), include_str!("testdata/old-ca.pem")).unwrap();
        save(&dir().join("ca.key"), include_str!("testdata/old-ca.key")).unwrap();
        let ca = Ca::open(&dir()).unwrap();
        let config = ca.server_config("shop.example", None).unwrap();
        ca.authority.trust().verify_server(&config.chain, "shop.example", unix_now() as i64).unwrap();
    }
}

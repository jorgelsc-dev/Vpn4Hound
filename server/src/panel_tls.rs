//! The private authority of the panel and the certificate the panel shows inside the tunnel.
//!
//! The authority only signs the panel: the peers trust it to open `https://panel.vpn4hound.internal`, so it is kept apart from
//! the inspection CA, which signs any site. The leaf certificate lives in memory and is signed again before it expires.

use std::fs::File;
use std::net::IpAddr;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use wsbuilder::crypto::sha256;
use wsbuilder::pki::{CaOptions, CertificateAuthority, IssueOptions};
use wsbuilder::timeutil::iso_utc;
use wsbuilder::tls::{KeyExchange, TlsProvider, TlsServerConfig};
use wsbuilder::x509::Certificate;
use wsbuilder::{obj, Json};

use crate::events::{emit, Level};
use crate::files::{home, lock_dir, read_limited, unix_now, write_private};
use crate::Res;

/// In the suffix of the devices: `.internal` is reserved for private networks.
pub const DEFAULT_NAME: &str = "panel.vpn4hound.internal";
const CA_DAYS: f64 = 3650.0;
const LEAF_DAYS: f64 = 90.0;
/// A leaf with less than this left is signed again.
const RENEW_SECONDS: f64 = 30.0 * 86400.0;

pub fn dir() -> PathBuf {
    home().join("panel-tls")
}

/// What the library says about a certificate and a key that are not a pair.
const OTHER_KEY: &str = "does not match";

fn read(path: &Path) -> Res<String> {
    let raw = read_limited(path, 64 * 1024).map_err(|e| format!("Cannot read {}: {e}", path.display()))?;
    String::from_utf8(raw).map_err(|_| format!("{} is not a PEM file.", path.display()))
}

/// The authority, created the first time. Its key stays in a private directory.
pub fn authority() -> Res<CertificateAuthority> {
    authority_in(&dir())
}

pub(crate) fn authority_in(directory: &Path) -> Res<CertificateAuthority> {
    let _lock = lock_dir(directory)?; // two processes that create it would mix the key of one with the certificate of the other
    let (cert, key) = (directory.join("ca.pem"), directory.join("ca.key"));
    let create = || -> Res<()> {
        // The library falls back to weak randomness without this device; a signing key must not.
        File::open("/dev/urandom").map_err(|e| format!("Cannot create keys without /dev/urandom: {e}"))?;
        let options = CaOptions { valid_days: CA_DAYS, organization: Some("Vpn4Hound".into()), ..CaOptions::default() };
        let created = CertificateAuthority::create_with("Vpn4Hound Panel CA", &options).map_err(|e| format!("Cannot create the panel CA: {e}"))?;
        let save = |path: &Path, text: &str| write_private(path, text.as_bytes()).map_err(|e| format!("Cannot write {}: {e}", path.display()));
        save(&key, created.private_key_pem())?;
        save(&cert, created.certificate_pem())
    };
    if !cert.exists() {
        create()?;
    }
    let mode = std::fs::metadata(&key).map_err(|e| format!("Cannot read {}: {e}", key.display()))?.permissions().mode();
    if mode & 0o077 != 0 {
        return Err(format!("{} must be private (chmod 600).", key.display()));
    }
    let load = || CertificateAuthority::load(&read(&cert)?, &read(&key)?).map_err(|e| format!("Invalid panel CA: {e}"));
    match load() {
        // Left by versions that did not lock. Nothing can be signed for that certificate, so nobody loses a working CA.
        Err(error) if error.contains(OTHER_KEY) => {
            create()?;
            eprintln!("The panel CA had the key of another certificate and was created again. Copy the profiles to the devices again.");
            emit("web", Level::Warning, "panel_ca.replaced", Json::object());
            load()
        }
        result => result,
    }
}

/// The public certificate of the authority, for the profiles of the peers.
pub fn ca_pem() -> Res<String> {
    Ok(authority()?.certificate_pem().to_string())
}

pub fn fingerprint(pem: &str) -> Res<String> {
    let certificate = Certificate::from_pem(pem).map_err(|e| format!("Invalid certificate: {e}"))?;
    Ok(sha256(&certificate.der).iter().map(|byte| format!("{byte:02X}")).collect::<Vec<_>>().join(":"))
}

/// Public facts of the authority, without creating it.
pub fn info() -> Json {
    let Some(certificate) = read(&dir().join("ca.pem")).ok().and_then(|pem| Certificate::from_pem(&pem).ok()) else {
        return obj! { "exists" => false };
    };
    obj! {
        "exists" => true, "subject" => certificate.subject.rfc4514(), "fingerprintSha256" => fingerprint(&certificate.to_pem()).unwrap_or_default(),
        "notAfter" => iso_utc(certificate.not_after as f64), "expired" => (certificate.not_after as f64) <= unix_now(),
    }
}

/// The key exchange the panel accepts in the tunnel: `pq` (only hybrid or ML-KEM groups, the default) or `hybrid`.
pub fn policy(name: &str) -> Res<KeyExchange> {
    match name {
        "" | "pq" => Ok(KeyExchange::PostQuantum),
        "hybrid" => Ok(KeyExchange::Hybrid),
        _ => Err("The key exchange of the panel must be pq (X25519MLKEM768 and other ML-KEM groups only) or hybrid.".into()),
    }
}

/// What the certificate names: the panel name and the addresses of the server in the tunnel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Identity {
    pub name: String,
    pub addresses: Vec<IpAddr>,
}

struct Issued {
    config: Arc<TlsServerConfig>,
    not_after: f64,
}

/// Serves the leaf of [`Identity`], signed again shortly before it expires.
pub struct Provider {
    identity: Identity,
    exchange: KeyExchange,
    directory: PathBuf,
    issued: Mutex<Option<Issued>>,
}

impl Provider {
    pub fn new(identity: Identity, exchange: KeyExchange) -> Res<Provider> {
        Provider::in_dir(identity, exchange, dir())
    }

    pub(crate) fn in_dir(identity: Identity, exchange: KeyExchange, directory: PathBuf) -> Res<Provider> {
        let provider = Provider { identity, exchange, directory, issued: Mutex::new(None) };
        provider.current()?;
        Ok(provider)
    }

    fn issue(&self) -> Res<Issued> {
        let authority = authority_in(&self.directory)?;
        let options = IssueOptions {
            dns_names: vec![self.identity.name.clone()],
            ip_addresses: self.identity.addresses.clone(),
            valid_days: LEAF_DAYS,
            ..IssueOptions::default()
        };
        let material = authority.issue_with(&self.identity.name, &options).map_err(|e| format!("Cannot sign the panel certificate: {e}"))?;
        let mut config = material.server_config(&["http/1.1".to_string()], None);
        config.groups = self.exchange.groups();
        Ok(Issued { config: Arc::new(config), not_after: material.not_valid_after() as f64 })
    }

    fn current(&self) -> Res<Arc<TlsServerConfig>> {
        let mut issued = self.issued.lock().unwrap_or_else(PoisonError::into_inner);
        if issued.as_ref().is_none_or(|issued| issued.not_after - unix_now() < RENEW_SECONDS) {
            *issued = Some(self.issue()?);
        }
        Ok(issued.as_ref().map(|issued| issued.config.clone()).expect("issued above"))
    }

    pub fn identity(&self) -> &Identity {
        &self.identity
    }

    pub fn describe(&self) -> Json {
        let issued = self.issued.lock().unwrap_or_else(PoisonError::into_inner);
        let groups: Vec<Json> = self.exchange.groups().iter().map(|group| Json::from(group.name())).collect();
        obj! {
            "name" => self.identity.name.as_str(),
            "addresses" => self.identity.addresses.iter().map(|ip| Json::from(ip.to_string())).collect::<Vec<_>>(),
            "keyExchange" => Json::Array(groups),
            "certificateNotAfter" => issued.as_ref().map_or(Json::Null, |issued| Json::from(iso_utc(issued.not_after))),
        }
    }
}

impl TlsProvider for Provider {
    fn server_config(&self) -> Result<Arc<TlsServerConfig>, String> {
        self.current()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("v4h-panel-tls-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        path
    }

    #[test]
    fn many_at_once_create_one_authority() {
        let directory = scratch("race");
        let certificates: Vec<String> = std::thread::scope(|scope| {
            let all: Vec<_> = (0..8).map(|_| scope.spawn(|| authority_in(&directory).unwrap().certificate_pem().to_string())).collect();
            all.into_iter().map(|one| one.join().unwrap()).collect()
        });
        assert!(certificates.iter().all(|certificate| *certificate == certificates[0]));
        let _ = std::fs::remove_dir_all(directory);
    }

    #[test]
    fn the_leaf_names_the_panel_and_offers_only_post_quantum_groups() {
        let directory = scratch("leaf");
        let identity = Identity { name: DEFAULT_NAME.into(), addresses: vec!["10.77.0.1".parse().unwrap()] };
        let provider = Provider::in_dir(identity, policy("pq").unwrap(), directory.clone()).unwrap();
        let config = provider.server_config().unwrap();
        let leaf = &config.chain[0];
        assert!(leaf.dns_names.contains(&DEFAULT_NAME.to_string()) && leaf.ip_addresses.len() == 1);
        assert!(!config.groups.is_empty() && config.groups.iter().all(|group| group.name().contains("MLKEM")));
        let again = authority_in(&directory).unwrap();
        assert_eq!(fingerprint(again.certificate_pem()).unwrap().len(), 95);
        // The key of another authority is noticed and both are created again, once.
        let other = scratch("leaf-other");
        authority_in(&other).unwrap();
        std::fs::copy(other.join("ca.key"), directory.join("ca.key")).unwrap();
        let repaired = authority_in(&directory).unwrap();
        assert_ne!(repaired.certificate_pem(), again.certificate_pem());
        assert_eq!(authority_in(&directory).unwrap().certificate_pem(), repaired.certificate_pem());
        let _ = std::fs::remove_dir_all(other);
        assert!(policy("classical").is_err());
        let _ = std::fs::remove_dir_all(directory);
    }
}

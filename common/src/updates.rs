//! Update check and in-place upgrade from the project's GitHub Releases.
//!
//! Only installations from the .deb can upgrade themselves: the new package is downloaded over
//! HTTPS, its size and SHA-256 are checked against the release's SHA256SUMS and its control fields
//! against the expected package and version, then `apt-get install` replaces it. Integrity rests on
//! GitHub; a compromised release account is outside what this check can detect.

use std::fs;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use wsbuilder::crypto::hex;
use wsbuilder::hash::Sha256;
use wsbuilder::Json;

use crate::{crypto, fetch, VERSION};

const LATEST: &str = "https://api.github.com/repos/jorgelsc-dev/vpn4hound/releases/latest";
const ALLOWED: [&str; 4] = [
    "https://github.com/",
    "https://objects.githubusercontent.com/",
    "https://release-assets.githubusercontent.com/",
    "https://api.github.com/",
];
const MAX_DEB: i64 = 200 * 1024 * 1024;

/// The .deb package and the executable it installs in /usr/bin.
#[derive(Clone, Copy)]
pub struct Package {
    pub name: &'static str,
    pub executable: &'static str,
}

pub fn parse(version: &str) -> Option<[u32; 3]> {
    let parts: Vec<_> = version.strip_prefix('v').unwrap_or(version).split('.').collect();
    let numbers: Option<Vec<u32>> =
        parts.iter().map(|p| p.bytes().all(|b| b.is_ascii_digit()).then(|| p.parse().ok())?).collect();
    numbers?.try_into().ok()
}

fn get(url: &str, limit: usize, timeout: Duration) -> Result<Vec<u8>, String> {
    let accept = if url.starts_with("https://api.github.com/") { "application/vnd.github+json" } else { "application/octet-stream" };
    let allow = |url: &str| {
        if ALLOWED.iter().any(|prefix| url.starts_with(prefix)) {
            Ok(())
        } else {
            Err("refusing a download outside GitHub".to_string())
        }
    };
    fetch::get(&fetch::Request { url, accept, limit, timeout, allow: &allow }).map_err(|e| format!("cannot download from GitHub: {e}"))
}

pub struct Asset {
    name: String,
    url: String,
    size: i64,
}

pub struct Release {
    pub version: String,
    pub url: String,
    pub published: String,
    pub notes: String,
    pub assets: Vec<Asset>,
}

impl Release {
    fn asset(&self, name: &str) -> Option<&Asset> {
        self.assets.iter().find(|asset| asset.name == name)
    }
}

fn read_release(text: &str) -> Result<Release, String> {
    let release = Json::parse(text).map_err(|_| "invalid release metadata")?;
    let field = |name: &str| release.get(name).and_then(Json::as_str).unwrap_or("").to_string();
    let tag = field("tag_name");
    if parse(&tag).is_none() {
        return Err(format!("latest release tag is not vX.Y.Z: {tag:?}"));
    }
    let assets = release.get("assets").and_then(Json::as_array).map(Vec::as_slice).unwrap_or_default();
    let assets = assets.iter().filter_map(|asset| {
        Some(Asset {
            name: asset.get("name")?.as_str()?.to_string(),
            url: asset.get("browser_download_url")?.as_str()?.to_string(),
            size: asset.get("size")?.as_i64()?,
        })
    });
    Ok(Release {
        version: tag.trim_start_matches('v').to_string(),
        url: field("html_url"),
        published: field("published_at"),
        notes: field("body").chars().take(6000).collect(),
        assets: assets.collect(),
    })
}

pub fn latest(timeout: Duration) -> Result<Release, String> {
    let body = get(LATEST, 1024 * 1024, timeout)?;
    read_release(&String::from_utf8_lossy(&body))
}

/// What the user interfaces show.
pub struct Status {
    pub release: Release,
    pub available: bool,
    pub installable: bool,
    /// Why this installation cannot upgrade itself; empty when it can.
    pub reason: &'static str,
}

fn installed_from_package(package: Package) -> bool {
    std::env::current_exe().is_ok_and(|exe| exe == Path::new("/usr/bin").join(package.executable))
}

fn in_path(program: &str) -> bool {
    std::env::var_os("PATH").is_some_and(|path| std::env::split_paths(&path).any(|dir| dir.join(program).is_file()))
}

fn deb_name(package: Package, version: &str) -> String {
    let arch = if cfg!(target_arch = "aarch64") { "arm64" } else { "amd64" };
    format!("{}_{version}_{arch}.deb", package.name)
}

fn assess(release: Release, current: &str, package: Package, from_package: bool) -> Status {
    let available = parse(current).is_some_and(|current| parse(&release.version) > Some(current));
    let deb = deb_name(package, &release.version);
    let reason = if parse(current).is_none() {
        "Running from a source build: update with git pull."
    } else if !from_package {
        "Not installed from the .deb package: download it from the release page."
    } else if !cfg!(any(target_arch = "x86_64", target_arch = "aarch64")) {
        "Packages are built for x86_64 and ARM64 only."
    } else if available && (release.asset(&deb).is_none() || release.asset("SHA256SUMS").is_none()) {
        "The release does not carry this package and its checksums."
    } else if !in_path("apt-get") {
        "apt-get is required to install the package."
    } else {
        ""
    };
    Status { release, available, installable: available && reason.is_empty(), reason }
}

pub fn check(package: Package, timeout: Duration) -> Result<Status, String> {
    Ok(assess(latest(timeout)?, VERSION, package, installed_from_package(package)))
}

fn expected_digest(sums: &str, name: &str) -> Option<String> {
    sums.lines().find_map(|line| {
        let (digest, file) = line.trim().split_once("  ")?;
        let valid = digest.len() == 64 && digest.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
        (valid && file.trim_start_matches('*') == name).then(|| digest.to_string())
    })
}

/// A verified .deb in its own temporary directory, removed on drop.
pub struct Download {
    folder: PathBuf,
    path: PathBuf,
}

impl Drop for Download {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.folder);
    }
}

pub fn download(package: Package, release: &Release, timeout: Duration) -> Result<Download, String> {
    let name = deb_name(package, &release.version);
    let (Some(asset), Some(sums)) = (release.asset(&name), release.asset("SHA256SUMS")) else {
        return Err("the release does not carry this package and its checksums".into());
    };
    let sums = get(&sums.url, 64 * 1024, timeout)?;
    let expected = expected_digest(&String::from_utf8_lossy(&sums), &name)
        .ok_or_else(|| format!("{name} is not listed in SHA256SUMS"))?;
    if !(1..=MAX_DEB).contains(&asset.size) {
        return Err("unexpected package size".into());
    }
    let data = get(&asset.url, asset.size as usize, timeout)?;
    if data.len() as i64 != asset.size || hex(&Sha256::digest(&data)) != expected {
        return Err("checksum mismatch: the download was not installed".into());
    }
    let folder = std::env::temp_dir().join(format!("vpn4hound-update-{}", hex(&crypto::random::<8>())));
    let explain = |e: std::io::Error| format!("cannot save the package: {e}");
    fs::DirBuilder::new().mode(0o700).create(&folder).map_err(explain)?; // fails if the name exists
    let file = Download { path: folder.join(&name), folder };
    fs::write(&file.path, data).map_err(explain)?;
    fs::set_permissions(&file.folder, fs::Permissions::from_mode(0o755)).map_err(explain)?; // apt's sandbox user reads it
    let control = Command::new("dpkg-deb").arg("-f").arg(&file.path).args(["Package", "Version"]).output();
    let control = control.map_err(|e| format!("cannot run dpkg-deb: {e}"))?;
    let control = String::from_utf8_lossy(&control.stdout);
    let field = |name: &str| control.lines().find_map(|l| l.strip_prefix(name)?.strip_prefix(": "));
    if field("Package") != Some(package.name) || field("Version") != Some(&release.version) {
        return Err("the package's control fields do not match the release".into());
    }
    Ok(file)
}

/// `apt-get install` of a verified .deb; needs root. Returns the tail of apt's output.
pub fn install(file: &Download, timeout: Duration) -> Result<String, String> {
    let log = file.folder.join("apt.log");
    let output = fs::File::create(&log).map_err(|e| e.to_string())?;
    let mut child = Command::new("apt-get")
        .args(["install", "-y", "--no-install-recommends"])
        .arg(&file.path)
        .env("DEBIAN_FRONTEND", "noninteractive")
        .stdin(std::process::Stdio::null())
        .stderr(output.try_clone().map_err(|e| e.to_string())?)
        .stdout(output)
        .spawn()
        .map_err(|e| format!("cannot run apt-get: {e}"))?;
    let deadline = Instant::now() + timeout;
    let status = loop {
        match child.try_wait().map_err(|e| e.to_string())? {
            Some(status) => break status,
            None if Instant::now() > deadline => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("apt-get did not finish in time".into());
            }
            None => std::thread::sleep(Duration::from_millis(200)),
        }
    };
    let text = String::from_utf8_lossy(&fs::read(&log).unwrap_or_default()).trim().to_string();
    let tail = |count: usize| text.chars().skip(text.chars().count().saturating_sub(count)).collect::<String>();
    if status.success() {
        Ok(tail(3000))
    } else {
        Err(format!("apt-get failed ({status}): {}", tail(600)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PACKAGE: Package = Package { name: "vpn4hound-cli", executable: "Vpn4HoundCli" };

    fn release(version: &str, assets: &[&str]) -> Release {
        let assets: Vec<_> = assets
            .iter()
            .map(|name| format!(r#"{{"name":"{name}","browser_download_url":"https://github.com/x","size":5}}"#))
            .collect();
        read_release(&format!(r#"{{"tag_name":"v{version}","html_url":"u","body":null,"assets":[{}]}}"#, assets.join(","))).unwrap()
    }

    #[test]
    fn versions() {
        assert_eq!(parse("v1.20.3"), Some([1, 20, 3]));
        assert!(parse("0.10.0") > parse("0.9.9"));
        for bad in ["", "dev", "1.2", "1.2.3.4", "1.2.x", "1.2.-3", "1.2.+3", "1..3"] {
            assert_eq!(parse(bad), None, "{bad}");
        }
        assert!(read_release(r#"{"tag_name":"nightly"}"#).is_err() && read_release("x").is_err());
    }

    #[test]
    fn only_packaged_older_installations_can_upgrade() {
        let assets = [deb_name(PACKAGE, "0.4.0"), "SHA256SUMS".into()];
        let assets = [assets[0].as_str(), assets[1].as_str()];
        let state = |current, from, assets: &[&str]| {
            let status = assess(release("0.4.0", assets), current, PACKAGE, from);
            (status.available, status.installable)
        };
        assert_eq!(state("0.3.0", true, &assets), (true, in_path("apt-get")));
        assert_eq!(state("0.4.0", true, &assets), (false, false));
        assert_eq!(state("0.3.0", false, &assets), (true, false));
        assert_eq!(state("0.3.0", true, &assets[..1]), (true, false));
        assert_eq!(state("dev", true, &assets), (false, false));
    }

    #[test]
    fn digests_are_matched_by_exact_name() {
        let digest = "a".repeat(64);
        let sums = format!("{digest}  other.deb\n{digest} *bad\nXYZ  cli.deb\n{}  *cli.deb\n", "b".repeat(64));
        assert_eq!(expected_digest(&sums, "cli.deb"), Some("b".repeat(64)));
        assert_eq!(expected_digest(&sums, "missing.deb"), None);
    }

    #[test]
    fn downloads_outside_github_are_refused() {
        for url in ["https://github.com.evil.example/x", "http://github.com/x"] {
            assert!(get(url, 10, Duration::from_secs(1)).unwrap_err().contains("outside GitHub"));
        }
    }
}

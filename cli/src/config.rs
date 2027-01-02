//! Loads a peer profile from a local file or an explicitly supplied secure URL.

use std::fs::{File, OpenOptions};
use std::io::Read;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::time::Duration;

use vpn4hound_common::fetch;
use vpn4hound_common::profile::INVALID;
pub use vpn4hound_common::profile::{validate, Profile};
use wsbuilder::Json;

const MAX_PROFILE: usize = 65536;

pub fn is_url(source: &str) -> bool {
    source.starts_with("https://") || source.starts_with("http://")
}

fn check_url(url: &str, https_only: bool) -> Result<(), String> {
    if https_only && !url.starts_with("https://") {
        return Err("An HTTPS peer URL must stay on HTTPS across redirects.".into());
    }
    let rest = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://"));
    let authority = rest.and_then(|rest| rest.split(['/', '?', '#']).next()).filter(|authority| !authority.is_empty());
    let Some(authority) = authority.filter(|authority| !authority.contains('@')) else {
        return Err("Use an HTTPS peer URL without embedded credentials.".into());
    };
    let host = authority.split(':').next().unwrap_or("");
    if url.starts_with("http://") && host != "127.0.0.1" && host != "localhost" {
        return Err("Use HTTPS for remote peer URLs, or transfer the JSON file securely.".into());
    }
    Ok(())
}

fn expand_home(source: &str) -> PathBuf {
    match (source.strip_prefix("~/"), std::env::var_os("HOME")) {
        (Some(rest), Some(home)) => Path::new(&home).join(rest),
        _ => PathBuf::from(source),
    }
}

/// Absolute form of a local source, so it stays valid after `sudo`.
pub fn absolute(source: &str) -> String {
    let path = expand_home(source);
    std::path::absolute(&path).unwrap_or(path).to_string_lossy().into_owned()
}

fn owners() -> Vec<u32> {
    // SAFETY: geteuid has no preconditions.
    let euid = unsafe { libc::geteuid() };
    let mut owners = vec![0, euid];
    // Under sudo the invoking user still owns the file; SUDO_UID is only trusted when we are root.
    if euid == 0 {
        owners.extend(std::env::var("SUDO_UID").ok().and_then(|uid| uid.parse::<u32>().ok()));
    }
    owners
}

fn read_private_file(source: &str, owners: &[u32]) -> Result<Vec<u8>, String> {
    let path = expand_home(source);
    let explain = |e: std::io::Error| format!("Cannot read {}: {e}", path.display());
    // O_NONBLOCK keeps a FIFO from hanging the open; checks run on the opened descriptor (no TOCTOU).
    let file: File =
        OpenOptions::new().read(true).custom_flags(libc::O_NONBLOCK | libc::O_NOCTTY).open(&path).map_err(explain)?;
    let info = file.metadata().map_err(explain)?;
    if !info.is_file() {
        return Err("Peer profile must be a regular file.".into());
    }
    if !owners.contains(&info.uid()) {
        return Err("Peer profile must be owned by you or root.".into());
    }
    if info.mode() & 0o077 != 0 {
        let quoted = path.to_string_lossy().replace('\'', r"'\''");
        return Err(format!("Peer profile is accessible to other users; run: chmod 600 '{quoted}'"));
    }
    let mut content = Vec::new();
    file.take(MAX_PROFILE as u64 + 1).read_to_end(&mut content).map_err(explain)?;
    Ok(content)
}

pub fn load(source: &str) -> Result<Profile, String> {
    let content = if is_url(source) {
        let https_only = source.starts_with("https://"); // local HTTP is allowed only as the initial origin
        fetch::get(&fetch::Request {
            url: source,
            accept: "application/json",
            limit: MAX_PROFILE,
            timeout: Duration::from_secs(15),
            allow: &|url| check_url(url, https_only),
        })?
    } else {
        read_private_file(source, &owners())?
    };
    if content.len() > MAX_PROFILE {
        return Err("Invalid peer file: expected client JSON, at most 64 KiB.".into());
    }
    let text = std::str::from_utf8(&content).map_err(|_| INVALID)?;
    validate(&Json::parse(text).map_err(|_| INVALID)?)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::io::Write;
    use std::net::TcpListener;
    use std::os::unix::fs::PermissionsExt;
    use vpn4hound_common::contracts::unix_time;
    use vpn4hound_common::crypto;
    use vpn4hound_common::profile::REQUIRED;

    pub fn sample() -> Json {
        let (private, _) = crypto::generate_keypair();
        let (_, server) = crypto::generate_keypair();
        wsbuilder::obj! { "server" => "vpn.example.com:51821", "server_public_key" => server, "private_key" => private,
        "address" => "10.77.0.2/24", "mtu" => 1380, "iface" => "vpn4h1" }
    }

    fn with(field: &str, value: impl Into<Json>) -> Json {
        let mut profile = sample();
        profile.set(field, value);
        profile
    }

    fn list(items: &[&str]) -> Json {
        Json::Array(items.iter().map(|item| Json::from(*item)).collect())
    }

    fn file(name: &str, content: &[u8], mode: u32) -> String {
        let path = std::env::temp_dir().join(format!("vpn4h-{}-{name}", std::process::id()));
        std::fs::write(&path, content).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).unwrap();
        path.to_string_lossy().into_owned()
    }

    #[test]
    fn current_and_older_profiles_are_valid() {
        for address in ["10.77.0.2/24", "10.0.0.2/8", "172.16.0.5/30", "192.168.1.1/16"] {
            assert!(validate(&with("address", address)).is_ok(), "{address}");
        }
        for mtu in [576, 1380, 9000] {
            assert_eq!(validate(&with("mtu", mtu)).unwrap().mtu, mtu as u32);
        }
        assert!(validate(&with("full_tunnel", false)).is_ok()); // old split profiles become full tunnels
        assert_eq!(validate(&with("dns", "1.1.1.1")).unwrap().dns.len(), 1);
        let mut dual = with("address6", "fd77::2/64");
        dual.set("server", "[2001:db8::1]:51821").set("dns", list(&["2606:4700:4700::1111"]));
        let dual = validate(&dual).unwrap();
        assert_eq!((dual.host.as_str(), dual.address6.is_some()), ("2001:db8::1", true));
    }

    #[test]
    fn the_panel_of_the_server_comes_with_its_authority() {
        let ca = wsbuilder::pki::CertificateAuthority::create("Test Panel CA").unwrap().certificate_pem().to_string();
        let panel = wsbuilder::obj! { "name" => "Panel.Home.Arpa", "domain" => "home.arpa", "ca" => ca.as_str() };
        let parsed = validate(&with("panel", panel)).unwrap().panel.unwrap();
        assert_eq!((parsed.name.as_str(), parsed.domain.as_str()), ("vpn.internal", "home.arpa"), "an older name is the one of now");
        let leaf = wsbuilder::pki::CertificateAuthority::create("Other").unwrap().issue("leaf.example").unwrap().certificate_pem;
        for bad in [
            wsbuilder::obj! { "name" => "panel.home.arpa", "ca" => leaf.as_str() }, wsbuilder::obj! { "name" => "panel.home.arpa", "ca" => "x" },
            wsbuilder::obj! { "name" => "bad name", "ca" => ca.as_str() }, wsbuilder::obj! { "name" => "p.example", "ca" => ca.as_str(), "x" => 1 },
            Json::from("panel.home.arpa"),
        ] {
            assert!(validate(&with("panel", bad.clone())).is_err(), "{}", bad.dump());
        }
    }

    #[test]
    fn unusable_profiles_are_rejected() {
        let mut bad = vec![
            with("iface", "../escape"), with("mtu", "1380"), with("mtu", true), with("private_key", "fake"),
            with("full_tunnel", Json::object()), with("server", "0.0.0.0:51821"), with("server", "host"),
            with("device_id", "wrong"), with("expires_at", 1), with("revoked", true), with("revoked", "no"),
            with("credential_version", 0), with("issued_at", unix_time() + 1000), with("unknown", 1),
            with("address6", "10.0.0.2/24"), with("address6", "fd77::2/48"), with("revocation_reason", 1), Json::array(),
        ];
        bad.extend([575, 9001, 65535].map(|mtu| with("mtu", mtu)));
        bad.extend(["10.77.0.0/24", "10.77.0.255/24", "10.77.0.2/31", "10.77.0.2", "127.0.0.1/8", "224.0.0.5/24", "169.254.1.2/16",
                    "240.0.0.1/8", "0.0.0.1/7", "fd77::2/64"].map(|address| with("address", address)));
        bad.extend([&["0.0.0.0"][..], &["127.0.0.53"], &["224.0.0.251"], &["255.255.255.255"], &["1.1.1.1"; 5], &["::1"], &["x"]]
            .map(|dns| with("dns", list(dns))));
        bad.push(with("dns", Json::Array(vec![Json::Int(16843009)])));
        for name in REQUIRED {
            let Json::Object(fields) = sample() else { unreachable!() };
            bad.push(Json::Object(fields.into_iter().filter(|(field, _)| field != name).collect()));
        }
        for profile in bad {
            assert!(validate(&profile).is_err(), "{}", profile.dump());
        }
    }

    #[test]
    fn files_must_be_private_regular_and_owned() {
        let text = sample().dump();
        let good = file("good.json", text.as_bytes(), 0o600);
        assert!(load(&good).is_ok());
        assert!(read_private_file(&good, &[u32::MAX]).unwrap_err().contains("owned by you"));
        for mode in [0o644, 0o664, 0o640, 0o620, 0o601] {
            let error = load(&file("open.json", text.as_bytes(), mode)).err().unwrap();
            assert!(error.contains("chmod 600") && !error.contains("private_key"), "{error}");
        }
        assert!(load("/dev/null").err().unwrap().contains("regular file"));
        assert!(load(&file("large.json", &[b' '; 65537], 0o600)).err().unwrap().contains("64 KiB"));
        assert!(load(&file("binary.json", b"\xff", 0o600)).is_err() && load("/nonexistent").is_err());
    }

    #[test]
    fn insecure_urls_and_downgrades_are_refused() {
        for url in ["http://192.0.2.44/profile", "https://user:password@example.com/profile", "http://localhost.evil.example/", "https://"] {
            assert!(check_url(url, false).is_err(), "{url}");
        }
        assert!(check_url("http://127.0.0.1:8080/p", false).is_ok() && check_url("http://127.0.0.1/p", true).is_err());
        assert!(check_url("https://example.com/p", true).is_ok());
    }

    #[test]
    fn local_http_follows_a_bounded_number_of_local_redirects() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let body = sample().dump();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let mut buffer = [0u8; 4096];
                let size = stream.read(&mut buffer).unwrap();
                let request = String::from_utf8_lossy(&buffer[..size]).into_owned();
                let reply = match request.split_whitespace().nth(1).unwrap() {
                    "/peer" => format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()),
                    "/once" => "HTTP/1.1 302 Found\r\nLocation: /peer\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".into(),
                    "/remote" => "HTTP/1.1 302 Found\r\nLocation: http://192.0.2.44/\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".into(),
                    _ => "HTTP/1.1 302 Found\r\nLocation: /loop\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".into(),
                };
                stream.write_all(reply.as_bytes()).unwrap();
            }
        });
        assert!(load(&format!("http://127.0.0.1:{port}/peer")).is_ok());
        assert!(load(&format!("http://127.0.0.1:{port}/once")).is_ok());
        assert!(load(&format!("http://127.0.0.1:{port}/loop")).err().unwrap().contains("too many redirects"));
        assert!(load(&format!("http://127.0.0.1:{port}/remote")).err().unwrap().contains("Use HTTPS"));
    }
}

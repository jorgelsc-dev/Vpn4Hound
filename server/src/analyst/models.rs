//! The GGUF files of the analyst in `data/models`: downloaded over HTTPS or uploaded from the panel in pieces,
//! listed, chosen and deleted. A file only takes its name once it is complete and starts as a GGUF.

use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};

use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::sync::Arc;
use std::time::Duration;

use wsbuilder::client::{ClientStream, Connector};
use wsbuilder::crypto::hex;
use wsbuilder::hash::Sha256;
use wsbuilder::tls::{self, TlsClientConfig};
use wsbuilder::{obj, Headers, HttpClient, Json, ResponseBody, SendOptions};

use crate::files::{data_dir, text, unix_now};
use crate::{changes, Res};

/// The largest model accepted.
pub const MAX_MODEL: u64 = 64 << 30;
/// Room left on the disk after a model, for the packets and the evidence (or a tenth of a small disk).
const KEEP_FREE: u64 = 2 << 30;
/// The biggest piece of an upload; the panel sends 128 KiB.
pub const MAX_PIECE: usize = 5 << 20;

static DOWNLOAD: Mutex<Json> = Mutex::new(Json::Null);
static CANCEL: AtomicBool = AtomicBool::new(false);
/// One write of an upload at a time.
static UPLOADING: Mutex<Vec<(String, u64)>> = Mutex::new(Vec::new());

pub fn dir() -> PathBuf {
    data_dir().join("models")
}

/// A plain file name ending in `.gguf`: no folders, no hidden files.
pub fn file_name(raw: &str) -> Res<String> {
    let name = raw.trim();
    let fits = (6..=128).contains(&name.len())
        && !name.starts_with('.')
        && name.to_ascii_lowercase().ends_with(".gguf")
        && name.chars().all(|letter| letter.is_ascii_alphanumeric() || "._-".contains(letter));
    fits.then(|| name.to_string()).ok_or_else(|| "The name must be a file name ending in .gguf (letters, digits, . _ -).".into())
}

/// The name at the end of a download address, without its query.
fn name_of(url: &str) -> Option<String> {
    let path = url.split(['?', '#']).next()?;
    file_name(path.rsplit('/').next()?).ok()
}

fn part(name: &str) -> PathBuf {
    dir().join(format!("{name}.part"))
}

/// Bytes free for this process on the disk of `path`.
fn free_bytes(path: &Path) -> Option<u64> {
    let path = std::ffi::CString::new(path.as_os_str().as_encoded_bytes()).ok()?;
    // SAFETY: statvfs only writes the struct it is given.
    unsafe {
        let mut stats: libc::statvfs = std::mem::zeroed();
        (libc::statvfs(path.as_ptr(), &mut stats) == 0).then(|| stats.f_bavail as u64 * stats.f_frsize as u64)
    }
}

/// The most a new model may take here.
fn room() -> u64 {
    let _ = fs::create_dir_all(dir());
    free_bytes(&dir()).map_or(MAX_MODEL, |free| free.saturating_sub(KEEP_FREE.min(free / 10)).min(MAX_MODEL))
}

pub fn is_gguf(path: &Path) -> bool {
    let mut magic = [0u8; 4];
    File::open(path).and_then(|mut file| file.read_exact(&mut magic)).is_ok() && &magic == b"GGUF"
}

/// The models that are here, the pieces of uploads and the download.
pub fn list(in_use: &Path) -> Json {
    let (mut models, mut partial) = (Vec::new(), Vec::new());
    let mut entries: Vec<_> = fs::read_dir(dir()).map(|found| found.flatten().collect()).unwrap_or_default();
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let (path, name) = (entry.path(), entry.file_name().to_string_lossy().into_owned());
        let Ok(meta) = entry.metadata() else { continue };
        if !meta.is_file() {
            continue;
        }
        let modified = meta.modified().ok().and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0.0, |age| age.as_secs_f64());
        if let Some(stem) = name.strip_suffix(".part") {
            partial.push(obj! { "name" => stem, "bytes" => meta.len() as i64, "modified" => modified });
        } else if file_name(&name).is_ok() {
            models.push(obj! {
                "name" => name.as_str(), "path" => path.to_string_lossy().into_owned(), "bytes" => meta.len() as i64,
                "sizeMb" => (meta.len() as f64 / 1_048_576.0).round() as i64, "modified" => modified, "inUse" => path == in_use,
            });
        }
    }
    let free = free_bytes(&dir()).map(|free| (free / 1_048_576) as i64);
    obj! {
        "dir" => dir().to_string_lossy().into_owned(), "models" => Json::Array(models), "partial" => Json::Array(partial),
        "download" => download(), "freeMb" => free, "maxMb" => (room() / 1_048_576) as i64,
    }
}

pub fn download() -> Json {
    DOWNLOAD.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

fn set_download(change: impl FnOnce(&mut Json)) {
    change(&mut DOWNLOAD.lock().unwrap_or_else(PoisonError::into_inner));
}

/// Puts `path` in `analyst.json`, keeping the other settings.
fn choose(path: &Path) -> Res<()> {
    let mut document = super::document();
    document.set("model", path.to_string_lossy().into_owned());
    super::Settings::compile(&document)?;
    changes::replace("analyst.json", &document)
}

/// Starts downloading `url` (HTTPS only, redirects followed) in the background; `then_use` chooses it when done.
pub fn start_download(url: &str, name: &str, sha256: &str, then_use: bool) -> Res<Json> {
    let url = url.trim();
    if !url.to_ascii_lowercase().starts_with("https://") || url.len() > 2048 || url.contains(char::is_whitespace) {
        return Err("Give an https:// address of a .gguf file.".into());
    }
    let (origin, target) = split_https(url)?;
    let shown = format!("{origin}{}", target.split('?').next().unwrap_or("")); // no query: it may carry a token
    let name = if name.trim().is_empty() { name_of(url).ok_or("Name the file: the address does not end in a .gguf name.")? } else { file_name(name)? };
    let sha256 = sha256.trim().to_ascii_lowercase();
    if !sha256.is_empty() && (sha256.len() != 64 || !sha256.bytes().all(|byte| byte.is_ascii_hexdigit())) {
        return Err("sha256 must be 64 hexadecimal characters, or empty.".into());
    }
    let target = dir().join(&name);
    if target.exists() {
        return Err(format!("{name} is already here; delete it first or choose it."));
    }
    let limit = room();
    if limit < 64 << 20 {
        return Err(format!("There is no room on the disk of {}.", dir().display()));
    }
    {
        let mut job = DOWNLOAD.lock().unwrap_or_else(PoisonError::into_inner);
        if text(&job, "state") == "running" {
            return Err("A model is already downloading; wait or cancel it.".into());
        }
        *job = obj! { "state" => "running", "name" => name.as_str(), "url" => shown, "bytes" => 0, "total" => Json::Null, "started" => unix_now() };
    }
    CANCEL.store(false, Ordering::SeqCst);
    let url = url.to_string();
    std::thread::Builder::new()
        .name("model-download".into())
        .spawn(move || {
            let cancel = || CANCEL.load(Ordering::SeqCst);
            let result = fetch(&url, &part(&name), limit).and_then(|digest| {
                if !sha256.is_empty() && digest != sha256 {
                    let _ = fs::remove_file(part(&name));
                    return Err("The SHA-256 of the file is not the one given; it was removed.".into());
                }
                fs::rename(part(&name), &target).map_err(|error| format!("Cannot keep {name}: {error}"))?;
                if !is_gguf(&target) {
                    let _ = fs::remove_file(&target);
                    return Err("The file is not a GGUF model; it was removed.".into());
                }
                if then_use {
                    choose(&target)?;
                }
                Ok(digest)
            });
            if let Err(error) = &result {
                eprintln!("Model download of {name} failed: {error}");
                let _ = fs::remove_file(part(&name));
            }
            set_download(|job| {
                job.set("finished", unix_now());
                match result {
                    Ok(digest) => _ = job.set("state", "done").set("sha256", digest).set("path", target.to_string_lossy().into_owned()).set("chosen", then_use),
                    Err(error) => _ = job.set("state", if cancel() { "cancelled" } else { "failed" }).set("error", error),
                }
            });
        })
        .map_err(|error| format!("Cannot start the download: {error}"))?;
    Ok(download())
}

pub use crate::web::gate::is_public;

/// Connects only to public addresses, and to the address that was checked: a name that resolves again to
/// another address (DNS rebinding) cannot slip past the check.
fn public_connector() -> Connector {
    Arc::new(|host: &str, port: u16, name: &str, timeout: Duration| {
        let refused = || std::io::Error::new(std::io::ErrorKind::PermissionDenied, format!("{host} is not a public address"));
        let addresses: Vec<SocketAddr> = (host, port).to_socket_addrs()?.collect();
        if addresses.is_empty() || addresses.iter().any(|address| !is_public(address.ip())) {
            return Err(refused());
        }
        let mut last = refused();
        for address in addresses {
            match TcpStream::connect_timeout(&address, timeout) {
                Ok(tcp) => {
                    tcp.set_read_timeout(Some(timeout))?;
                    tcp.set_write_timeout(Some(timeout))?;
                    return Ok(Box::new(tls::connect(tcp, name, TlsClientConfig::default())?) as Box<dyn ClientStream>);
                }
                Err(error) => last = error,
            }
        }
        Err(last)
    })
}

/// Splits `https://host[:port]/target` and refuses anything else.
fn split_https(url: &str) -> Res<(String, String)> {
    let rest = url.strip_prefix("https://").ok_or("Only https:// addresses are followed.")?;
    let rest = rest.split('#').next().unwrap_or("");
    let at = rest.find(['/', '?']).unwrap_or(rest.len());
    let (origin, target) = rest.split_at(at);
    if origin.is_empty() || origin.contains('@') {
        return Err("Give an https:// address without user or password.".into());
    }
    Ok((format!("https://{origin}"), if target.starts_with('/') { target.to_string() } else { format!("/{target}") }))
}

/// Downloads `url` into `path` with at most `limit` bytes and returns its SHA-256. HTTPS to public addresses only,
/// with every redirect checked again; no proxy.
fn fetch(url: &str, path: &Path, limit: u64) -> Res<String> {
    let mut url = url.to_string();
    for _ in 0..6 {
        let (origin, target) = split_https(&url)?;
        let client = HttpClient::new(&origin).map_err(|error| error.to_string())?.with_connector(public_connector());
        let mut headers = Headers::new();
        headers.set("User-Agent", "vpn4hound-analyst");
        let options = SendOptions { io_timeout: Duration::from_secs(60), body_timeout: Duration::from_secs(60), stream_unbounded: true,
            max_body: 1 << 20, stream_all: true };
        let response = client.send("GET", &target, &headers, b"", &options).map_err(|error| error.to_string())?;
        match response.status {
            200 => {}
            301 | 302 | 303 | 307 | 308 => {
                let location = response.headers.get("location").ok_or("A redirect without an address.")?.trim().to_string();
                url = if location.starts_with("https://") {
                    location
                } else if location.starts_with('/') && !location.starts_with("//") {
                    format!("{origin}{location}")
                } else {
                    return Err("A redirect to an address that is not https://.".into());
                };
                continue;
            }
            status => return Err(format!("HTTP {status}")),
        }
        let total = response.headers.get("content-length").and_then(|length| length.trim().parse::<u64>().ok());
        if total.is_some_and(|total| total > limit) {
            return Err(format!("The file has {} MiB, more than the {} MiB that fit.", total.unwrap_or(0) >> 20, limit >> 20));
        }
        let chunks: Box<dyn Iterator<Item = Vec<u8>> + Send> = match response.body {
            ResponseBody::Full(body) => Box::new(std::iter::once(body)),
            ResponseBody::Stream(stream) => stream,
        };
        let mut file = File::create(path).map_err(|error| format!("Cannot write {}: {error}", path.display()))?;
        let (mut digest, mut done, mut started) = (Sha256::new(), 0u64, false);
        set_download(|job| _ = job.set("total", total.map(|total| total as i64)));
        for chunk in chunks {
            if CANCEL.load(Ordering::SeqCst) {
                return Err("Cancelled.".into());
            }
            if !started && !chunk.is_empty() {
                if !chunk.starts_with(b"GGUF") {
                    return Err("The address does not give a GGUF model.".into());
                }
                started = true;
            }
            done += chunk.len() as u64;
            if done > limit {
                return Err(format!("The file is larger than the {} MiB that fit.", limit >> 20));
            }
            digest.update(&chunk);
            file.write_all(&chunk).map_err(|error| format!("Cannot write {}: {error}", path.display()))?;
            set_download(|job| _ = job.set("bytes", done as i64));
        }
        if total.is_some_and(|total| total != done) {
            return Err("The download was cut.".into());
        }
        return Ok(hex(&digest.finalize()));
    }
    Err("Too many redirects.".into())
}

pub fn cancel_download() -> Json {
    CANCEL.store(true, Ordering::SeqCst);
    download()
}

/// One piece of an upload, written at `offset` of `name.part`. A piece at 0 starts again; a piece that does not
/// follow what was received is refused with the size received, so that the panel goes on from there.
pub fn upload(name: &str, offset: u64, size: u64, piece: &[u8]) -> Res<Json> {
    let name = file_name(name)?;
    if piece.is_empty() || piece.len() > MAX_PIECE {
        return Err(format!("A piece has from 1 to {MAX_PIECE} bytes."));
    }
    if size == 0 || size > MAX_MODEL || offset + piece.len() as u64 > size {
        return Err(format!("The size must be up to {} GiB and cover every piece.", MAX_MODEL >> 30));
    }
    if dir().join(&name).exists() {
        return Err(format!("{name} is already here; delete it first or choose it."));
    }
    if text(&download(), "state") == "running" && text(&download(), "name") == name {
        return Err(format!("{name} is downloading; upload it with another name."));
    }
    // The size given at the start of each upload; what the others still need is kept free for them.
    let mut uploads = UPLOADING.lock().unwrap_or_else(PoisonError::into_inner);
    let path = part(&name);
    let received = fs::metadata(&path).map_or(0, |meta| meta.len());
    if offset == 0 {
        if !piece.starts_with(b"GGUF") {
            return Err("This is not a GGUF model.".into());
        }
        uploads.retain(|(other, _)| *other != name && part(other).exists());
        uploads.push((name.clone(), size));
    } else if !uploads.iter().any(|(other, declared)| *other == name && *declared == size) {
        return Err("This upload was not started with this size (or the panel restarted): send it again from the start.".into());
    }
    let others: u64 = uploads.iter().filter(|(other, _)| *other != name)
        .map(|(other, declared)| declared.saturating_sub(fs::metadata(part(other)).map_or(0, |meta| meta.len()))).sum();
    if (size - offset.min(size)).saturating_add(others) > room() {
        if offset == 0 {
            uploads.retain(|(other, _)| *other != name);
        }
        return Err(format!("There is no room for {} MiB more on the disk of {}.", (size - offset.min(size)) >> 20, dir().display()));
    }
    if offset != 0 && offset != received {
        return Ok(obj! { "ok" => false, "received" => received as i64, "message" => "Go on from the bytes received." });
    }
    let mut file = OpenOptions::new().create(true).write(true).append(offset != 0).truncate(offset == 0).open(&path).map_err(|error| format!("Cannot write {}: {error}", path.display()))?;
    file.write_all(piece).map_err(|error| format!("Cannot write {}: {error}", path.display()))?;
    Ok(obj! { "ok" => true, "received" => (offset + piece.len() as u64) as i64 })
}

/// Gives the upload its name once every byte is here; `then_use` chooses it.
pub fn finish_upload(name: &str, size: u64, then_use: bool) -> Res<Json> {
    let name = file_name(name)?;
    let mut uploads = UPLOADING.lock().unwrap_or_else(PoisonError::into_inner);
    let (path, target) = (part(&name), dir().join(&name));
    let received = fs::metadata(&path).map_or(0, |meta| meta.len());
    if received != size {
        return Err(format!("{received} of {size} bytes are here; send the rest first."));
    }
    if !is_gguf(&path) {
        let _ = fs::remove_file(&path);
        return Err("This is not a GGUF model; it was removed.".into());
    }
    if target.exists() {
        return Err(format!("{name} is already here."));
    }
    fs::rename(&path, &target).map_err(|error| format!("Cannot keep {name}: {error}"))?;
    uploads.retain(|(other, _)| *other != name);
    if then_use {
        choose(&target)?;
    }
    Ok(obj! { "ok" => true, "path" => target.to_string_lossy().into_owned(), "chosen" => then_use, "message" => format!("{name} is ready.") })
}

/// Deletes a model or the piece of an upload; never the model in use.
pub fn delete(name: &str, in_use: &Path) -> Res<()> {
    let name = file_name(name.strip_suffix(".part").unwrap_or(name))?;
    let (model, piece) = (dir().join(&name), part(&name));
    if model == in_use {
        return Err("This is the model in use: choose another one first.".into());
    }
    if text(&download(), "state") == "running" && text(&download(), "name") == name {
        return Err("It is downloading: cancel it first.".into());
    }
    let removed = [model, piece].iter().filter(|path| fs::remove_file(path).is_ok()).count();
    if removed == 0 {
        return Err(format!("There is no {name}."));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::items;
    use crate::testkit::Sandbox;

    #[test]
    fn names_are_plain_gguf_files() {
        assert_eq!(file_name("Qwen2.5-1.5b_q8.GGUF").unwrap(), "Qwen2.5-1.5b_q8.GGUF");
        for bad in ["../x.gguf", "a/b.gguf", ".hidden.gguf", "model.bin", "x y.gguf", ""] {
            assert!(file_name(bad).is_err(), "{bad:?}");
        }
        assert_eq!(name_of("https://huggingface.co/Q/R/resolve/main/q-q8_0.gguf?download=true").as_deref(), Some("q-q8_0.gguf"));
        assert!(name_of("https://example.com/").is_none());
        assert!(start_download("http://example.com/m.gguf", "", "", false).is_err());
        assert!(start_download("https://example.com/m.gguf", "", "abc", false).is_err());
    }

    #[test]
    fn downloads_only_reach_public_https_addresses() {
        for private in ["127.0.0.1", "10.77.0.1", "192.168.1.5", "172.16.0.1", "169.254.169.254", "100.64.0.1", "0.0.0.0", "::1", "fd00::1",
            "fe80::1", "::ffff:127.0.0.1", "::ffff:10.0.0.1", "224.0.0.1", "255.255.255.255", "2001:db8::1", "64:ff9b::a00:1", "fec0::1", "64:ff9b:1::a00:1", "::10.0.0.1", "2001::1", "2002:a00:1::1"] {
            assert!(!is_public(private.parse().unwrap()), "{private}");
        }
        for public in ["1.1.1.1", "93.184.216.34", "2606:4700:4700::1111"] {
            assert!(is_public(public.parse().unwrap()), "{public}");
        }
        assert_eq!(split_https("https://hf.co/a/b.gguf?x=1#f").unwrap(), ("https://hf.co".into(), "/a/b.gguf?x=1".into()));
        for bad in ["http://hf.co/a", "https://user:pw@hf.co/a", "https:///a", "ftp://x"] {
            assert!(split_https(bad).is_err(), "{bad}");
        }
        let path = std::env::temp_dir().join(format!("v4h-fetch-{}", std::process::id()));
        let refused = fetch("https://127.0.0.1:1/model.gguf", &path, 1 << 20).unwrap_err();
        assert!(refused.contains("not a public address"), "{refused}");
        let _ = fs::remove_file(path);
    }

    #[test]
    fn an_upload_comes_in_pieces_and_takes_its_name_at_the_end() {
        let _sandbox = Sandbox::new();
        let body = b"GGUF\x03\0\0\0rest of the weights".to_vec();
        let size = body.len() as u64;
        assert!(upload("m.gguf", 0, size, b"NOPE").is_err(), "not a GGUF");
        assert!(flag_ok(&upload("m.gguf", 0, size, &body[..10]).unwrap()));
        let behind = upload("m.gguf", 4, size, &body[4..]).unwrap();
        assert_eq!((flag_ok(&behind), behind.get("received").and_then(Json::as_i64)), (false, Some(10)));
        assert!(finish_upload("m.gguf", size, false).is_err(), "incomplete");
        assert!(upload("m.gguf", 10, size + 1, &body[10..]).is_err(), "another size than at the start");
        assert!(flag_ok(&upload("m.gguf", 10, size, &body[10..]).unwrap()));
        assert!(upload("m.gguf", 10, size, &[0; 100]).is_err(), "past the size");
        let done = finish_upload("m.gguf", size, true).unwrap();
        assert!(is_gguf(&dir().join("m.gguf")));
        assert_eq!(text(&super::super::document(), "model"), text(&done, "path"));
        let listed = list(&dir().join("m.gguf"));
        assert_eq!(items(&listed, "models").len(), 1);
        assert!(crate::files::flag(&items(&listed, "models")[0], "inUse"));
        assert!(upload("m.gguf", 0, size, &body).is_err(), "already here");
        assert!(delete("m.gguf", &dir().join("m.gguf")).is_err(), "in use");
        delete("m.gguf", Path::new("/other.gguf")).unwrap();
        assert!(items(&list(Path::new("")), "models").is_empty());
    }

    fn flag_ok(value: &Json) -> bool {
        crate::files::flag(value, "ok")
    }
}

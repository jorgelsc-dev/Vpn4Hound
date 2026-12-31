//! Directories, private atomic writes and small JSON helpers.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use vpn4hound_common::crypto;
use wsbuilder::crypto::hex;
use wsbuilder::Json;

use crate::Res;

fn folder(variable: &str, default: &str) -> PathBuf {
    std::env::var_os(variable).filter(|value| !value.is_empty()).map_or_else(|| default.into(), PathBuf::from)
}

/// Configuration and keys.
pub fn home() -> PathBuf {
    folder("VPN4HOUND_HOME", "/etc/vpn4hound")
}

/// Status, requests between processes.
pub fn run_dir() -> PathBuf {
    folder("VPN4HOUND_RUN", "/run/vpn4hound")
}

/// Captured traffic: packets, decoded connections, evidence.
pub fn data_dir() -> PathBuf {
    folder("VPN4HOUND_DATA", "/var/lib/vpn4hound")
}

pub fn packet_db() -> PathBuf {
    data_dir().join("packets.db")
}

pub fn mitm_db() -> PathBuf {
    data_dir().join("inspection.db")
}

/// Random lowercase hex text of `2 * bytes` characters, at most 64.
pub fn token(bytes: usize) -> String {
    hex(&crypto::random::<32>()[..bytes.min(32)])
}

pub fn unix_now() -> f64 {
    wsbuilder::timeutil::now_unix()
}

pub fn create_private_dir(path: &Path) -> io::Result<()> {
    fs::DirBuilder::new().recursive(true).mode(0o700).create(path)
}

/// Waits until no other process or thread holds `directory`, and holds it until the result is dropped. Every change that
/// reads a file and writes it back needs it, or two at the same time lose one. Not reentrant: a holder that asks again
/// waits forever.
pub fn lock_dir(directory: &Path) -> Res<File> {
    let explain = |e: io::Error| format!("Cannot use {}: {e}", directory.display());
    create_private_dir(directory).map_err(explain)?;
    let file = File::open(directory).map_err(explain)?;
    loop {
        // SAFETY: `file` is an open descriptor; closing it releases the lock.
        if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX) } == 0 {
            return Ok(file);
        }
        let error = io::Error::last_os_error();
        if error.kind() != io::ErrorKind::Interrupted {
            return Err(explain(error));
        }
    }
}

/// Creates a new file only its owner can read; refuses to follow or replace anything.
pub fn create_private(path: &Path) -> io::Result<File> {
    OpenOptions::new().write(true).create_new(true).mode(0o600).custom_flags(libc::O_NOFOLLOW).open(path)
}

/// Replaces `path` atomically with a private (0600) file, durable once this returns.
pub fn write_private(path: &Path, content: &[u8]) -> io::Result<()> {
    write_private_for(path, content, None)
}

/// The same, owned by `owner` when it is given.
pub fn write_private_for(path: &Path, content: &[u8], owner: Option<u32>) -> io::Result<()> {
    let parent = path.parent().unwrap_or(Path::new("/"));
    create_private_dir(parent)?;
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let tmp = parent.join(format!(".{name}.{}", token(6)));
    let write = || {
        let mut file = create_private(&tmp)?;
        file.write_all(content)?;
        // Inside a user namespace the owner may not exist; the file then stays ours.
        let _ = owner.map(|owner| std::os::unix::fs::fchown(&file, Some(owner), None));
        file.sync_all()?;
        fs::rename(&tmp, path)
    };
    write().inspect_err(|_| drop(fs::remove_file(&tmp)))
}

pub fn write_json(path: &Path, value: &Json) -> Res<()> {
    write_private(path, value.dump_indent(2).as_bytes()).map_err(|e| format!("Cannot write {}: {e}", path.display()))
}

/// Reads at most `limit` bytes of a regular file; a longer file, a link or a device is an error.
pub fn read_limited(path: &Path, limit: usize) -> io::Result<Vec<u8>> {
    let file = OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(path)?;
    if !file.metadata()?.is_file() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "not a regular file"));
    }
    let mut content = Vec::new();
    file.take(limit as u64 + 1).read_to_end(&mut content)?;
    if content.len() > limit {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "file is too large"));
    }
    Ok(content)
}

pub const MAX_JSON: usize = 8 * 1024 * 1024;

pub fn read_json(path: &Path) -> Res<Json> {
    let explain = |e: &dyn std::fmt::Display| format!("Cannot read {}: {e}", path.display());
    let raw = read_limited(path, MAX_JSON).map_err(|e| explain(&e))?;
    Json::parse(std::str::from_utf8(&raw).map_err(|e| explain(&e))?).map_err(|_| explain(&"invalid JSON"))
}

/// The object in `path`, or an empty one when it is missing or unusable.
pub fn read_object(path: &Path) -> Json {
    read_json(path).ok().filter(|value| matches!(value, Json::Object(_))).unwrap_or_else(Json::object)
}

pub fn remove_if_exists(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// Text field of an object, or `""`.
pub fn text<'a>(value: &'a Json, key: &str) -> &'a str {
    value.get(key).and_then(Json::as_str).unwrap_or("")
}

pub fn int(value: &Json, key: &str, default: i64) -> i64 {
    value.get(key).and_then(Json::as_i64).unwrap_or(default)
}

pub fn num(value: &Json, key: &str) -> f64 {
    value.get(key).and_then(Json::as_f64).unwrap_or(0.0)
}

pub fn flag(value: &Json, key: &str) -> bool {
    value.get(key).and_then(Json::as_bool).unwrap_or(false)
}

pub fn items<'a>(value: &'a Json, key: &str) -> &'a [Json] {
    value.get(key).and_then(Json::as_array).map_or(&[], Vec::as_slice)
}

/// Fails on anything but an object made only of `known` fields.
pub fn only_fields(value: &Json, known: &[&str]) -> bool {
    matches!(value, Json::Object(fields) if fields.iter().all(|(name, _)| known.contains(&name.as_str())))
}

/// The user behind sudo, who may read status files, or `None` for plain root.
pub fn operator_uid() -> Option<u32> {
    ["SUDO_UID", "VPN4HOUND_UID"].iter().find_map(|name| std::env::var(name).ok()?.parse().ok()).filter(|uid| *uid != 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::{mode, Sandbox};

    #[test]
    fn private_files_are_atomic_and_links_are_not_followed() {
        let sandbox = Sandbox::new();
        let path = sandbox.home().join("deep/a.json");
        write_json(&path, &wsbuilder::obj! { "a" => 1 }).unwrap();
        assert_eq!((mode(&path), mode(path.parent().unwrap())), (0o600, 0o700));
        assert_eq!(int(&read_json(&path).unwrap(), "a", 0), 1);
        assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 1); // no temporary left
        let link = sandbox.home().join("link.json");
        std::os::unix::fs::symlink(&path, &link).unwrap();
        assert!(read_json(&link).is_err() && read_limited(&path, 3).is_err());
        assert_eq!(read_object(&link), Json::object());
    }
}

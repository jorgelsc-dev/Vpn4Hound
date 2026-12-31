//! Copies of the configuration, taken before every change and restorable without the panel. They hold private keys,
//! so only root can read them. The inspection CA and the TLS key log are never copied.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use wsbuilder::crypto::{hex, sha256};
use wsbuilder::{obj, Json};

use crate::files::{create_private_dir, home, lock_dir, num, read_json, read_limited, remove_if_exists, text, token, unix_now, write_json, write_private, MAX_JSON};
use crate::tunnel::config::stamp;
use crate::Res;

pub const FILES: [&str; 8] = ["server.json", "mitm.json", "web.json", "policy.json", "dns.json", "security.json", "analyst.json", "sniffer.json"];
const KEEP: usize = 20;

fn root() -> PathBuf {
    home().join("snapshots")
}

fn is_file(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|info| info.is_file())
}

/// Names of the managed files under `folder`, relative to it.
fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = FILES.into_iter().filter(|name| is_file(&folder.join(name))).map(String::from).collect();
    let peers = folder.join("peers");
    if !peers.is_symlink() {
        let peers = fs::read_dir(peers).into_iter().flatten().flatten().filter(|entry| is_file(&entry.path()));
        let peers = peers.filter_map(|entry| entry.file_name().into_string().ok()).filter(|name| name.ends_with(".json") && !name.starts_with('.'));
        names.extend(peers.map(|name| format!("peers/{name}")));
    }
    names
}

type Contents = BTreeMap<String, Vec<u8>>;

fn contents(folder: &Path) -> Res<Contents> {
    let read = |name: String| match read_limited(&folder.join(&name), MAX_JSON) {
        Ok(content) => Ok((name, content)),
        Err(error) => Err(format!("Cannot read {}: {error}", folder.join(name).display())),
    };
    names(folder).into_iter().map(read).collect()
}

fn hashes(files: &Contents) -> BTreeMap<String, String> {
    files.iter().map(|(name, content)| (name.clone(), hex(&sha256(content)))).collect()
}

/// Hash of the whole set, in the format that earlier versions wrote.
fn digest(hashes: &BTreeMap<String, String>) -> String {
    let entries: Vec<String> = hashes.iter().map(|(name, hash)| format!("{}: \"{hash}\"", Json::from(name.as_str()).dump())).collect();
    hex(&sha256(format!("{{{}}}", entries.join(", ")).as_bytes()))
}

/// Identifies the current configuration without revealing it.
pub fn current_version() -> Option<String> {
    contents(&home()).ok().filter(|files| !files.is_empty()).map(|files| digest(&hashes(&files)))
}

/// Newest first.
pub fn list() -> Vec<Json> {
    let entries = fs::read_dir(root()).into_iter().flatten().flatten().filter(|entry| !entry.file_name().to_string_lossy().starts_with('.'));
    let mut found: Vec<Json> = entries.filter_map(|entry| read_json(&entry.path().join("manifest.json")).ok()).collect();
    found.sort_by(|a, b| num(b, "created").total_cmp(&num(a, "created")));
    found
}

/// Copies the configuration unless the newest snapshot is already equal. Returns the id that holds it, or `None`
/// when there is no configuration yet.
pub fn take(reason: &str, author: &str) -> Res<Option<String>> {
    let files = contents(&home())?;
    if files.is_empty() {
        return Ok(None);
    }
    let hashes = hashes(&files);
    let hash = digest(&hashes);
    if let Some(newest) = list().first().filter(|newest| text(newest, "hash") == hash) {
        return Ok(Some(text(newest, "id").into()));
    }
    let now = unix_now();
    let id = format!("{}-{}-{}", stamp(now), token(3), &hash[..8]);
    let folder = root().join(format!(".{id}"));
    let explain = |e: std::io::Error| format!("Cannot save a snapshot, so nothing was changed: {e}");
    let copy = || {
        create_private_dir(&folder.join("peers")).map_err(explain)?;
        for (name, content) in &files {
            write_private(&folder.join(name), content).map_err(explain)?;
        }
        let list = Json::Object(hashes.into_iter().map(|(name, hash)| (name, hash.into())).collect());
        let manifest = obj! {
            "id" => id.as_str(), "created" => now, "author" => author, "reason" => reason.chars().take(200).collect::<String>(),
            "files" => list, "hash" => hash.as_str(),
        };
        write_json(&folder.join("manifest.json"), &manifest)?;
        fs::rename(&folder, root().join(&id)).map_err(explain) // a crash before this leaves only a hidden directory
    };
    copy().inspect_err(|_| drop(fs::remove_dir_all(&folder)))?;
    for old in list().iter().skip(KEEP) {
        if let Ok(folder) = folder_of(text(old, "id")) {
            let _ = fs::remove_dir_all(folder);
        }
    }
    Ok(Some(id))
}

fn folder_of(id: &str) -> Res<PathBuf> {
    let valid = !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
    let folder = root().join(id);
    if !valid || folder.is_symlink() || !is_file(&folder.join("manifest.json")) {
        return Err(format!("Unknown snapshot {id:?}."));
    }
    Ok(folder)
}

/// Contents of a snapshot in which no file is missing, added or altered.
fn load(id: &str) -> Res<Contents> {
    let folder = folder_of(id)?;
    let manifest = read_json(&folder.join("manifest.json"))?;
    let files = contents(&folder)?;
    let found = hashes(&files);
    let Some(Json::Object(listed)) = manifest.get("files") else { return Err("The snapshot has an invalid manifest.".into()) };
    let listed: BTreeMap<String, String> = listed.iter().map(|(name, hash)| (name.clone(), hash.as_str().unwrap_or("").into())).collect();
    if listed != found || digest(&found) != text(&manifest, "hash") {
        return Err(format!("Snapshot {id} was altered: its files do not match its manifest."));
    }
    Ok(files)
}

/// Checks a snapshot and returns its manifest.
pub fn verify(id: &str) -> Res<Json> {
    load(id)?;
    read_json(&folder_of(id)?.join("manifest.json"))
}

/// Puts `name` back as it was in `files`, or removes it if it did not exist.
fn put(files: &Contents, name: &str) -> Res<()> {
    let target = home().join(name);
    if target.is_symlink() || target.parent().is_some_and(Path::is_symlink) {
        return Err(format!("{} is a symbolic link; refusing to restore over it.", target.display()));
    }
    match files.get(name) {
        Some(content) => write_private(&target, content),
        None => remove_if_exists(&target),
    }
    .map_err(|e| format!("Cannot restore {}: {e}", target.display()))
}

/// Goes back to a snapshot. The current state is copied first, so this can be undone too. Profiles created later
/// are removed: the restored `server.json` does not know them.
pub fn restore(id: &str, author: &str) -> Res<Json> {
    let files = load(id)?;
    let _lock = lock_dir(&home())?;
    take(&format!("before restoring {id}"), author)?;
    let mut all: BTreeSet<String> = names(&home()).into_iter().collect();
    all.extend(files.keys().cloned());
    for name in &all {
        put(&files, name)?;
    }
    Ok(obj! { "ok" => true, "restored" => id, "message" => "Configuration restored. Restart VPN, MITM and the panel to apply it." })
}

/// Rolls back one file and leaves the others as they are now.
pub fn restore_file(id: &str, name: &str, author: &str) -> Res<()> {
    if !FILES.contains(&name) {
        return Err(format!("{name:?} cannot be restored on its own."));
    }
    let files = load(id)?;
    let _lock = lock_dir(&home())?;
    take(&format!("before restoring {name} from {id}"), author)?;
    put(&files, name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::{mode, Sandbox};
    use crate::tunnel::config::{add_peer, init_server, Init};

    #[test]
    fn a_snapshot_brings_everything_back() {
        let sandbox = Sandbox::new();
        assert_eq!((take("nothing", "cli").unwrap(), current_version()), (None, None));
        init_server(&Init::default()).unwrap();
        add_peer("phone", "vpn.example.com:1").unwrap();
        let id = take("first", "cli").unwrap().unwrap();
        assert_eq!(take("again", "cli").unwrap(), Some(id.clone()), "equal content is not copied twice");
        let (before, folder) = (contents(&home()).unwrap(), root().join(&id));
        assert_eq!((mode(&folder), mode(&folder.join("peers/phone.json"))), (0o700, 0o600));

        add_peer("later", "vpn.example.com:1").unwrap();
        fs::remove_file(home().join("peers/phone.json")).unwrap();
        fs::write(sandbox.home().join("dns.json"), "{}").unwrap();
        restore(&id, "cli").unwrap();
        assert_eq!(contents(&home()).unwrap(), before);
        assert_eq!(list().len(), 2, "the state before restoring was kept");
        assert_eq!(text(&list()[0], "reason"), format!("before restoring {id}"));
    }

    #[test]
    fn one_file_goes_back_alone() {
        let _sandbox = Sandbox::new();
        fs::write(home().join("web.json"), "1").unwrap();
        let id = take("x", "cli").unwrap().unwrap();
        fs::write(home().join("web.json"), "2").unwrap();
        fs::write(home().join("dns.json"), "3").unwrap();
        restore_file(&id, "dns.json", "watchdog").unwrap();
        assert!(!home().join("dns.json").exists());
        assert_eq!(fs::read(home().join("web.json")).unwrap(), b"2");
        assert!(restore_file(&id, "../x", "cli").is_err());
    }

    #[test]
    fn altered_snapshots_and_links_are_refused() {
        let _sandbox = Sandbox::new();
        fs::write(home().join("web.json"), "1").unwrap();
        let id = take("x", "cli").unwrap().unwrap();
        assert!(verify(&id).is_ok());
        for bad in ["", "..", "a/b", ".hidden", "missing"] {
            assert!(verify(bad).is_err(), "{bad}");
        }
        fs::remove_file(home().join("web.json")).unwrap();
        std::os::unix::fs::symlink("/dev/null", home().join("web.json")).unwrap();
        assert!(restore(&id, "cli").unwrap_err().contains("symbolic link"));
        fs::write(root().join(&id).join("peers/extra.json"), "{}").unwrap();
        assert!(verify(&id).unwrap_err().contains("altered"));
    }

    #[test]
    fn old_snapshots_are_dropped_and_older_formats_verify() {
        let _sandbox = Sandbox::new();
        for turn in 0..KEEP + 3 {
            fs::write(home().join("web.json"), turn.to_string()).unwrap();
            take("x", "cli").unwrap();
        }
        assert_eq!(list().len(), KEEP);
        // sha256 of Python's json.dumps({"dns.json": "aa", "peers/a.json": "bb"}, sort_keys=True)
        let hashes = [("dns.json", "aa"), ("peers/a.json", "bb")].map(|(name, hash)| (name.to_string(), hash.to_string())).into();
        assert_eq!(digest(&hashes), PYTHON);
    }
    const PYTHON: &str = "43426530e98a814812531d0145083835adc25a0a89b2721b325831f77b522c2e";
}

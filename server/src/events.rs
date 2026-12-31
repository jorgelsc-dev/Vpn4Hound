//! Bounded operational log: one private NDJSON file per component, rotated by size. Callers pass only short
//! scalar facts; addresses of sites, headers, credentials and error texts never enter it.

use std::fs;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use wsbuilder::timeutil::iso_utc;
use wsbuilder::{obj, Json};

use crate::files::{create_private_dir, home, text, unix_now};
use crate::Res;

pub const COMPONENTS: [&str; 5] = ["web", "vpn", "capture", "mitm", "security"];
const MAX_BYTES: u64 = 1024 * 1024;
const BACKUPS: usize = 3;
const TAIL: u64 = 262_144;

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub enum Level {
    Info,
    Warning,
    Error,
}

impl Level {
    fn name(self) -> &'static str {
        ["INFO", "WARNING", "ERROR"][self as usize]
    }

    fn parse(name: &str) -> Option<Level> {
        [Level::Info, Level::Warning, Level::Error].into_iter().find(|level| level.name() == name)
    }
}

pub fn logs_dir() -> PathBuf {
    home().join("logs")
}

fn numbered(path: &Path, index: usize) -> PathBuf {
    PathBuf::from(format!("{}.{index}", path.display()))
}

/// Appends one line to a private file, keeping `BACKUPS` older files of `MAX_BYTES`.
pub fn append(path: &Path, line: &str) -> io::Result<()> {
    static LOCK: Mutex<()> = Mutex::new(());
    let _guard = LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    create_private_dir(path.parent().unwrap_or(Path::new("/")))?;
    if fs::symlink_metadata(path).is_ok_and(|info| info.len() > MAX_BYTES) {
        for index in (1..BACKUPS).rev() {
            let _ = fs::rename(numbered(path, index), numbered(path, index + 1));
        }
        fs::rename(path, numbered(path, 1))?;
    }
    let mut file = fs::OpenOptions::new().append(true).create(true).mode(0o600).custom_flags(libc::O_NOFOLLOW).open(path)?;
    file.write_all(format!("{line}\n").as_bytes())
}

/// The last `limit` bytes of a file as text.
pub fn tail(path: &Path, limit: u64) -> io::Result<String> {
    let mut file = fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW).open(path)?;
    let size = file.metadata()?.len();
    file.seek(SeekFrom::Start(size.saturating_sub(limit)))?;
    let mut raw = Vec::new();
    file.take(limit).read_to_end(&mut raw)?;
    Ok(String::from_utf8_lossy(&raw).into_owned())
}

fn is_plain(value: &Json) -> bool {
    match value {
        Json::Str(text) => text.len() <= 100 && text.chars().all(|c| c.is_ascii_alphanumeric() || " _./:;()+,=-".contains(c)),
        Json::Array(_) | Json::Object(_) => false,
        _ => true,
    }
}

/// Records an event. Values that are not short plain scalars are left out.
pub fn emit(component: &str, level: Level, event: &str, fields: Json) {
    let mut row = obj! {
        "time" => iso_utc(unix_now()), "pid" => i64::from(std::process::id()), "component" => component,
        "level" => level.name(), "event" => event,
    };
    if let Json::Object(fields) = fields {
        for (name, value) in fields.into_iter().filter(|(_, value)| is_plain(value)) {
            row.set(&name, value);
        }
    }
    // Diagnostics never interrupt packet forwarding.
    if let Err(error) = append(&logs_dir().join(format!("{component}.ndjson")), &row.dump()) {
        eprintln!("Cannot record a {component} event: {error}");
    }
}

/// The latest events, oldest first.
pub fn recent(component: &str, limit: usize, level: &str) -> Res<Json> {
    let least = Level::parse(level).filter(|_| (1..=500).contains(&limit) && (component == "all" || COMPONENTS.contains(&component)));
    let least = least.ok_or("Use component all/web/vpn/capture/mitm/security, level INFO/WARNING/ERROR and limit 1-500.")?;
    let mut rows = Vec::new();
    for name in COMPONENTS.into_iter().filter(|name| component == "all" || *name == component) {
        let path = logs_dir().join(format!("{name}.ndjson"));
        for path in [numbered(&path, 1), path] {
            let Ok(text) = tail(&path, TAIL) else { continue };
            // The first line may be cut; it then does not parse.
            rows.extend(text.lines().filter_map(|line| Json::parse(line).ok()).filter(|row| {
                Level::parse(crate::files::text(row, "level")).is_some_and(|level| level >= least)
            }));
        }
    }
    rows.sort_by(|a, b| text(a, "time").cmp(text(b, "time")));
    let rows = rows.split_off(rows.len().saturating_sub(limit));
    Ok(obj! {
        "rows" => rows, "rotation" => obj! { "bytesPerFile" => MAX_BYTES as i64, "backups" => BACKUPS as i64 },
        "directory" => logs_dir().to_string_lossy().into_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::items;
    use crate::testkit::{mode, Sandbox};

    #[test]
    fn events_are_private_filtered_and_bounded() {
        let _sandbox = Sandbox::new();
        emit("vpn", Level::Info, "service.started", obj! { "port" => 1, "secret" => "a\nb", "list" => Json::array() });
        emit("web", Level::Error, "request.failed", obj! { "status" => 500 });
        let path = logs_dir().join("vpn.ndjson");
        assert_eq!(mode(&path), 0o600);
        let line = fs::read_to_string(&path).unwrap();
        assert!(line.contains("\"port\":1") && !line.contains("secret") && !line.contains("list"));
        assert_eq!(items(&recent("all", 10, "INFO").unwrap(), "rows").len(), 2);
        assert_eq!(items(&recent("all", 1, "INFO").unwrap(), "rows").len(), 1);
        assert_eq!(items(&recent("all", 10, "ERROR").unwrap(), "rows").len(), 1);
        assert_eq!(items(&recent("mitm", 10, "INFO").unwrap(), "rows").len(), 0);
        assert!(recent("other", 10, "INFO").is_err() && recent("all", 0, "INFO").is_err() && recent("all", 1, "x").is_err());
        for _ in 0..5 {
            fs::write(&path, vec![b'\n'; MAX_BYTES as usize + 1]).unwrap();
            emit("vpn", Level::Info, "tick", Json::object());
        }
        assert!(numbered(&path, 3).exists() && !numbered(&path, 4).exists());
        assert!(fs::metadata(&path).unwrap().len() < 1000);
    }
}

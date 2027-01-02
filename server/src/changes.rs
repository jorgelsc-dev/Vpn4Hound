//! Supervised changes of the policy and DNS files: validate and stage, activate by hand, watch for 30 seconds, and
//! roll back on failure. The watchdog is its own process, so a change that breaks the panel is undone as well.

use std::fs;
use std::net::{TcpStream, ToSocketAddrs, UdpSocket};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Duration;

use wsbuilder::client::HttpClient;
use wsbuilder::crypto::{hex, sha256};
use wsbuilder::http::Headers;
use wsbuilder::{obj, Json};

use crate::events::{append, emit, logs_dir, tail, Level};
use crate::files::{flag, home, items, num, only_fields, read_json, read_object, remove_if_exists, text, unix_now, write_json};
use crate::policy::Policy;
use crate::tunnel::config::{self, split_listen, stamp};
use crate::tunnel::dns::{encode_name, Zone};
use crate::tunnel::network;
use crate::tunnel::server::live_status;
use crate::{snapshots, Res};

/// Seconds a change is watched.
pub const WINDOW: f64 = 30.0;
const CHECK_EVERY: Duration = Duration::from_secs(2);

fn staged_dir() -> PathBuf {
    home().join("staged")
}

fn window_path() -> PathBuf {
    home().join("change-window.json")
}

fn log_path() -> PathBuf {
    logs_dir().join("changes.ndjson")
}

fn validate(file: &str, document: &Json) -> Res<()> {
    match file {
        "policy.json" => Policy::compile(document).map(drop),
        "dns.json" => Zone::compile(document).map(drop),
        "security.json" => crate::security::Config::compile(document).map(drop),
        "sniffer.json" => crate::sniffer::Config::compile(document).map(drop),
        _ => Err("Staged changes cover policy.json, dns.json, security.json and sniffer.json.".into()),
    }
}

/// Adds to the history: who, why, which hash and the result, never the document itself.
fn record(event: &str, change: &Json, more: Json) {
    let mut entry = obj! { "time" => unix_now(), "event" => event };
    for name in ["id", "file", "sha256", "author", "reason", "snapshot"] {
        if let Some(value) = change.get(name) {
            entry.set(name, value.clone());
        }
    }
    if let Json::Object(more) = more {
        for (name, value) in more {
            entry.set(&name, value);
        }
    }
    if let Err(error) = append(&log_path(), &entry.dump()) {
        eprintln!("The change history was not written: {error}");
    }
}

/// The latest entries, oldest first.
pub fn history(limit: usize) -> Vec<Json> {
    let text = tail(&log_path(), 1 << 20).unwrap_or_default();
    let mut rows: Vec<Json> = text.lines().filter_map(|line| Json::parse(line).ok()).collect();
    rows.split_off(rows.len().saturating_sub(limit))
}

fn without_document(staged: Json) -> Json {
    let Json::Object(fields) = staged else { return staged };
    Json::Object(fields.into_iter().filter(|(name, _)| name != "document").collect())
}

fn short(text: &str, most: usize) -> String {
    text.chars().take(most).collect()
}

fn hash(document: &Json) -> String {
    hex(&sha256(document.dump().as_bytes()))
}

/// Validates and stores a change without applying it.
pub fn prepare(file: &str, document: &Json, author: &str, reason: &str) -> Res<Json> {
    validate(file, document)?;
    let (now, sha256) = (unix_now(), hash(document));
    let id = format!("{}-{}", stamp(now), &sha256[..8]);
    let staged = obj! {
        "id" => id.as_str(), "file" => file, "document" => document.clone(), "sha256" => sha256, "author" => short(author, 64),
        "reason" => short(reason, 200), "created" => now,
    };
    write_json(&staged_dir().join(format!("{id}.json")), &staged)?;
    record("prepared", &staged, Json::object());
    Ok(without_document(staged))
}

/// Newest first, without the documents.
pub fn staged() -> Vec<Json> {
    let entries = fs::read_dir(staged_dir()).into_iter().flatten().flatten().map(|entry| entry.path());
    let mut found: Vec<Json> = entries.filter(|path| path.extension().is_some_and(|end| end == "json")).filter_map(|path| read_json(&path).ok()).collect();
    found.sort_by(|a, b| num(b, "created").total_cmp(&num(a, "created")));
    found.into_iter().map(without_document).collect()
}

/// The rules in a staged change, if it is of rules.
pub fn staged_policy(id: &str) -> Option<Json> {
    let staged = read_json(&staged_path(id).ok()?).ok()?;
    staged.get("document").filter(|_| text(&staged, "file") == "policy.json").cloned()
}

fn staged_path(id: &str) -> Res<PathBuf> {
    let valid = !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
    Some(staged_dir().join(format!("{id}.json"))).filter(|path| valid && path.is_file()).ok_or_else(|| "Unknown staged change.".into())
}

// ------------------------------------------------------------------- Health

/// The optional `watchdog.json`: `{"tcp": ["host:port"], "https": ["https://host/path"]}`.
fn targets() -> Res<(Vec<String>, Vec<String>)> {
    let path = home().join("watchdog.json");
    let saved = if path.exists() { read_json(&path)? } else { Json::object() };
    let list = |name: &str, valid: &dyn Fn(&str) -> bool| {
        items(&saved, name).iter().map(|item| item.as_str().filter(|text| valid(text)).map(String::from)).collect::<Option<Vec<_>>>()
    };
    let tcp = list("tcp", &|text| split_listen(text).is_some());
    let https = list("https", &|text| text.starts_with("https://"));
    match (tcp, https) {
        (Some(tcp), Some(https)) if only_fields(&saved, &["tcp", "https"]) && tcp.len() + https.len() <= 8 => Ok((tcp, https)),
        _ => Err("watchdog.json accepts \"tcp\" (host:port) and \"https\" (https:// URLs), at most 8 in total.".into()),
    }
}

fn dns_answers(suffix: &str) -> Option<()> {
    let server = config::load().ok()?;
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.set_read_timeout(Some(Duration::from_secs(2))).ok()?;
    let query = [&b"\x77\x77\x01\x00\x00\x01\0\0\0\0\0\0"[..], &encode_name(suffix), &[0, 6, 0, 1]].concat();
    socket.send_to(&query, (text(&server, "server_ip"), 53)).ok()?;
    let mut answer = [0u8; 512];
    let size = socket.recv(&mut answer).ok()?;
    (size > 12 && answer.starts_with(b"\x77\x77")).then_some(())
}

fn tcp_opens(target: &str) -> Option<()> {
    let address = split_listen(target)?.to_socket_addrs().ok()?.next()?;
    TcpStream::connect_timeout(&address, Duration::from_secs(3)).ok().map(drop)
}

fn https_answers(url: &str) -> Option<()> {
    let at = url["https://".len()..].find('/').map_or(url.len(), |at| at + "https://".len());
    let path = if at == url.len() { "/" } else { &url[at..] };
    let answer = HttpClient::new(&url[..at]).ok()?.request("HEAD", path, &Headers::new(), b"", Duration::from_secs(5)).ok()?;
    (answer.status < 500).then_some(())
}

/// Names of the probes that pass now. They run inside the server network, so they test the path of the clients.
fn passing(status: &Json) -> Res<Vec<String>> {
    let (tcp, https) = targets()?;
    let dns = status.get("dns").filter(|dns| flag(dns, "enabled")).map(|dns| text(dns, "suffix").to_string());
    let run = || {
        let mut passed = Vec::new();
        let mut note = |name: String, result: Option<()>| passed.extend(result.map(|()| name));
        if let Some(suffix) = dns {
            note("dns".into(), dns_answers(if suffix.is_empty() { "vpn4hound.internal" } else { &suffix }));
        }
        tcp.iter().for_each(|target| note(format!("tcp {target}"), tcp_opens(target)));
        https.iter().for_each(|url| note(url.clone(), https_answers(url)));
        Ok(passed)
    };
    match text(status, "network_namespace") {
        "" => run(),
        namespace => network::inside(namespace, run),
    }
}

fn panel_answers(port: i64) -> bool {
    u16::try_from(port).is_ok_and(|port| port > 0 && TcpStream::connect_timeout(&([127, 0, 0, 1], port).into(), Duration::from_secs(1)).is_ok())
}

fn has_error(status: &Json, part: &str) -> bool {
    status.get(part).is_some_and(|part| !text(part, "error").is_empty())
}

/// What works before the change: only a regression against this counts as a failure.
fn baseline(panel_port: i64) -> Res<Json> {
    let status = live_status();
    let is_running = status.is_some();
    let status = status.unwrap_or_else(Json::object);
    Ok(obj! {
        "serverFresh" => is_running, "policyError" => has_error(&status, "policy"), "dnsError" => has_error(&status, "dns"),
        "panelPort" => if panel_answers(panel_port) { panel_port } else { 0 },
        "probes" => Json::Array(passing(&status)?.into_iter().map(Json::from).collect()),
    })
}

/// The first thing that worked in `baseline` and does not any more.
fn failure(baseline: &Json) -> Option<String> {
    let status = live_status();
    if flag(baseline, "serverFresh") && status.is_none() {
        return Some("the VPN server stopped publishing its status".into());
    }
    let status = status.unwrap_or_else(Json::object);
    for (known, part) in [("policyError", "policy"), ("dnsError", "dns")] {
        if !flag(baseline, known) && has_error(&status, part) {
            return Some(format!("the running server rejected the {part} file"));
        }
    }
    let port = num(baseline, "panelPort") as i64;
    if port != 0 && !panel_answers(port) {
        return Some("the panel stopped answering".into());
    }
    let probes: Vec<&str> = items(baseline, "probes").iter().filter_map(Json::as_str).collect();
    if probes.is_empty() {
        return None;
    }
    match passing(&status) {
        Err(error) => Some(error),
        Ok(passed) => {
            let failed: Vec<&str> = probes.into_iter().filter(|name| !passed.iter().any(|passed| passed == name)).collect();
            (!failed.is_empty()).then(|| format!("probe failed: {}", failed.join(", ")))
        }
    }
}

// --------------------------------------------------------------- Activation

pub fn window() -> Option<Json> {
    read_json(&window_path()).ok()
}

/// Applies a staged change and starts watching it.
pub fn activate(id: &str, author: &str, panel_port: i64) -> Res<Json> {
    if window().is_some_and(|window| text(&window, "state") == "validating" && unix_now() < num(&window, "deadline") + 30.0) {
        return Err("Another change is still being watched; wait for its result.".into());
    }
    let path = staged_path(id)?;
    let staged = read_json(&path)?;
    let (file, document) = (text(&staged, "file"), staged.get("document").unwrap_or(&Json::Null));
    if hash(document) != text(&staged, "sha256") {
        return Err("The staged change was altered after it was prepared.".into());
    }
    validate(file, document)?;
    let snapshot = snapshots::take(&format!("before activating {id}"), author)?.ok_or("There is no configuration to protect yet.")?;
    let now = unix_now();
    let mut window = obj! {
        "id" => id, "file" => file, "sha256" => text(&staged, "sha256"), "author" => short(author, 64), "reason" => text(&staged, "reason"),
        "snapshot" => snapshot, "started" => now, "deadline" => now + WINDOW, "state" => "validating",
    };
    window.set("baseline", baseline(panel_port)?);
    write_json(&window_path(), &window)?;
    // The watchdog goes first: if it cannot start, nothing has changed yet.
    launch_watchdog().inspect_err(|_| drop(remove_if_exists(&window_path())))?;
    write_json(&home().join(file), document)?;
    let _ = remove_if_exists(&path);
    record("activated", &window, obj! { "version" => snapshots::current_version() });
    Ok(obj! {
        "ok" => true, "window" => WINDOW, "snapshot" => text(&window, "snapshot"),
        "message" => format!("Activated. It is watched for {WINDOW} s and rolled back if something fails."),
    })
}

fn launch_watchdog() -> Res<()> {
    let program = std::env::current_exe().map_err(|e| format!("Cannot start the watchdog: {e}"))?;
    let mut command = Command::new(program);
    // Its own process group, so stopping the panel from the terminal does not stop it.
    command.arg("watchdog").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).process_group(0);
    let mut child = command.spawn().map_err(|e| format!("Cannot start the watchdog: {e}"))?;
    std::thread::spawn(move || child.wait());
    Ok(())
}

/// Body of the watchdog process. Returns the finished window, if there was one to watch.
pub fn watch() -> Res<Option<Json>> {
    watch_with(CHECK_EVERY, failure)
}

fn watch_with(every: Duration, failure: impl Fn(&Json) -> Option<String>) -> Res<Option<Json>> {
    let Some(mut window) = window().filter(|window| text(window, "state") == "validating") else { return Ok(None) };
    let baseline = window.get("baseline").cloned().unwrap_or_else(Json::object);
    let mut failed = None;
    while failed.is_none() && unix_now() < num(&window, "deadline") {
        std::thread::sleep(every);
        failed = failure(&baseline);
    }
    let result = match &failed {
        Some(reason) => {
            // Only the changed file goes back; other settings saved meanwhile stay.
            snapshots::restore_file(text(&window, "snapshot"), text(&window, "file"), "watchdog")?;
            emit("web", Level::Error, "change.rolled_back", Json::object());
            window.set("state", "rolled_back").set("reason_failed", reason.as_str());
            ("rolled_back", reason.as_str())
        }
        None => {
            window.set("state", "passed");
            ("passed", "healthy")
        }
    };
    window.set("finished", unix_now());
    write_json(&window_path(), &window)?;
    record(result.0, &window, obj! { "result" => result.1, "version" => snapshots::current_version() });
    Ok(Some(window))
}

/// Writes an already validated document without watching it.
pub fn replace(file: &str, document: &Json) -> Res<()> {
    write_json(&home().join(file), document)
}

/// The document in use, or `fallback` when the file does not exist yet.
pub fn document(file: &str, fallback: Json) -> Json {
    if home().join(file).exists() { read_object(&home().join(file)) } else { fallback }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::Sandbox;

    fn open_window() -> Json {
        write_json(&home().join("dns.json"), &obj! { "enabled" => false }).unwrap();
        let staged = prepare("dns.json", &obj! { "enabled" => true }, "me", "try it").unwrap();
        let snapshot = snapshots::take("x", "me").unwrap().unwrap();
        let window = obj! {
            "id" => text(&staged, "id"), "file" => "dns.json", "snapshot" => snapshot, "deadline" => unix_now() + 0.2, "state" => "validating",
            "baseline" => obj! { "mark" => 1 },
        };
        write_json(&window_path(), &window).unwrap();
        write_json(&home().join("dns.json"), &obj! { "enabled" => true }).unwrap();
        write_json(&home().join("web.json"), &obj! { "port" => 1 }).unwrap();
        window
    }

    #[test]
    fn only_valid_documents_are_staged() {
        let _sandbox = Sandbox::new();
        assert!(prepare("dns.json", &obj! { "nonsense" => 1 }, "me", "").is_err());
        assert!(prepare("server.json", &Json::object(), "me", "").is_err());
        let first = prepare("policy.json", &obj! { "default" => "allow", "rules" => Json::array() }, "me", "why").unwrap();
        assert!(first.get("document").is_none() && staged()[0].get("document").is_none());
        assert_eq!((text(&staged()[0], "id"), text(&history(10)[0], "event")), (text(&first, "id"), "prepared"));
        assert!(!home().join("policy.json").exists());
        for bad in ["", "../server", "missing"] {
            assert!(activate(bad, "me", 0).is_err(), "{bad}");
        }
        let path = staged_path(text(&first, "id")).unwrap();
        let mut altered = read_json(&path).unwrap();
        altered.set("document", obj! { "default" => "drop", "rules" => Json::array() });
        write_json(&path, &altered).unwrap();
        assert!(activate(text(&first, "id"), "me", 0).unwrap_err().contains("altered"));
    }

    #[test]
    fn a_failure_rolls_back_only_the_changed_file() {
        let _sandbox = Sandbox::new();
        open_window();
        let done = watch_with(Duration::from_millis(1), |baseline| (num(baseline, "mark") == 1.0).then(|| "broken".into())).unwrap().unwrap();
        assert_eq!((text(&done, "state"), text(&done, "reason_failed")), ("rolled_back", "broken"));
        assert!(!flag(&read_object(&home().join("dns.json")), "enabled") && home().join("web.json").exists());
        assert_eq!(text(history(1).last().unwrap(), "event"), "rolled_back");
        assert!(watch().unwrap().is_none(), "a finished window is not watched again");
    }

    #[test]
    fn a_healthy_change_stays() {
        let _sandbox = Sandbox::new();
        open_window();
        let done = watch_with(Duration::from_millis(50), |_| None).unwrap().unwrap();
        assert_eq!(text(&done, "state"), "passed");
        assert!(flag(&read_object(&home().join("dns.json")), "enabled"));
    }

    #[test]
    fn only_regressions_count() {
        let _sandbox = Sandbox::new();
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = i64::from(listener.local_addr().unwrap().port());
        write_json(&home().join("watchdog.json"), &obj! { "tcp" => vec![Json::from(format!("127.0.0.1:{port}")), Json::from("127.0.0.1:1")] }).unwrap();
        let before = baseline(port).unwrap();
        assert_eq!(items(&before, "probes").len(), 1, "a probe that never worked is not watched");
        assert_eq!(failure(&before), None);
        drop(listener);
        assert!(failure(&before).unwrap().contains("panel"));
        write_json(&home().join("watchdog.json"), &obj! { "https" => vec![Json::from("http://x/")] }).unwrap();
        assert!(baseline(0).is_err());
    }
}

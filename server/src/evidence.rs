//! Sealed captures. The server keeps a bounded ring of recent tunnel packets; a request seals 30 s before and
//! 60 s after it into `<id>.pcap` with a manifest that holds its SHA-256. Reading back never opens a socket.

use std::collections::{HashMap, VecDeque};
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use wsbuilder::crypto::{hex, sha256};
use wsbuilder::timeutil::iso_utc;
use wsbuilder::{obj, Json};

use crate::capture::dissect::Dissector;
use crate::events::{emit, Level};
use crate::files::{self, create_private, create_private_dir, data_dir, int, num, read_json, read_object, run_dir, text, unix_now};
use crate::packet::{self, TCP};
use crate::tunnel::config;
use crate::Res;

const BEFORE: f64 = 30.0;
const AFTER: f64 = 60.0;
/// About 11 MiB at the default MTU. An overflow inside the window is reported as truncation.
const RING: usize = 8192;
const SNAPLEN: u32 = 65535;
const RAW_IP: u32 = 101;
pub const KEEP: usize = 50;
pub const QUOTA: i64 = 512 * 1024 * 1024;
/// The last fifth of the storage is kept for captures of an admin.
const SHARE: f64 = 0.8;
const ACTOR_INTERVAL: Duration = Duration::from_secs(600);

/// When a packet crossed the tunnel, and the packet.
pub type Frame = (f64, Arc<[u8]>);

fn directory() -> PathBuf {
    data_dir().join("evidence")
}

fn request_path() -> PathBuf {
    run_dir().join("evidence-request.json")
}

fn words(out: &mut Vec<u8>, values: &[u32]) {
    values.iter().for_each(|value| out.extend(value.to_le_bytes()));
}

/// Classic libpcap with microsecond timestamps.
fn pcap(frames: &[Frame]) -> Vec<u8> {
    let mut out = Vec::new();
    words(&mut out, &[0xa1b2_c3d4, 2 | 4 << 16, 0, 0, SNAPLEN, RAW_IP]);
    for (time, data) in frames {
        let micros = (time * 1e6) as u64;
        words(&mut out, &[(micros / 1_000_000) as u32, (micros % 1_000_000) as u32, data.len() as u32, data.len() as u32]);
        out.extend_from_slice(data);
    }
    out
}

fn pcapng(frames: &[Frame]) -> Vec<u8> {
    let mut out = Vec::new();
    words(&mut out, &[0x0a0d_0d0a, 28, 0x1a2b_3c4d, 1, u32::MAX, u32::MAX, 28]);
    words(&mut out, &[1, 20, RAW_IP, SNAPLEN, 20]);
    for (time, data) in frames {
        let micros = (time * 1e6) as u64;
        let size = 32 + data.len().next_multiple_of(4) as u32;
        words(&mut out, &[6, size, 0, (micros >> 32) as u32, micros as u32, data.len() as u32, data.len() as u32]);
        out.extend_from_slice(data);
        out.resize(out.len().next_multiple_of(4), 0);
        words(&mut out, &[size]);
    }
    out
}

fn word(data: &[u8], at: usize) -> Option<usize> {
    Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?) as usize)
}

/// Times and packets of a sealed file, or `None` when it is malformed.
fn parse<'a>(data: &'a [u8], format: &str) -> Option<Vec<(f64, &'a [u8])>> {
    let (mut at, mut packets) = (0, Vec::new());
    if format == "pcapng" {
        while at < data.len() {
            let size = word(data, at + 4)?;
            if size < 12 || size % 4 != 0 || word(data, at + size - 4)? != size {
                return None;
            }
            if word(data, at)? == 6 {
                let time = ((word(data, at + 12)? as u64) << 32 | word(data, at + 16)? as u64) as f64 / 1e6;
                let length = word(data, at + 20).filter(|length| length + 32 <= size)?;
                packets.push((time, &data[at + 28..at + 28 + length]));
            }
            at += size;
        }
        return (word(data, 0)? == 0x0a0d_0d0a).then_some(packets);
    }
    at = 24;
    while at < data.len() {
        let length = word(data, at + 8)?;
        packets.push((word(data, at)? as f64 + word(data, at + 4)? as f64 / 1e6, data.get(at + 16..at + 16 + length)?));
        at += 16 + length;
    }
    (word(data, 0)? == 0xa1b2_c3d4).then_some(packets)
}

/// Applies the peer and flow filters and the redaction of a request.
fn select(frames: Vec<Frame>, request: &Json) -> Vec<Frame> {
    let flow = request.get("flow").cloned().unwrap_or(Json::Null);
    let peers = [text(request, "peer_ip"), text(request, "peer_ip6")];
    let wants = |data: &[u8]| {
        let Some(info) = packet::parse(data) else { return peers[0].is_empty() && !flow.truthy() };
        let (src, dst) = (info.src.to_string(), info.dst.to_string());
        let own = |ip: &str| peers.contains(&ip);
        let port = int(&flow, "port", 0);
        (peers[0].is_empty() || own(&src) || own(&dst))
            && (text(&flow, "src").is_empty() || text(&flow, "src") == src)
            && (text(&flow, "dst").is_empty() || text(&flow, "dst") == dst)
            && int(&flow, "proto", info.protocol.into()) == i64::from(info.protocol)
            && (port == 0 || packet::ports(data, &info).is_some_and(|(a, b)| port == a.into() || port == b.into()))
    };
    let redact = text(request, "redaction") == "payload";
    let mut selected: Vec<Frame> = frames.into_iter().filter(|(_, data)| wants(data)).collect();
    if redact {
        for (_, data) in &mut selected {
            let Some(info) = packet::parse(data) else { continue };
            // Later fragments have no transport header: everything after the IP header is payload.
            let start = match info.transport {
                Some(at) if info.protocol == TCP => at + data.get(at + 12).map_or(20, |byte| usize::from(byte >> 4) * 4).max(20),
                Some(at) => at + 8,
                None if data[0] >> 4 == 4 => usize::from(data[0] & 0x0f) * 4,
                None => 40,
            };
            let mut clean = data.to_vec();
            clean.iter_mut().skip(start).for_each(|byte| *byte = 0);
            *data = clean.into();
        }
    }
    selected
}

/// Lives in the server loop: one append per packet; sealing runs in a thread.
#[derive(Default)]
pub struct Recorder {
    ring: VecDeque<Frame>,
    /// Time of the newest packet that fell out of the ring.
    lost: f64,
    pending: Option<(f64, Json)>,
    sealing: Option<JoinHandle<()>>,
}

impl Recorder {
    pub fn add(&mut self, frame: Frame) {
        if self.ring.len() == RING {
            self.lost = self.ring.pop_front().map_or(0.0, |(time, _)| time);
        }
        self.ring.push_back(frame);
    }

    /// Takes a waiting request and seals the one whose window has ended.
    pub fn tick(&mut self, now: f64) {
        let path = request_path();
        if self.pending.is_none() && path.exists() {
            let request = read_object(&path);
            let _ = files::remove_if_exists(&path);
            let when = num(&request, "time");
            if (now - 30.0..=now + 1.0).contains(&when) {
                self.pending = Some((when, request));
            }
        }
        let due = self.pending.as_ref().is_some_and(|(when, _)| now >= when + AFTER);
        if !due || self.sealing.as_ref().is_some_and(|thread| !thread.is_finished()) {
            return;
        }
        let Some((when, request)) = self.pending.take() else { return };
        let window = when - BEFORE..=when + AFTER;
        let frames: Vec<Frame> = self.ring.iter().filter(|(time, _)| window.contains(time)).cloned().collect();
        let truncated = self.lost >= when - BEFORE;
        self.sealing = std::thread::Builder::new()
            .name("evidence".into())
            .spawn(move || match seal(frames, when, &request, truncated) {
                Ok(_) => emit("vpn", Level::Info, "evidence.sealed", Json::object()),
                Err(error) => {
                    eprintln!("Evidence was not sealed: {error}");
                    emit("vpn", Level::Error, "evidence.refused", Json::object());
                }
            })
            .ok();
    }
}

/// Number and bytes of the sealed captures.
pub fn usage() -> (usize, i64) {
    let items = list();
    (items.len(), items.iter().map(|item| int(item, "bytes", 0)).sum())
}

/// Above this share only an admin can add captures.
pub fn is_nearly_full() -> bool {
    let (count, used) = usage();
    count as f64 >= KEEP as f64 * SHARE || used as f64 >= QUOTA as f64 * SHARE
}

/// Earlier evidence is never rotated out.
fn check_quota(admin: bool, extra: usize) -> Res<()> {
    let (count, used) = usage();
    let share = if admin { 1.0 } else { SHARE };
    if count as f64 >= KEEP as f64 * share || used as f64 + extra as f64 > QUOTA as f64 * share {
        emit("vpn", Level::Error, "evidence.quota_reached", obj! { "admin" => admin });
        let whose = if admin { "" } else { " for non-admin captures (the rest is reserved for admins)" };
        return Err(format!("Evidence quota reached{whose}; an admin must review and delete old captures."));
    }
    Ok(())
}

fn seal(frames: Vec<Frame>, when: f64, request: &Json, truncated: bool) -> Res<Json> {
    let format = if text(request, "format") == "pcapng" { "pcapng" } else { "pcap" };
    let frames = select(frames, request);
    let data = if format == "pcapng" { pcapng(&frames) } else { pcap(&frames) };
    check_quota(text(request, "role") == "admin", data.len())?;
    let digest = hex(&sha256(&data));
    let id = format!("{}-{}", config::stamp(when), &digest[..8]);
    let time = |frame: Option<&Frame>| frame.map_or(Json::Null, |(time, _)| Json::Float(*time));
    let copy = |name: &str| request.get(name).cloned().unwrap_or(Json::Null);
    let mut filter = Json::object();
    for name in ["peer", "peer_ip", "flow"] {
        if copy(name).truthy() {
            filter.set(name, copy(name));
        }
    }
    let redacted = text(request, "redaction") == "payload";
    let manifest = obj! {
        "id" => id.as_str(), "sha256" => digest, "bytes" => data.len() as i64, "packets" => frames.len() as i64, "trigger" => when,
        "window" => vec![Json::Float(when - BEFORE), Json::Float(when + AFTER)], "first" => time(frames.first()), "last" => time(frames.last()),
        "truncated" => truncated, "source" => "decrypted tunnel packets", "linktype" => "RAW", "reason" => text(request, "reason"),
        "operator" => text(request, "operator"), "format" => format, "filter" => filter, "alertId" => copy("alert_id"),
        "policyVersion" => copy("policy_version"),
        "redaction" => if redacted { "payload zeroed" } else { "none: raw frames may contain secrets" },
    };
    let explain = |e: std::io::Error| format!("Cannot store evidence: {e}");
    create_private_dir(&directory()).map_err(explain)?;
    for (extension, content) in [(format, &data[..]), ("json", manifest.dump_indent(2).as_bytes())] {
        let mut file = create_private(&directory().join(format!("{id}.{extension}"))).map_err(explain)?;
        std::io::Write::write_all(&mut file, content).and_then(|()| file.sync_all()).map_err(explain)?;
    }
    Ok(manifest)
}

fn is_id(id: &str) -> bool {
    id.len() == 24
        && id.bytes().enumerate().all(|(at, byte)| match at {
            8 => byte == b'T',
            15 => byte == b'-',
            16.. => matches!(byte, b'0'..=b'9' | b'a'..=b'f'),
            _ => byte.is_ascii_digit(),
        })
}

fn manifest(id: &str) -> Res<(Json, PathBuf)> {
    if !is_id(id) {
        return Err("Unknown evidence id.".into());
    }
    let manifest = read_json(&directory().join(format!("{id}.json"))).map_err(|_| "Unknown evidence id.")?;
    let format = if text(&manifest, "format") == "pcapng" { "pcapng" } else { "pcap" };
    Ok((manifest, directory().join(format!("{id}.{format}"))))
}

pub fn delete(id: &str) -> Res<Json> {
    let (_, capture) = manifest(id)?;
    // The manifest goes last, so a crash cannot leave a capture nobody lists.
    for path in [capture, directory().join(format!("{id}.json"))] {
        files::remove_if_exists(&path).map_err(|e| format!("Cannot delete evidence: {e}"))?;
    }
    Ok(obj! { "ok" => true, "deleted" => id })
}

/// Manifests, newest first.
pub fn list() -> Vec<Json> {
    let entries = fs::read_dir(directory()).into_iter().flatten().flatten();
    let paths = entries.map(|entry| entry.path()).filter(|path| path.extension().is_some_and(|extension| extension == "json"));
    let mut items: Vec<Json> = paths.filter_map(|path| read_json(&path).ok()).collect();
    items.sort_by(|a, b| num(b, "trigger").total_cmp(&num(a, "trigger")));
    items
}

/// The manifest and capture, if the file still matches its hash.
pub fn verify(id: &str) -> Res<(Json, Vec<u8>)> {
    let (manifest, path) = manifest(id)?;
    let data = files::read_limited(&path, QUOTA as usize).map_err(|e| format!("Cannot read evidence: {e}"))?;
    if hex(&sha256(&data)) != text(&manifest, "sha256") || parse(&data, text(&manifest, "format")).map(|found| found.len() as i64) != Some(int(&manifest, "packets", -1)) {
        return Err("Evidence file does not match its manifest (altered or truncated).".into());
    }
    Ok((manifest, data))
}

/// One line for each packet of a sealed capture, read again without any output to a network.
pub fn replay(id: &str) -> Res<Vec<String>> {
    let (manifest, data) = verify(id)?;
    let packets = parse(&data, text(&manifest, "format")).unwrap_or_default();
    // Captures of older versions carry an Ethernet header.
    let skip = if text(&manifest, "linktype") == "ETHERNET" { 14 } else { 0 };
    let mut dissector = Dissector::default();
    let mut lines = Vec::new();
    for (time, packet) in packets {
        let Some(record) = packet.get(skip..).and_then(|packet| dissector.read(time, packet)) else { continue };
        lines.push(format!("{}  {} → {}  {} B  {}", iso_utc(time), record.src, record.dst, record.length, record.summary));
    }
    Ok(lines)
}

/// Asks the running server for a capture. `options`: reason, peer, flow, redaction, format, alert_id.
pub fn request(options: &Json, operator: &str, role: &str) -> Res<Json> {
    static LAST: Mutex<Option<HashMap<String, Instant>>> = Mutex::new(None);
    let status = crate::tunnel::server::live_status().ok_or("No running VPN server to capture from.")?;
    let admin = role == "admin";
    check_quota(admin, 0)?;
    let mut last = LAST.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let last = last.get_or_insert_default();
    if !admin && last.get(operator).is_some_and(|time| time.elapsed() < ACTOR_INTERVAL) {
        return Err("One capture request per 10 minutes for non-admin roles.".into());
    }
    if request_path().exists() {
        return Err("A capture request is already pending.".into());
    }
    let choice = |name: &str, known: [&str; 2]| {
        let value = options.get(name).map_or(Some(known[0]), Json::as_str);
        value.filter(|value| known.contains(value)).map(str::to_string)
    };
    let (Some(redaction), Some(format)) = (choice("redaction", ["none", "payload"]), choice("format", ["pcap", "pcapng"])) else {
        return Err("Choose redaction none|payload and format pcap|pcapng.".into());
    };
    let given = |name: &str| options.get(name).filter(|value| !value.is_null()).cloned().unwrap_or(Json::Null);
    let alert = given("alert_id");
    if !alert.is_null() && !alert.as_str().is_some_and(|id| (1..=128).contains(&id.chars().count())) {
        return Err("alert_id must contain 1-128 characters.".into());
    }
    let mut payload = obj! {
        "time" => unix_now(), "reason" => text(options, "reason").chars().take(200).collect::<String>(),
        "operator" => operator.chars().take(64).collect::<String>(), "role" => role, "redaction" => redaction, "format" => format,
        "alert_id" => alert, "policy_version" => status.get("policy").and_then(|policy| policy.get("version")).cloned().unwrap_or(Json::Null),
    };
    let peer = given("peer");
    if !peer.is_null() {
        let server = config::load()?;
        let entry = config::find_peer(&server, peer.as_str().unwrap_or("")).ok_or("Unknown evidence peer.")?;
        payload.set("peer_ip", text(entry, "ip")).set("peer_ip6", text(entry, "ip6")).set("peer", peer);
    }
    let flow = given("flow");
    if !flow.is_null() {
        if !files::only_fields(&flow, &["src", "dst", "proto", "port"]) {
            return Err("flow accepts src, dst, proto and port.".into());
        }
        payload.set("flow", flow);
    }
    files::write_json(&request_path(), &payload)?;
    last.insert(operator.to_string(), Instant::now());
    Ok(obj! { "ok" => true, "readyIn" => AFTER as i64, "message" => format!("Evidence covers {BEFORE} s before and {AFTER} s after now.") })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::packet::tests::build;
    use crate::packet::UDP;
    use crate::testkit::{mode, Sandbox};

    fn frames() -> Vec<Frame> {
        let mut dns = build("10.77.0.3", "1.1.1.1", UDP, 5000, 53);
        dns[28..].fill(7);
        vec![(100.25, build("10.77.0.2", "8.8.8.8", TCP, 40000, 443).into()), (101.5, dns.into())]
    }

    #[test]
    fn sealed_evidence_is_private_verified_and_deletable() {
        let _sandbox = Sandbox::new();
        for format in ["pcap", "pcapng"] {
            let sealed = seal(frames(), 100.0, &obj! { "format" => format, "reason" => "test" }, true).unwrap();
            let id = text(&sealed, "id").to_string();
            let (manifest, data) = verify(&id).unwrap();
            assert_eq!((int(&manifest, "packets", 0), files::flag(&manifest, "truncated")), (2, true));
            let lines = replay(&id).unwrap();
            assert!(lines.len() == 2 && lines[0].contains("10.77.0.2 → 8.8.8.8  40 B  TCP"), "{lines:?}");
            let path = directory().join(format!("{id}.{format}"));
            assert_eq!(mode(&path), 0o600);
            let mut altered = data;
            *altered.last_mut().unwrap() ^= 1;
            fs::write(&path, altered).unwrap();
            assert!(verify(&id).unwrap_err().contains("does not match"));
            delete(&id).unwrap();
            assert!(list().is_empty() && !path.exists());
        }
        for id in ["../../etc/passwd", "", "20260101T000000-ZZZZZZZZ"] {
            assert!(verify(id).is_err() && delete(id).is_err());
        }
        assert!(parse(b"garbage", "pcap").is_none() && parse(b"garbage", "pcapng").is_none());
    }

    #[test]
    fn filters_and_redaction() {
        let pick = |request: Json| select(frames(), &request);
        assert_eq!(pick(obj! { "peer_ip" => "10.77.0.2" }).len(), 1);
        assert_eq!(pick(obj! { "flow" => obj! { "port" => 53 } }).len(), 1);
        assert_eq!(pick(obj! { "flow" => obj! { "dst" => "9.9.9.9" } }).len(), 0);
        assert_eq!(pick(obj! { "flow" => obj! { "proto" => 6 } }).len(), 1);
        let clean = pick(obj! { "redaction" => "payload" });
        assert_eq!(clean[1].1[..28], frames()[1].1[..28]);
        assert!(clean[1].1[28..].iter().all(|byte| *byte == 0));
    }

    #[test]
    fn the_recorder_waits_for_the_window_and_reports_losses() {
        let _sandbox = Sandbox::new();
        let mut recorder = Recorder::default();
        for n in 0..RING + 5 {
            recorder.add((1000.0 + n as f64 / 1000.0, frames()[0].1.clone()));
        }
        files::write_json(&request_path(), &obj! { "time" => 1005.0 }).unwrap();
        recorder.tick(1005.5);
        assert!(!request_path().exists());
        recorder.tick(1064.0);
        assert!(recorder.sealing.is_none());
        recorder.tick(1066.0);
        recorder.sealing.take().unwrap().join().unwrap();
        let sealed = &list()[0];
        assert_eq!((int(sealed, "packets", 0), files::flag(sealed, "truncated")), (RING as i64, true));
        files::write_json(&request_path(), &obj! { "time" => 5.0 }).unwrap(); // left by an old run
        recorder.tick(1100.0);
        assert!(recorder.pending.is_none());
    }

    #[test]
    fn storage_is_never_rotated_and_admins_keep_a_reserve() {
        let _sandbox = Sandbox::new();
        create_private_dir(&directory()).unwrap();
        for n in 0..40 {
            fs::write(directory().join(format!("{n}.json")), "{\"bytes\":1}").unwrap();
        }
        assert!(is_nearly_full() && check_quota(false, 0).is_err() && check_quota(true, 0).is_ok());
        assert!(request(&Json::object(), "me", "admin").unwrap_err().contains("No running"));
    }
}

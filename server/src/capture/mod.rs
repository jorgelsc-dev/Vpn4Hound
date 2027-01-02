//! Stores the packets of the tunnel. The server only pushes into a bounded queue; a writer thread dissects them
//! and saves them in batches, so slow storage loses packets of the copy, never of the tunnel.

pub mod dissect;
pub mod query;
pub mod views;

use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::mpsc::{sync_channel, Receiver, RecvTimeoutError, SyncSender};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use wsbuilder::sqlite::Connection;
use wsbuilder::{obj, params, Json};

use crate::capture::dissect::{Dissector, Record};
use crate::events::{emit, Level};
use crate::evidence::Frame;
use crate::files::{home, int, packet_db, read_object};
use crate::packet::{TCP, UDP};
use crate::{db, sniffer, Res};

const QUEUE: usize = 8192;
const BATCH: usize = 1000;
const TABLES: &[&str] = &["packets"];
pub const DEFAULT_QUOTA_MB: i64 = 512;

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS packets (
  id INTEGER PRIMARY KEY, created_at REAL NOT NULL, src_ip TEXT NOT NULL, dst_ip TEXT NOT NULL, src_port INTEGER, dst_port INTEGER,
  proto TEXT NOT NULL, length INTEGER NOT NULL, ttl INTEGER, tcp_flags TEXT, icmp_type INTEGER, domain TEXT, domain_source TEXT,
  http_method TEXT, http_host TEXT, tls_version TEXT, tls_alpn TEXT, tls_ja4 TEXT, dns_answer TEXT, summary TEXT NOT NULL, payload BLOB);
CREATE INDEX IF NOT EXISTS packets_by_time ON packets (created_at);";

const INSERT: &str = "INSERT INTO packets (created_at, src_ip, dst_ip, src_port, dst_port, proto, length, ttl, tcp_flags, icmp_type,
  domain, domain_source, http_method, http_host, tls_version, tls_alpn, tls_ja4, dns_answer, summary, payload)
  VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)";

/// Size limit of the packet database, in bytes.
pub fn quota() -> i64 {
    int(&read_object(&home().join("web.json")), "packets_quota_mb", DEFAULT_QUOTA_MB).clamp(16, 102_400) << 20
}

#[derive(Default)]
struct Shared {
    stopped: AtomicBool,
    failing: AtomicBool,
    queued: AtomicI64,
    stored: AtomicI64,
    lost: AtomicI64,
}

/// Dropping it stores what is queued and stops the writer.
pub struct Capture {
    queue: Option<SyncSender<Frame>>,
    shared: Arc<Shared>,
    writer: Option<JoinHandle<()>>,
}

impl Capture {
    pub fn start() -> Res<Capture> {
        let db = db::open(&packet_db(), SCHEMA)?;
        let (queue, frames) = sync_channel(QUEUE);
        let shared = Arc::<Shared>::default();
        let theirs = shared.clone();
        let writer = std::thread::Builder::new().name("capture".into()).spawn(move || {
            write(db, &frames, &theirs);
            theirs.stopped.store(true, Ordering::Relaxed);
        });
        let writer = writer.map_err(|e| format!("Cannot start the capture: {e}"))?;
        emit("capture", Level::Info, "capture.started", Json::object());
        Ok(Capture { queue: Some(queue), shared, writer: Some(writer) })
    }

    /// False when the packet had to be left out.
    pub fn push(&self, frame: &Frame) -> bool {
        let accepted = self.queue.as_ref().is_some_and(|queue| queue.try_send(frame.clone()).is_ok());
        self.shared.queued.fetch_add(accepted.into(), Ordering::Relaxed);
        accepted
    }

    pub fn status(&self) -> Json {
        let count = |value: &AtomicI64| value.load(Ordering::Relaxed);
        let (queued, stored, lost) = (count(&self.shared.queued), count(&self.shared.stored), count(&self.shared.lost));
        obj! {
            "running" => !self.shared.stopped.load(Ordering::Relaxed), "failing" => self.shared.failing.load(Ordering::Relaxed),
            "database" => packet_db().to_string_lossy().into_owned(), "packetsSeen" => queued, "packetsStored" => stored,
            "writeErrors" => lost, "waiting" => queued - stored - lost,
        }
    }
}

impl Drop for Capture {
    fn drop(&mut self) {
        self.queue = None; // ends the writer after the queued packets
        if let Some(writer) = self.writer.take() {
            let _ = writer.join();
        }
    }
}

/// What the sniffer adds to a packet: the application protocol the dissector does not know, and attack strings.
fn sniff(record: &mut Record) {
    let number = match record.protocol.as_ref() {
        "tcp" => Some(TCP),
        "udp" => Some(UDP),
        _ => None,
    };
    if let (Some(number), Some(ports)) = (number, record.ports) {
        if let Some((name, summary)) = sniffer::enrich(number, ports, record.payload) {
            (record.protocol, record.summary) = (name.into(), summary);
        }
    }
    if !record.payload.is_empty() {
        sniffer::signatures::inspect(record.src, record.dst, record.ports, &record.protocol, record.payload);
    }
}

fn write(mut db: Connection, frames: &Receiver<Frame>, shared: &Shared) {
    let mut dissector = Dissector::default();
    if let Err(error) = db::modernize(&mut db, quota(), TABLES) {
        eprintln!("The packet database could not be compacted: {error}");
    }
    let mut open = true;
    while open {
        let mut batch = Vec::new();
        match frames.recv_timeout(Duration::from_secs(5)) {
            Ok(frame) => batch.push(frame),
            Err(RecvTimeoutError::Timeout) => {
                // The quota may be lower now, and the journal need not stay large.
                let _ = db::transaction(&mut db, |db| db::trim(db, quota(), TABLES)).and_then(|_| db.execute("PRAGMA wal_checkpoint(TRUNCATE)", &[]));
                continue;
            }
            Err(RecvTimeoutError::Disconnected) => return,
        }
        // Gather what arrives in the next moments: one transaction for many packets.
        let end = Instant::now() + Duration::from_millis(250);
        while batch.len() < BATCH {
            match frames.recv_timeout(end.saturating_duration_since(Instant::now())) {
                Ok(frame) => batch.push(frame),
                Err(error) => {
                    open = error == RecvTimeoutError::Timeout;
                    break;
                }
            }
        }
        let mut records: Vec<Record> = batch.iter().filter_map(|(time, data)| dissector.read(*time, data)).collect();
        // A decoder that fails on a strange packet must never end the capture.
        records.iter_mut().for_each(|record| {
            if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| sniff(record))).is_err() {
                eprintln!("The sniffer failed on one packet; it was stored without its decoding.");
            }
        });
        let quota = quota();
        let result = db::transaction(&mut db, |db| {
            for record in &records {
                insert(db, record)?;
            }
            db::trim(db, quota, TABLES)
        });
        let failed = result.is_err();
        let counter = if failed { &shared.lost } else { &shared.stored };
        counter.fetch_add(batch.len() as i64, Ordering::Relaxed);
        if shared.failing.swap(failed, Ordering::Relaxed) != failed {
            let (level, event) = if failed { (Level::Error, "storage.failed") } else { (Level::Info, "storage.recovered") };
            emit("capture", level, event, Json::object());
        }
        if let Err(error) = result {
            eprintln!("{} packets were not stored: {error}", batch.len());
        }
    }
}

fn insert(db: &mut Connection, record: &Record) -> Result<(), wsbuilder::sqlite::DbError> {
    let text = |value: &str| (!value.is_empty()).then(|| value.to_string());
    let port = |port: Option<u16>| port.map(i64::from);
    let values = params![
        record.time,
        record.src.to_string(),
        record.dst.to_string(),
        port(record.ports.map(|ports| ports.0)),
        port(record.ports.map(|ports| ports.1)),
        record.protocol.as_ref(),
        record.length as i64,
        i64::from(record.ttl),
        text(&record.tcp_flags),
        record.icmp_type.map(i64::from),
        text(&record.domain),
        text(record.domain_source),
        text(&record.http_method),
        text(&record.http_host),
        text(record.tls_version),
        text(&record.tls_alpn),
        text(&record.tls_ja4),
        text(&record.dns_answer),
        record.summary.as_str(),
        record.payload.to_vec(),
    ];
    db.execute(INSERT, &values).map(drop)
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::packet::tests::{build, build6};
    use crate::packet::{TCP, UDP};
    use crate::testkit::Sandbox;
    use crate::tls_hello::tests::hello;

    pub fn with_payload(mut packet: Vec<u8>, payload: &[u8]) -> Vec<u8> {
        packet[32] = 0x50; // 20-byte TCP header
        packet.extend(payload);
        let size = (packet.len() as u16).to_be_bytes();
        packet[2..4].copy_from_slice(&size);
        packet
    }

    /// Stores a small, varied history that ends at `now`.
    pub fn fill(now: f64) {
        let capture = Capture::start().unwrap();
        let client = |port| build("10.77.0.2", "93.184.216.34", TCP, 40000 + port, port);
        let packets = [
            with_payload(client(443), &hello("example.com", &["h2"], &[0x0304])),
            with_payload(client(80), b"GET /hidden HTTP/1.1\r\nHost: plain.example\r\n\r\n"),
            build("93.184.216.34", "10.77.0.2", TCP, 443, 40443),
            build("10.77.0.3", "1.1.1.1", UDP, 6000, 9999),
            build6("fd00::2", "fd00::1", 58, &[128, 0, 0, 0]),
        ];
        for (n, packet) in packets.iter().enumerate() {
            assert!(capture.push(&(now - 5.0 + n as f64, packet.as_slice().into())));
        }
    }

    #[test]
    fn packets_are_stored_when_the_capture_ends() {
        let _sandbox = Sandbox::new();
        fill(1_000_000.0);
        let mut db = db::read(&packet_db(), Duration::from_secs(5)).unwrap();
        let rows = db.execute("SELECT proto, domain, src_port, summary FROM packets ORDER BY id", &[]).unwrap().rows;
        let protocols: Vec<&str> = rows.iter().map(|row| row.at(0).unwrap().as_str().unwrap()).collect();
        assert_eq!(protocols, ["tls", "http", "tcp", "udp", "icmp6"]);
        // The answer of a known connection carries its name.
        assert_eq!(rows[2].at(1).unwrap().as_str(), Some("example.com"));
        assert!(rows[4].at(2).unwrap().is_null());
    }

    #[test]
    fn a_full_queue_and_a_failing_database_do_not_block() {
        let _sandbox = Sandbox::new();
        let capture = Capture::start().unwrap();
        let mut other = Connection::open(&packet_db().to_string_lossy(), Default::default()).unwrap();
        other.execute("DROP TABLE packets", &[]).unwrap();
        let frame: Frame = (1.0, build("10.77.0.2", "1.1.1.1", TCP, 1, 2).into());
        assert!(capture.push(&frame));
        let deadline = Instant::now() + Duration::from_secs(10);
        while !crate::files::flag(&capture.status(), "failing") {
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(int(&capture.status(), "writeErrors", 0), 1);
        let started = Instant::now();
        assert!((0..3 * QUEUE).any(|_| !capture.push(&frame)));
        assert!(started.elapsed() < Duration::from_secs(2));
    }
}

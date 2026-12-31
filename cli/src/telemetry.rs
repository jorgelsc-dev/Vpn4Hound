//! Telemetry off the data plane: bounded queues, one writer thread each, counted drops, redaction.
//!
//! The packet path only increments integers and enqueues without blocking. A slow or dead consumer
//! (stdout pipe, terminal, log reader) can never stall forwarding: overflow drops the newest event,
//! which is counted per kind and reported in the next health line.

use std::fmt::Display;
use std::io::{self, Write};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{channel, sync_channel, Receiver, SyncSender, TrySendError};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use wsbuilder::Json;

/// Version of the VPN4HOUND_CLIENT_STATE / VPN4HOUND_CLIENT_HEALTH lines.
const SCHEMA: i64 = 1;
const QUEUE: usize = 1024;
const SECRETS: [&str; 9] = ["key", "token", "secret", "password", "passwd", "cookie", "authorization", "cmdline", "body"];

/// Copy of `value` with secret-looking fields replaced, at any depth.
pub fn redact(value: &Json) -> Json {
    match value {
        Json::Object(fields) => Json::Object(
            fields
                .iter()
                .map(|(name, item)| {
                    let lower = name.to_lowercase();
                    let secret = SECRETS.iter().any(|word| lower.contains(word));
                    (name.clone(), if secret { Json::from("[redacted]") } else { redact(item) })
                })
                .collect(),
        ),
        Json::Array(items) => Json::Array(items.iter().map(redact).collect()),
        other => other.clone(),
    }
}

enum Item {
    Line(String),
    Close,
}

/// Sends within `timeout` without ever blocking longer; false when the queue stayed full.
fn send_within<T>(sender: &SyncSender<T>, mut item: T, timeout: Duration) -> bool {
    let deadline = Instant::now() + timeout;
    loop {
        match sender.try_send(item) {
            Ok(()) => return true,
            Err(TrySendError::Disconnected(_)) => return false,
            Err(TrySendError::Full(_)) if Instant::now() >= deadline => return false,
            Err(TrySendError::Full(back)) => item = back,
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

struct Writer {
    sender: SyncSender<Item>,
    done: Receiver<()>,
}

impl Writer {
    fn start(mut write: impl FnMut(&str) -> io::Result<()> + Send + 'static, errors: Arc<AtomicU64>) -> Writer {
        let (sender, items) = sync_channel(QUEUE);
        let (finished, done) = channel();
        std::thread::spawn(move || {
            while let Ok(Item::Line(line)) = items.recv() {
                if write(&line).is_err() {
                    errors.fetch_add(1, Ordering::Relaxed);
                }
            }
            let _ = finished.send(());
        });
        Writer { sender, done }
    }

    /// Flushes pending lines, waiting at most `timeout` for each step.
    fn close(&self, timeout: Duration) {
        if send_within(&self.sender, Item::Close, timeout) {
            let _ = self.done.recv_timeout(timeout);
        }
    }
}

/// STATE and HEALTH lines on standard output.
pub struct Telemetry {
    writer: Writer,
    dropped_state: AtomicU64,
    dropped_health: AtomicU64,
    write_errors: Arc<AtomicU64>,
}

impl Telemetry {
    pub fn stdout() -> Telemetry {
        Telemetry::new(|line| {
            let mut out = io::stdout().lock();
            writeln!(out, "{line}")?;
            out.flush()
        })
    }

    pub fn new(write: impl FnMut(&str) -> io::Result<()> + Send + 'static) -> Telemetry {
        let write_errors = Arc::new(AtomicU64::new(0));
        Telemetry {
            writer: Writer::start(write, write_errors.clone()),
            dropped_state: AtomicU64::new(0),
            dropped_health: AtomicU64::new(0),
            write_errors,
        }
    }

    fn line(kind: &str, payload: &Json) -> Item {
        let mut versioned = wsbuilder::obj! { "schema" => SCHEMA };
        if let Json::Object(fields) = redact(payload) {
            for (name, value) in fields {
                versioned.set(&name, value);
            }
        }
        Item::Line(format!("VPN4HOUND_CLIENT_{kind} {}", versioned.py_dumps(true)))
    }

    /// Rare and important: waits up to 0.5 s for room in the queue.
    pub fn state(&self, payload: &Json) {
        if !send_within(&self.writer.sender, Self::line("STATE", payload), Duration::from_millis(500)) {
            self.dropped_state.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Never blocks. Adds the drop counters to `payload`.
    pub fn health(&self, payload: &Json) {
        let mut payload = payload.clone();
        payload.set("telemetryDropped", self.dropped()).set("logsDropped", DROPPED_LOGS.load(Ordering::Relaxed));
        if self.writer.sender.try_send(Self::line("HEALTH", &payload)).is_err() {
            self.dropped_health.fetch_add(1, Ordering::Relaxed);
        }
    }

    pub fn dropped(&self) -> Json {
        let mut dropped = Json::object();
        for (name, count) in [("STATE", &self.dropped_state), ("HEALTH", &self.dropped_health), ("write_error", &self.write_errors)] {
            match count.load(Ordering::Relaxed) {
                0 => {}
                count => drop(dropped.set(name, count)),
            }
        }
        dropped
    }

    pub fn close(&self) {
        self.writer.close(Duration::from_secs(2));
    }
}

static LOGGER: OnceLock<SyncSender<Item>> = OnceLock::new();
static VERBOSE: AtomicBool = AtomicBool::new(false);
static DROPPED_LOGS: AtomicU64 = AtomicU64::new(0);

/// Flushes the log on drop.
pub struct LogGuard(Writer);

impl Drop for LogGuard {
    fn drop(&mut self) {
        self.0.close(Duration::from_secs(1));
    }
}

/// Routes log lines through a bounded queue to a writer thread for standard error.
pub fn install_logging(verbose: bool) -> LogGuard {
    VERBOSE.store(verbose, Ordering::Relaxed);
    let writer = Writer::start(|line| writeln!(io::stderr(), "{line}"), Arc::new(AtomicU64::new(0)));
    let _ = LOGGER.set(writer.sender.clone());
    LogGuard(writer)
}

/// A user-visible line on standard error.
pub fn log(message: impl Display) {
    let line = message.to_string();
    #[cfg(test)]
    tests::CAPTURED.with_borrow_mut(|lines| lines.push(line.clone()));
    match LOGGER.get() {
        Some(sender) => {
            if sender.try_send(Item::Line(line)).is_err() {
                DROPPED_LOGS.fetch_add(1, Ordering::Relaxed);
            }
        }
        None => eprintln!("{line}"),
    }
}

/// Shown only with `--verbose`.
pub fn debug(message: impl Display) {
    if VERBOSE.load(Ordering::Relaxed) {
        log(message);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::cell::RefCell;

    thread_local!(pub static CAPTURED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) });

    pub fn captured() -> Vec<String> {
        CAPTURED.take()
    }

    #[test]
    fn a_stalled_consumer_never_blocks_and_drops_are_counted() {
        let events = Telemetry::new(|_| {
            std::thread::sleep(Duration::from_secs(60));
            Ok(())
        });
        let started = Instant::now();
        for _ in 0..QUEUE + 51 {
            events.health(&Json::object());
        }
        assert!(started.elapsed() < Duration::from_secs(1));
        let dropped = events.dropped().get("HEALTH").unwrap().as_i64().unwrap();
        assert!((50..=51).contains(&dropped), "{dropped}"); // the writer may already hold one
        let started = Instant::now();
        events.state(&Json::object());
        assert!(started.elapsed() < Duration::from_secs(1));
        assert_eq!(events.dropped().get("STATE"), Some(&Json::Int(1)));
    }

    #[test]
    fn events_are_versioned_redacted_and_flushed_in_order() {
        let (sender, lines) = channel();
        let events = Telemetry::new(move |line| {
            sender.send(line.to_string()).unwrap();
            Ok(())
        });
        events.state(&wsbuilder::obj! { "status" => "connected", "nested" => wsbuilder::obj! { "Private_Key" => "s3cret" } });
        events.health(&Json::object());
        events.close();
        let lines: Vec<_> = lines.try_iter().collect();
        let expected = r#"VPN4HOUND_CLIENT_STATE {"schema": 1, "status": "connected", "nested": {"Private_Key": "[redacted]"}}"#;
        assert_eq!(lines[0], expected);
        assert!(lines[1].starts_with(r#"VPN4HOUND_CLIENT_HEALTH {"schema": 1, "telemetryDropped": {}"#), "{}", lines[1]);
    }

    #[test]
    fn a_broken_consumer_is_counted() {
        let events = Telemetry::new(|_| Err(io::ErrorKind::BrokenPipe.into()));
        events.state(&Json::object());
        events.close();
        assert_eq!(events.dropped().get("write_error"), Some(&Json::Int(1)));
    }
}

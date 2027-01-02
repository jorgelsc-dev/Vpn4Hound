//! Decoded requests and finished connections of the transparent proxy, on disk.

use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

use wsbuilder::sqlite::{Connection, DbError, Row, Value};
use wsbuilder::{obj, params, Json};

use crate::events::{emit, Level};
use crate::files::{num, text};
use crate::mitm::exchange::{detail, is_rejected_by_client, summary, Exchange, Turn};
use crate::{db, Res};

/// Rows that the panel reads at once.
const PAGE: i64 = 200;

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS requests (id INTEGER PRIMARY KEY AUTOINCREMENT, time REAL NOT NULL, meta TEXT NOT NULL,
  request_body BLOB, response_body BLOB);
CREATE TABLE IF NOT EXISTS connections (id INTEGER PRIMARY KEY AUTOINCREMENT, time REAL NOT NULL, meta TEXT NOT NULL,
  turns TEXT NOT NULL, request_body BLOB, response_body BLOB);
CREATE INDEX IF NOT EXISTS connections_by_time ON connections (time);";

#[derive(Clone, Copy)]
pub enum Kind {
    Requests,
    Connections,
}

const TABLES: &[&str] = &["requests", "connections"];

impl Kind {
    fn table(self) -> &'static str {
        match self {
            Kind::Requests => "requests",
            Kind::Connections => "connections",
        }
    }
}

pub struct Store {
    db: Mutex<Connection>,
    /// Connections kept, and requests kept with their bodies.
    limit: i64,
    quota: i64,
}

impl Store {
    pub fn open(path: &Path, limit: i64, quota: i64) -> Res<Store> {
        let mut db = db::open(path, SCHEMA)?;
        if let Err(error) = db::modernize(&mut db, quota, TABLES) {
            eprintln!("The inspection database could not be compacted: {error}");
        }
        Ok(Store { db: Mutex::new(db), limit, quota })
    }

    pub fn add(&self, kind: Kind, exchange: &Exchange) {
        let mut db = self.db.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let result = db::transaction(&mut db, |db| {
            let blob = |data: &[u8]| if data.is_empty() { Value::Null } else { Value::Blob(data.to_vec()) };
            let (request, response) = (blob(&exchange.request.data), blob(&exchange.response.data));
            let (time, meta, old) = (num(&exchange.facts, "time"), exchange.meta().dump(), params![self.limit]);
            match kind {
                Kind::Requests => {
                    let sql = "INSERT INTO requests (time, meta, request_body, response_body) VALUES (?,?,?,?)";
                    db.execute(sql, &[time.into(), meta.into(), request, response])?;
                    let older = "id <= (SELECT MAX(id) FROM requests) - ?";
                    let kept = "(request_body IS NOT NULL OR response_body IS NOT NULL)";
                    db.execute(&format!("UPDATE requests SET request_body=NULL, response_body=NULL WHERE {older} AND {kept}"), &old)?;
                }
                Kind::Connections => {
                    let turn = |(from_client, bytes): &Turn| Json::Array(vec![(*from_client).into(), (*bytes as i64).into()]);
                    let turns = Json::Array(exchange.turns.iter().map(turn).collect()).dump();
                    let sql = "INSERT INTO connections (time, meta, turns, request_body, response_body) VALUES (?,?,?,?,?)";
                    db.execute(sql, &[time.into(), meta.into(), turns.into(), request, response])?;
                    db.execute("DELETE FROM connections WHERE id <= (SELECT MAX(id) FROM connections) - ?", &old)?;
                }
            }
            db::trim(db, self.quota, TABLES)
        });
        match result {
            Ok(0) => {}
            Ok(deleted) => emit("mitm", Level::Warning, "storage.quota_evicted", obj! { "dropped" => deleted }),
            Err(error) => {
                eprintln!("An inspected exchange was not stored: {error}");
                emit("mitm", Level::Error, "storage.failed", Json::object());
            }
        }
    }
}

fn parse(value: Option<&Value>) -> Json {
    value.and_then(Value::as_str).and_then(|text| Json::parse(text).ok()).unwrap_or_else(Json::object)
}

fn rows(path: &Path, kind: Kind, since: f64) -> Result<Vec<Json>, DbError> {
    let sql = format!("SELECT id, meta FROM {} WHERE time >= ? ORDER BY id DESC LIMIT {PAGE}", kind.table());
    let found = db::read(path, Duration::from_secs(2))?.execute(&sql, &params![since])?;
    Ok(found.rows.iter().map(|row| summary(parse(row.at(1)), row.at(0).and_then(Value::as_i64).unwrap_or(0))).collect())
}

/// The latest rows, newest first, without headers or bodies.
pub fn list(path: &Path, kind: Kind) -> Json {
    let missing = match kind {
        Kind::Requests => "No inspected requests yet. Start MITM, trust the public CA and visit a selected HTTPS domain.",
        Kind::Connections => "No connections yet. Start MITM and connect a VPN client.",
    };
    if !path.is_file() {
        return obj! { "rows" => Json::array(), "message" => missing };
    }
    match rows(path, kind, 0.0) {
        Ok(rows) => obj! { "rows" => rows },
        Err(_) => obj! { "rows" => Json::array(), "message" => "The inspection database is unavailable." },
    }
}

/// The latest rows since `since` with their headers, newest first.
pub fn heads(path: &Path, kind: Kind, since: f64, most: i64) -> Vec<Json> {
    let sql = format!("SELECT id, meta FROM {} WHERE time >= ? ORDER BY id DESC LIMIT ?", kind.table());
    let found = if path.is_file() { db::read(path, Duration::from_secs(2)).and_then(|mut db| db.execute(&sql, &params![since, most])).ok() } else { None };
    let head = |row: &Row| {
        let mut head = parse(row.at(1));
        head.set("id", row.at(0).and_then(Value::as_i64).unwrap_or(0));
        head
    };
    found.map(|found| found.rows.iter().map(head).collect()).unwrap_or_default()
}

/// Stored rows, or `None` without a usable database.
pub fn count(path: &Path, kind: Kind) -> Option<i64> {
    let mut db = db::read(path, Duration::from_secs(2)).ok()?;
    db::scalar(&mut db, &format!("SELECT COUNT(*) FROM {}", kind.table()), &[]).ok()?.as_i64()
}

/// Kept bytes of one connection.
pub struct Stream {
    pub meta: Json,
    pub turns: Vec<Turn>,
    pub client: Vec<u8>,
    pub server: Vec<u8>,
}

fn blob(row: &Row, name: &str) -> Vec<u8> {
    row.get(name).and_then(Value::as_bytes).unwrap_or(&[]).to_vec()
}

fn find(path: &Path, kind: Kind, id: i64) -> Option<Row> {
    let sql = format!("SELECT * FROM {} WHERE id=?", kind.table());
    db::read(path, Duration::from_secs(2)).ok()?.execute(&sql, &params![id]).ok()?.into_first()
}

pub fn read(path: &Path, kind: Kind, id: i64) -> Option<Json> {
    let row = find(path, kind, id)?;
    let mut full = detail(parse(row.get("meta")), &blob(&row, "request_body"), &blob(&row, "response_body"));
    full.set("id", id);
    Some(full)
}

pub fn stream(path: &Path, id: i64) -> Option<Stream> {
    let row = find(path, Kind::Connections, id)?;
    let turns = parse(row.get("turns"));
    let turn = |turn: &Json| Some((turn.at(0)?.as_bool()?, turn.at(1)?.as_i64()? as u64));
    let turns = turns.as_array().into_iter().flatten().filter_map(turn).collect();
    Some(Stream { meta: parse(row.get("meta")), turns, client: blob(&row, "request_body"), server: blob(&row, "response_body") })
}

fn counts(rows: &[Json]) -> Json {
    let mut counts = [("tlsDecrypted", 0i64), ("tlsEncrypted", 0), ("failed", 0), ("rawTcp", 0)];
    for row in rows {
        let mode = text(row, "mode");
        let at = match () {
            () if !text(row, "error").is_empty() => 2,
            () if mode.contains("passthrough") => 1,
            () if mode.contains("decrypted") => 0,
            () => 3,
        };
        counts[at].1 += 1;
    }
    Json::Object(counts.map(|(name, count)| (name.to_string(), count.into())).into())
}

/// What the proxy could read of the latest connections; `since` is the start of the running VPN server.
pub fn coverage(path: &Path, since: Option<f64>) -> Json {
    let all = rows(path, Kind::Connections, 0.0).unwrap_or_default();
    let recent = rows(path, Kind::Connections, since.unwrap_or(0.0)).unwrap_or_default();
    let mut rejected = Json::object();
    for row in recent.iter().filter(|row| is_rejected_by_client(row)) {
        let client = text(row, "client");
        rejected.set(client, crate::files::int(&rejected, client, 0) + 1);
    }
    let closed = recent.iter().filter(|row| !text(row, "closeReason").is_empty()).count();
    let mut result = obj! {
        "sampledConnections" => recent.len() as i64, "counts" => counts(&recent), "closed" => closed as i64,
        "clientTlsRejected" => rejected, "sampleLimit" => PAGE, "since" => since,
        "scope" => if since.is_some() { "active server session" } else { "retained history (no active session)" },
        "supported" => Json::Array([
            "HTTP/1", "HTTP/2", "WebSocket messages", "TLS 1.3 on every selected TCP port", "raw TCP relay", "packet capture, UDP and DNS included",
        ].map(Json::from).into()),
        "outsideDecryption" => Json::Array([
            "TLS 1.2 and older (forwarded encrypted)", "QUIC/HTTP3", "DTLS", "certificate pinning", "client certificates", "STARTTLS upgrades",
            "inner end-to-end encryption",
        ].map(Json::from).into()),
        "note" => format!("Counts cover the latest {PAGE} finished TCP connections. The packet capture is separate."),
    };
    if since.is_some() {
        result.set("historyCounts", counts(&all));
    }
    result
}

/// Deletes everything that was stored.
pub fn clear(path: &Path) -> Res<()> {
    if !path.is_file() {
        return Ok(());
    }
    let mut db = db::open(path, SCHEMA)?;
    db::transaction(&mut db, |db| db.execute("DELETE FROM requests", &[]).and_then(|_| db.execute("DELETE FROM connections", &[])))
        .map(drop)
        .map_err(db::explain)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::{int, items, mitm_db};
    use crate::testkit::Sandbox;

    fn exchange(mode: &str, facts: Json) -> Exchange {
        let mut exchange = Exchange::new("GET", "https://x.example/", mode, 100);
        let Json::Object(facts) = facts else { unreachable!() };
        for (name, value) in facts {
            exchange.facts.set(&name, value);
        }
        exchange.request.feed(b"ask");
        exchange.turns = vec![(true, 3)];
        exchange.finish("")
    }

    #[test]
    fn rows_are_kept_within_the_limits() {
        let _sandbox = Sandbox::new();
        let path = mitm_db();
        assert!(!text(&list(&path, Kind::Requests), "message").is_empty() && read(&path, Kind::Requests, 1).is_none());
        let store = Store::open(&path, 3, 1 << 30).unwrap();
        for _ in 0..5 {
            store.add(Kind::Requests, &exchange("HTTPS decrypted", Json::object()));
            store.add(Kind::Connections, &exchange("TLS decrypted", Json::object()));
        }
        assert_eq!(items(&list(&path, Kind::Requests), "rows").len(), 5);
        assert_eq!(items(&list(&path, Kind::Connections), "rows").len(), 3);
        let bytes = |id| int(read(&path, Kind::Requests, id).unwrap().get("requestBody").unwrap(), "capturedBytes", -1);
        assert_eq!((bytes(2), bytes(3)), (0, 3));
        let stream = stream(&path, 5).unwrap();
        assert_eq!((stream.turns, stream.client.as_slice()), (vec![(true, 3)], &b"ask"[..]));
        clear(&path).unwrap();
        assert_eq!(items(&list(&path, Kind::Requests), "rows").len(), 0);
        let small = Store::open(&path, 100, 60_000).unwrap();
        let mut big = exchange("x", Json::object());
        big.request.data = vec![1; 20_000];
        (0..10).for_each(|_| small.add(Kind::Requests, &big));
        assert!((1..5).contains(&items(&list(&path, Kind::Requests), "rows").len()));
    }

    #[test]
    fn coverage_separates_the_session_from_history() {
        let _sandbox = Sandbox::new();
        let store = Store::open(&mitm_db(), 100, 1 << 30).unwrap();
        for (mode, facts) in [
            ("TLS decrypted", obj! { "time" => 10 }), ("TLS encrypted passthrough (x)", obj! { "time" => 20 }), ("TCP raw", obj! { "time" => 20 }),
            ("failed", obj! { "time" => 30, "error" => "x", "errorStage" => "client_tls", "client" => "10.77.0.2" }),
        ] {
            store.add(Kind::Connections, &exchange(mode, facts));
        }
        let now = coverage(&mitm_db(), Some(15.0));
        assert_eq!(now.get("counts").unwrap().dump(), r#"{"tlsDecrypted":0,"tlsEncrypted":1,"failed":1,"rawTcp":1}"#);
        assert_eq!(int(now.get("historyCounts").unwrap(), "tlsDecrypted", 0), 1);
        assert_eq!(int(now.get("clientTlsRejected").unwrap(), "10.77.0.2", 0), 1);
    }
}

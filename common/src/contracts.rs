//! Small versioned control envelopes: bounded JSON carried inside the authenticated session.

use std::collections::VecDeque;
use std::time::{SystemTime, UNIX_EPOCH};

use wsbuilder::crypto::hex;
use wsbuilder::Json;

use crate::crypto::random;

pub const SCHEMA: i64 = 1;
pub const MAX_ENVELOPE: usize = 4096;
pub const CLOCK_SKEW: i64 = 120;
pub const TYPES: [&str; 12] = [
    "ClientHello", "ServerHello", "DeviceAuth", "SessionOpen", "FlowStats", "FlowClose",
    "PolicyVersion", "PolicyDecision", "Health", "Alert", "Ack", "Error",
];

pub fn unix_time() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Envelope {
    pub kind: String,
    pub id: String,
    pub seq: i64,
    pub body: Json,
}

fn sorted(value: &Json) -> Json {
    match value {
        Json::Object(fields) => {
            let mut fields: Vec<_> = fields.iter().map(|(k, v)| (k.clone(), sorted(v))).collect();
            fields.sort_by(|a, b| a.0.cmp(&b.0));
            Json::Object(fields)
        }
        Json::Array(items) => Json::Array(items.iter().map(sorted).collect()),
        other => other.clone(),
    }
}

pub fn encode(kind: &str, body: &Json, seq: i64) -> Result<Vec<u8>, &'static str> {
    encode_at(kind, body, seq, unix_time())
}

pub fn encode_at(kind: &str, body: &Json, seq: i64, now: i64) -> Result<Vec<u8>, &'static str> {
    if !TYPES.contains(&kind) {
        return Err("unsupported control type");
    }
    if !matches!(body, Json::Object(_)) || seq < 0 {
        return Err("invalid control envelope");
    }
    let mut envelope = Json::object();
    envelope
        .set("schema", SCHEMA)
        .set("type", kind)
        .set("id", hex(&random::<16>()))
        .set("seq", seq)
        .set("ts", now)
        .set("body", body.clone());
    let raw = sorted(&envelope).dump().into_bytes();
    if raw.len() > MAX_ENVELOPE {
        return Err("control envelope is too large");
    }
    Ok(raw)
}

pub fn decode(raw: &[u8]) -> Result<Envelope, &'static str> {
    decode_at(raw, unix_time())
}

pub fn decode_at(raw: &[u8], now: i64) -> Result<Envelope, &'static str> {
    if raw.len() > MAX_ENVELOPE {
        return Err("control envelope is too large");
    }
    let text = std::str::from_utf8(raw).map_err(|_| "invalid control JSON")?;
    let value = Json::parse(text).map_err(|_| "invalid control JSON")?;
    let Json::Object(fields) = &value else { return Err("invalid control envelope fields") };
    let names = ["schema", "type", "id", "seq", "ts", "body"];
    if fields.len() != names.len() || names.iter().any(|name| value.get(name).is_none()) {
        return Err("invalid control envelope fields");
    }
    let kind = value.get("type").and_then(Json::as_str).unwrap_or("");
    if value.get("schema") != Some(&Json::Int(SCHEMA)) || !TYPES.contains(&kind) {
        return Err("unsupported control envelope");
    }
    let id = value.get("id").and_then(Json::as_str).filter(|id| (1..=64).contains(&id.chars().count()));
    let id = id.ok_or("invalid control message id")?;
    let Some(&Json::Int(seq @ 0..)) = value.get("seq") else { return Err("invalid control sequence") };
    let Some(&Json::Int(ts)) = value.get("ts") else { return Err("invalid control timestamp") };
    if now.abs_diff(ts) > CLOCK_SKEW as u64 {
        return Err("control timestamp outside tolerance");
    }
    match value.get("body") {
        Some(body @ Json::Object(_)) => {
            Ok(Envelope { kind: kind.to_string(), id: id.to_string(), seq, body: body.clone() })
        }
        _ => Err("invalid control body"),
    }
}

/// Bounded duplicate and stale-sequence filter for one control direction.
pub struct Inbox {
    ids: VecDeque<String>,
    last_seq: i64,
}

impl Default for Inbox {
    fn default() -> Self {
        Inbox { ids: VecDeque::new(), last_seq: -1 }
    }
}

impl Inbox {
    const MAX_IDS: usize = 256;

    pub fn accept(&mut self, envelope: &Envelope) -> bool {
        if envelope.seq <= self.last_seq || self.ids.contains(&envelope.id) {
            return false;
        }
        if self.ids.len() == Self::MAX_IDS {
            self.ids.pop_front();
        }
        self.ids.push_back(envelope.id.clone());
        self.last_seq = envelope.seq;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn envelopes_are_bounded_versioned_and_deduplicated() {
        let body = wsbuilder::obj! { "z" => 1, "a" => "ñ" };
        let raw = encode_at("Health", &body, 3, 1000).unwrap();
        assert!(std::str::from_utf8(&raw).unwrap().starts_with(r#"{"body":{"a":"ñ","z":1},"id":""#));
        let envelope = decode_at(&raw, 1120).unwrap();
        assert_eq!((envelope.kind.as_str(), envelope.seq), ("Health", 3));
        let mut inbox = Inbox::default();
        assert!(inbox.accept(&envelope) && !inbox.accept(&envelope));
        assert!(!inbox.accept(&Envelope { id: "other".into(), seq: 2, ..envelope.clone() }));
        assert!(!inbox.accept(&Envelope { seq: 9, ..envelope }));
    }

    #[test]
    fn invalid_envelopes_are_refused() {
        let empty = Json::object();
        let raw = encode_at("Health", &empty, 0, 1000).unwrap();
        assert!(decode_at(&raw, 1121).is_err() && decode_at(&raw, 879).is_err());
        assert!(encode("Nope", &empty, 0).is_err() && encode("Health", &empty, -1).is_err());
        assert!(encode("Health", &wsbuilder::obj! { "x" => "a".repeat(5000) }, 0).is_err());
        let text = String::from_utf8(raw).unwrap();
        for (from, to) in [("\"seq\":0", "\"seq\":true"), ("\"seq\":0", "\"seq\":0.0"), ("\"schema\":1", "\"schema\":2"),
                           ("Health", "Nope"), ("\"body\":{}", "\"body\":[]"), ("{\"body\"", "{\"extra\":1,\"body\"")] {
            assert!(text.contains(from));
            assert!(decode_at(text.replace(from, to).as_bytes(), 1000).is_err(), "{to}");
        }
        assert!(decode(b"\xff").is_err() && decode(b"[]").is_err() && decode(&[b' '; 5000]).is_err());
    }
}

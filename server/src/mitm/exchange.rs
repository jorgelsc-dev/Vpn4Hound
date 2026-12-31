//! One observed request or connection, as the panel shows it and as it is stored.

use std::time::Instant;

use wsbuilder::crypto::{base64_encode, hex};
use wsbuilder::{obj, Json};

use crate::files::{int, items, text, unix_now};
use crate::mitm::inflate;

pub type Headers = Vec<(String, String)>;

const SENSITIVE: [&str; 5] = ["authorization", "proxy-authorization", "cookie", "set-cookie", "x-api-key"];

/// Headers without credentials: these are never stored.
pub fn redacted(headers: &[(String, String)]) -> Headers {
    let hide = |name: &str| SENSITIVE.iter().any(|sensitive| name.eq_ignore_ascii_case(sensitive));
    headers.iter().map(|(name, value)| (name.clone(), if hide(name) { "<redacted>".into() } else { value.clone() })).collect()
}

pub fn header<'a>(headers: &'a [(String, String)], name: &str) -> &'a str {
    headers.iter().find(|(key, _)| key.eq_ignore_ascii_case(name)).map_or("", |(_, value)| value.as_str())
}

/// Counts the bytes of a message and keeps the first `limit`.
#[derive(Debug, Default, Clone)]
pub struct Body {
    pub limit: usize,
    pub total: u64,
    pub data: Vec<u8>,
}

impl Body {
    pub fn new(limit: usize) -> Body {
        Body { limit, ..Body::default() }
    }

    pub fn feed(&mut self, data: &[u8]) {
        self.total += data.len() as u64;
        let room = self.limit - self.data.len().min(self.limit);
        self.data.extend_from_slice(&data[..data.len().min(room)]);
    }
}

/// How the panel shows the kept part of a message of `total` bytes.
pub fn preview(data: &[u8], total: u64, encoding: &str) -> Json {
    let complete = data.len() as u64 == total;
    let decoded = if complete { inflate::body(data, encoding, data.len().max(65536) * 4) } else { None };
    let shown = decoded.as_deref().unwrap_or(data);
    obj! {
        "text" => String::from_utf8_lossy(shown).into_owned(),
        "hex" => shown.iter().map(|byte| hex(&[*byte])).collect::<Vec<_>>().join(" "),
        "base64" => base64_encode(shown), "bytes" => total as i64, "capturedBytes" => data.len() as i64,
        "truncated" => !complete, "decoded" => decoded.is_some(), "contentEncoding" => encoding,
    }
}

/// Consecutive bytes in one direction: `(sent by the client, bytes)`.
pub type Turn = (bool, u64);

#[derive(Debug, Clone)]
pub struct Exchange {
    started: Instant,
    /// Everything but bodies and turns.
    pub facts: Json,
    pub request_headers: Headers,
    pub response_headers: Headers,
    pub request: Body,
    pub response: Body,
    /// Order of the bytes of an encrypted connection, to read it later with a key log.
    pub turns: Vec<Turn>,
}

impl Exchange {
    pub fn new(method: &str, url: &str, mode: &str, limit: usize) -> Exchange {
        Exchange {
            started: Instant::now(),
            facts: obj! { "time" => unix_now(), "method" => method, "url" => url, "status" => Json::Null, "mode" => mode },
            request_headers: Vec::new(),
            response_headers: Vec::new(),
            request: Body::new(limit),
            response: Body::new(limit),
            turns: Vec::new(),
        }
    }

    pub fn body(&mut self, from_client: bool) -> &mut Body {
        if from_client { &mut self.request } else { &mut self.response }
    }

    pub fn finish(mut self, note: &str) -> Exchange {
        let duration = self.started.elapsed().as_millis() as i64;
        self.facts.set("upBytes", self.request.total as i64).set("downBytes", self.response.total as i64).set("durationMs", duration);
        if !note.is_empty() {
            self.facts.set("note", note);
        }
        self
    }

    /// Facts and headers.
    pub fn meta(&self) -> Json {
        let list = |headers: &Headers| {
            let pair = |(name, value): &(String, String)| Json::Array(vec![name.as_str().into(), value.as_str().into()]);
            Json::Array(headers.iter().map(pair).collect())
        };
        let mut meta = self.facts.clone();
        meta.set("requestHeaders", list(&self.request_headers)).set("responseHeaders", list(&self.response_headers));
        meta
    }

    pub fn detail(&self) -> Json {
        detail(self.meta(), &self.request.data, &self.response.data)
    }
}

/// Complete view from stored facts and bodies.
pub fn detail(mut meta: Json, request: &[u8], response: &[u8]) -> Json {
    for (headers, bytes, body, data) in
        [("requestHeaders", "upBytes", "requestBody", request), ("responseHeaders", "downBytes", "responseBody", response)]
    {
        let encoding = items(&meta, headers).iter().find(|pair| {
            pair.at(0).and_then(Json::as_str).is_some_and(|name| name.eq_ignore_ascii_case("content-encoding"))
        });
        let encoding = encoding.and_then(|pair| pair.at(1)).and_then(Json::as_str).unwrap_or("").to_string();
        let shown = preview(data, int(&meta, bytes, 0).max(0) as u64, &encoding);
        meta.set(body, shown);
    }
    meta
}

/// The fields a list needs, from stored facts.
pub fn summary(meta: Json, id: i64) -> Json {
    let Json::Object(fields) = meta else { return obj! { "id" => id } };
    let mut row = Json::Object(fields.into_iter().filter(|(name, _)| !name.ends_with("Headers")).collect());
    row.set("id", id);
    row
}

/// True when the client itself refused our certificate: it does not trust the CA, pins another, or needs its own.
pub fn is_rejected_by_client(row: &Json) -> bool {
    text(row, "errorStage") == "client_tls"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn details_hide_credentials_and_respect_the_limit() {
        let mut exchange = Exchange::new("GET", "http://a/", "HTTP", 4);
        exchange.request_headers = redacted(&[("Cookie".into(), "secret".into()), ("X".into(), "1".into())]);
        exchange.response.feed(b"hel");
        exchange.response.feed(b"lo");
        let detail = exchange.finish("done").detail();
        assert!(!detail.dump().contains("secret") && detail.dump().contains("<redacted>"));
        let body = detail.get("responseBody").unwrap();
        assert_eq!((text(body, "text"), text(body, "hex"), int(body, "bytes", 0)), ("hell", "68 65 6c 6c", 5));
        assert_eq!(body.get("truncated").and_then(Json::as_bool), Some(true));
        assert!(summary(detail, 7).get("requestHeaders").is_none());
    }
}

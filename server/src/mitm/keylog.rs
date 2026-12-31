//! Reads kept encrypted connections with the session keys that the client application exported (`SSLKEYLOGFILE`).
//! Nothing is guessed or forged, so applications that pin certificates can be read by whoever runs them. TLS 1.2
//! and 1.3 over TCP, with AES-GCM or ChaCha20-Poly1305.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use wsbuilder::aead::{Aead, AeadAlg};
use wsbuilder::crypto::hex;
use wsbuilder::hash::{hkdf_expand_label, hmac, HashAlg};
use wsbuilder::{obj, Json};

use crate::files::{flag, home, read_limited, remove_if_exists, text, write_private};
use crate::mitm::exchange::{Exchange, Turn};
use crate::mitm::observe::Observer;
use crate::mitm::store::Stream;
use crate::Res;

pub const MAX_BYTES: usize = 5 * 1024 * 1024;
const MAX_SECRETS: usize = 100_000;
const LABELS: [&str; 5] =
    ["CLIENT_RANDOM", "CLIENT_HANDSHAKE_TRAFFIC_SECRET", "SERVER_HANDSHAKE_TRAFFIC_SECRET", "CLIENT_TRAFFIC_SECRET_0", "SERVER_TRAFFIC_SECRET_0"];

type Random = [u8; 32];
/// Secrets by the random of the client and the label.
pub type Secrets = BTreeMap<(Random, &'static str), Vec<u8>>;

fn path() -> PathBuf {
    home().join("keylog.txt")
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    let digits: Vec<u8> = text.chars().map(|c| c.to_digit(16).map(|digit| digit as u8)).collect::<Option<_>>()?;
    let (pairs, []) = digits.as_chunks::<2>() else { return None };
    Some(pairs.iter().map(|[high, low]| high << 4 | low).collect())
}

/// The valid lines; everything else is ignored.
pub fn parse(text: &str) -> Secrets {
    let entry = |line: &str| {
        let mut words = line.split_ascii_whitespace();
        let (label, random, secret, None) = (words.next()?, words.next()?, words.next()?, words.next()) else { return None };
        let label = LABELS.into_iter().find(|known| *known == label)?;
        let secret = unhex(secret).filter(|secret| (32..=64).contains(&secret.len()))?;
        Some(((unhex(random)?.try_into().ok()?, label), secret))
    };
    text.lines().filter_map(entry).collect()
}

pub fn load() -> Secrets {
    parse(&String::from_utf8_lossy(&read_limited(&path(), 32 * 1024 * 1024).unwrap_or_default()))
}

fn describe(secrets: &Secrets) -> Json {
    let mut randoms: Vec<_> = secrets.keys().map(|(random, _)| random).collect();
    randoms.dedup();
    obj! { "secrets" => secrets.len() as i64, "connections" => randoms.len() as i64 }
}

pub fn status() -> Json {
    describe(&load())
}

/// Adds the valid lines of `text` to the private file.
pub fn store(text: &str) -> Res<Json> {
    if text.len() > MAX_BYTES {
        return Err("Send a key log of at most 5 MiB.".into());
    }
    let added = parse(text);
    if added.is_empty() {
        return Err("No valid key log lines found (expected CLIENT_RANDOM or *_TRAFFIC_SECRET_* lines).".into());
    }
    let mut merged = load();
    merged.extend(added);
    if merged.len() > MAX_SECRETS {
        return Err("The key log on the server is full. Remove it first.".into());
    }
    let lines: String = merged.iter().map(|((random, label), secret)| format!("{label} {} {}\n", hex(random), hex(secret))).collect();
    write_private(&path(), lines.as_bytes()).map_err(|e| format!("Cannot store the key log: {e}"))?;
    Ok(describe(&merged))
}

pub fn clear() -> Res<()> {
    remove_if_exists(&path()).map_err(|e| format!("Cannot delete the key log: {e}"))
}

// ----------------------------------------------------------------- Records

struct Record<'a> {
    kind: u8,
    header: &'a [u8],
    body: &'a [u8],
    /// Offset in the stream where it ends.
    end: usize,
}

/// Complete records from the start of a stream.
fn records(stream: &[u8]) -> impl Iterator<Item = Record<'_>> {
    let mut at = 0;
    std::iter::from_fn(move || {
        let header = stream.get(at..at + 5)?;
        let size = usize::from(u16::from_be_bytes([header[3], header[4]]));
        let body = stream.get(at + 5..at + 5 + size)?;
        at += 5 + size;
        (matches!(header[0], 0x14..=0x17) && size <= 18432).then_some(Record { kind: header[0], header, body, end: at })
    })
}

/// The first handshake message if it is of `kind`.
fn hello(stream: &[u8], kind: u8) -> Option<&[u8]> {
    let first = records(stream).find(|record| record.kind != 0x14)?;
    (first.kind == 0x16 && first.body.len() > 40 && first.body[0] == kind).then_some(first.body)
}

/// Plaintext pieces with the offset where their record ended.
type Pieces = Vec<(usize, Vec<u8>)>;

struct Keys {
    aead: Aead,
    iv: [u8; 12],
}

impl Keys {
    fn new(algorithm: AeadAlg, key: &[u8], iv: &[u8]) -> Keys {
        let mut full = [0; 12];
        full[..iv.len()].copy_from_slice(iv);
        Keys { aead: Aead::new(algorithm, key), iv: full }
    }

    fn nonce(&self, sequence: u64) -> [u8; 12] {
        let mut nonce = self.iv;
        nonce[4..].iter_mut().zip(sequence.to_be_bytes()).for_each(|(byte, count)| *byte ^= count);
        nonce
    }
}

fn is_finished(mut handshake: &[u8]) -> bool {
    while let [kind, a, b, c, rest @ ..] = handshake {
        if *kind == 20 {
            return true;
        }
        handshake = rest.get(u32::from_be_bytes([0, *a, *b, *c]) as usize..).unwrap_or(&[]);
    }
    false
}

/// One direction of TLS 1.3. The handshake keys are used until its Finished message; without them the application
/// keys are tried on each record from their first use.
fn open13(stream: &[u8], secrets: [Option<&Vec<u8>>; 2], (algorithm, hash): (AeadAlg, HashAlg)) -> Pieces {
    let keys = secrets.map(|secret| {
        let expand = |label: &[u8], size| hkdf_expand_label(hash, secret.map_or(&[], Vec::as_slice), label, b"", size);
        secret.map(|_| Keys::new(algorithm, &expand(b"key", algorithm.key_len()), &expand(b"iv", 12)))
    });
    let (mut pieces, mut phase, mut sequence) = (Pieces::new(), 0, 0);
    for record in records(stream).filter(|record| record.kind == 0x17) {
        let opened = (phase..2).find_map(|candidate| {
            let number = if candidate == phase { sequence } else { 0 };
            let keys = keys[candidate].as_ref()?;
            Some((candidate, number, keys.aead.open(&keys.nonce(number), record.header, record.body)?))
        });
        let Some((candidate, number, mut inner)) = opened else {
            // Undecryptable handshake records come first; later it is a key update or a damaged record.
            if pieces.is_empty() { continue } else { break }
        };
        (phase, sequence) = (candidate, number + 1);
        inner.truncate(inner.iter().rposition(|byte| *byte != 0).map_or(0, |last| last + 1));
        match inner.pop() {
            Some(0x17) => pieces.push((record.end, inner)),
            Some(0x16) if phase == 0 && is_finished(&inner) => (phase, sequence) = (1, 0),
            Some(0x15) => break,
            _ => {}
        }
    }
    pieces
}

fn open12(stream: &[u8], keys: &Keys, algorithm: AeadAlg) -> Pieces {
    let is_chacha = matches!(algorithm, AeadAlg::ChaCha20Poly1305);
    let (mut pieces, mut sequence) = (Pieces::new(), None);
    for record in records(stream) {
        if record.kind == 0x14 {
            sequence = Some(0u64);
            continue;
        }
        let Some(number) = &mut sequence else { continue };
        let explicit = if is_chacha { 0 } else { 8 };
        if record.body.len() < explicit + 16 {
            break;
        }
        let (head, sealed) = record.body.split_at(explicit);
        let mut nonce = keys.nonce(*number);
        if !is_chacha {
            nonce[4..].copy_from_slice(head);
        }
        let size = (sealed.len() - 16) as u16;
        let about = [&number.to_be_bytes()[..], &record.header[..3], &size.to_be_bytes()].concat();
        let Some(plain) = keys.aead.open(&nonce, &about, sealed) else { break };
        *number += 1;
        if record.kind == 0x17 {
            pieces.push((record.end, plain));
        }
    }
    pieces
}

/// The key derivation of TLS 1.2 (RFC 5246, section 5).
fn prf(hash: HashAlg, secret: &[u8], label: &[u8], seed: &[u8], size: usize) -> Vec<u8> {
    let seed = [label, seed].concat();
    let (mut output, mut link) = (Vec::new(), seed.clone());
    while output.len() < size {
        link = hmac(hash, secret, &link);
        output.extend(hmac(hash, secret, &[&link[..], &seed].concat()));
    }
    output.truncate(size);
    output
}

fn suite(code: u16) -> Option<(&'static str, AeadAlg, HashAlg)> {
    use AeadAlg::{Aes128Gcm, Aes256Gcm, ChaCha20Poly1305};
    use HashAlg::{Sha256, Sha384};
    Some(match code {
        0x1301 => ("TLS_AES_128_GCM_SHA256", Aes128Gcm, Sha256),
        0x1302 => ("TLS_AES_256_GCM_SHA384", Aes256Gcm, Sha384),
        0x1303 => ("TLS_CHACHA20_POLY1305_SHA256", ChaCha20Poly1305, Sha256),
        0xC02B => ("ECDHE_ECDSA_AES_128_GCM_SHA256", Aes128Gcm, Sha256),
        0xC02F => ("ECDHE_RSA_AES_128_GCM_SHA256", Aes128Gcm, Sha256),
        0xC02C => ("ECDHE_ECDSA_AES_256_GCM_SHA384", Aes256Gcm, Sha384),
        0xC030 => ("ECDHE_RSA_AES_256_GCM_SHA384", Aes256Gcm, Sha384),
        0xCCA8 => ("ECDHE_RSA_CHACHA20_POLY1305", ChaCha20Poly1305, Sha256),
        0xCCA9 => ("ECDHE_ECDSA_CHACHA20_POLY1305", ChaCha20Poly1305, Sha256),
        0x009C => ("RSA_AES_128_GCM_SHA256", Aes128Gcm, Sha256),
        0x009D => ("RSA_AES_256_GCM_SHA384", Aes256Gcm, Sha384),
        _ => return None,
    })
}

struct Opened {
    is_tls13: bool,
    suite: &'static str,
    client: Pieces,
    server: Pieces,
}

fn is_tls13(server_hello: &[u8], mut at: usize) -> bool {
    let word = |at: usize| Some(usize::from(u16::from_be_bytes([*server_hello.get(at)?, *server_hello.get(at + 1)?])));
    while let (Some(kind), Some(size)) = (word(at), word(at + 2)) {
        if kind == 43 {
            return word(at + 4) == Some(0x0304);
        }
        at += 4 + size;
    }
    false
}

fn open(client: &[u8], server: &[u8], secrets: &Secrets) -> Res<Opened> {
    let (Some(ask), Some(answer)) = (hello(client, 1), hello(server, 2)) else {
        return Err("The kept bytes do not start with a TLS hello in both directions (not TLS, or kept from the middle).".into());
    };
    let random: Random = ask[6..38].try_into().unwrap_or_default();
    let session = 39 + usize::from(answer[38]);
    let code = answer.get(session..session + 2).map_or(0, |code| u16::from_be_bytes([code[0], code[1]]));
    let (name, algorithm, hash) =
        suite(code).ok_or_else(|| format!("Cipher suite 0x{code:04x} is not supported (only AES-GCM and ChaCha20-Poly1305)."))?;
    let secret = |label: &'static str| secrets.get(&(random, label));
    let missing = || {
        let id = hex(&random[..4]);
        format!("The key log has no secrets for this connection (client random {id}…). Upload the log that the client application wrote for this session.")
    };
    let is_tls13 = is_tls13(answer, session + 5);
    let (client, server) = if is_tls13 {
        let (sent, received) = (secret("CLIENT_TRAFFIC_SECRET_0"), secret("SERVER_TRAFFIC_SECRET_0"));
        if sent.or(received).is_none() {
            return Err(missing());
        }
        (
            open13(client, [secret("CLIENT_HANDSHAKE_TRAFFIC_SECRET"), sent], (algorithm, hash)),
            open13(server, [secret("SERVER_HANDSHAKE_TRAFFIC_SECRET"), received], (algorithm, hash)),
        )
    } else {
        let master = secret("CLIENT_RANDOM").ok_or_else(missing)?;
        let iv = if matches!(algorithm, AeadAlg::ChaCha20Poly1305) { 12 } else { 4 };
        let key = algorithm.key_len();
        let block = prf(hash, master, b"key expansion", &[&answer[6..38], &random].concat(), 2 * (key + iv));
        let (keys, ivs) = block.split_at(2 * key);
        (
            open12(client, &Keys::new(algorithm, &keys[..key], &ivs[..iv]), algorithm),
            open12(server, &Keys::new(algorithm, &keys[key..], &ivs[iv..]), algorithm),
        )
    };
    if client.is_empty() && server.is_empty() {
        return Err("The records could not be authenticated: the key log is from another session, or the kept bytes are incomplete.".into());
    }
    Ok(Opened { is_tls13, suite: name, client, server })
}

/// Both directions in the order in which they passed. Pieces beyond the recorded turns alternate, client first.
fn in_order(turns: &[Turn], client: &Pieces, server: &Pieces) -> Vec<(bool, Vec<u8>)> {
    let mut keyed = Vec::new();
    for (from_client, pieces) in [(true, client), (false, server)] {
        let mut seen = 0;
        let mut limits = Vec::new();
        for (index, (_, bytes)) in turns.iter().enumerate().filter(|(_, turn)| turn.0 == from_client) {
            seen += *bytes as usize;
            limits.push((seen, index));
        }
        for (position, (end, piece)) in pieces.iter().enumerate() {
            let key = match limits.iter().find(|(limit, _)| limit >= end) {
                Some((_, turn)) => (*turn, *end),
                None => (turns.len(), position),
            };
            keyed.push(((key, !from_client), (from_client, piece.clone())));
        }
    }
    keyed.sort_by_key(|(key, _)| *key);
    keyed.into_iter().map(|(_, piece)| piece).collect()
}

fn total(pieces: &Pieces) -> i64 {
    pieces.iter().map(|(_, piece)| piece.len() as i64).sum()
}

/// Decrypts a stored connection and decodes its HTTP.
pub fn decrypt(stream: &Stream, secrets: &Secrets) -> Res<Json> {
    if secrets.is_empty() {
        return Err("No key log uploaded yet.".into());
    }
    if stream.client.is_empty() || stream.server.is_empty() {
        return Err("No encrypted bytes were kept for this connection. Turn on the retention of bodies before it happens.".into());
    }
    let opened = open(&stream.client, &stream.server, secrets)?;
    let found: Arc<Mutex<Vec<Exchange>>> = Arc::default();
    let results = found.clone();
    let emit = Box::new(move |exchange| results.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).push(exchange));
    let host = text(&stream.meta, "url").split_once("://").map_or("unknown", |(_, host)| host);
    let mut observer = Observer::new(emit, host.trim_end_matches(":443"), true, false, 65536);
    for (from_client, piece) in in_order(&stream.turns, &opened.client, &opened.server) {
        observer.feed(from_client, &piece);
    }
    observer.close();
    let exchanges: Vec<Json> = found.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).iter().map(Exchange::detail).collect();
    let mut preview = String::new();
    if exchanges.is_empty() {
        let start: Vec<u8> = opened.client.iter().take(3).flat_map(|(_, piece)| piece.iter().copied()).take(2048).collect();
        preview = String::from_utf8_lossy(&start).into_owned();
    }
    let sides = [("upBytes", &stream.client), ("downBytes", &stream.server)];
    let truncated = flag(&stream.meta, "truncated")
        || sides.iter().any(|(name, kept)| stream.meta.get(name).and_then(Json::as_i64).is_some_and(|bytes| bytes > kept.len() as i64));
    Ok(obj! {
        "version" => if opened.is_tls13 { "TLS 1.3" } else { "TLS 1.2" }, "suite" => opened.suite, "exchanges" => exchanges,
        "clientBytes" => total(&opened.client), "serverBytes" => total(&opened.server), "decoderNote" => observer.error,
        "truncated" => truncated, "preview" => preview,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::{int, items};
    use crate::testkit::{mode, Sandbox};
    use wsbuilder::crypto::base64_decode;

    /// Sessions recorded between Python and OpenSSL: TLS 1.3 with three requests, then TLS 1.2 with each cipher.
    fn sessions() -> Vec<(Stream, String)> {
        let saved = Json::parse(include_str!("testdata/keylog.json")).unwrap();
        let session = |saved: &Json| {
            let bytes = |name: &str| base64_decode(text(saved, name)).unwrap();
            let turns = items(saved, "turns").iter().map(|turn| (turn.at(0).unwrap().as_bool().unwrap(), turn.at(1).unwrap().as_i64().unwrap() as u64));
            let stream = Stream { meta: obj! { "url" => "tls://a.example:443" }, turns: turns.collect(), client: bytes("client"), server: bytes("server") };
            (stream, text(saved, "log").to_string())
        };
        saved.as_array().unwrap().iter().map(session).collect()
    }

    fn answers(result: &Json) -> Vec<(String, String)> {
        let answer = |row: &Json| (text(row, "url").to_string(), text(row.get("responseBody").unwrap(), "text").to_string());
        items(result, "exchanges").iter().map(answer).collect()
    }

    #[test]
    fn recorded_sessions_open() {
        let sessions = sessions();
        let result = |at: usize| decrypt(&sessions[at].0, &parse(&sessions[at].1)).unwrap();
        let expected = ["one", "two", "three"].map(|name| (format!("https://127.0.0.1/{name}"), format!("answer-for-{name}")));
        assert_eq!((text(&result(0), "version"), answers(&result(0))), ("TLS 1.3", expected.to_vec()));
        for (at, name) in [(1, "AES_256_GCM"), (2, "CHACHA20")] {
            let result = result(at);
            assert!(text(&result, "suite").contains(name) && text(&result, "version") == "TLS 1.2", "{}", result.dump());
            assert_eq!(answers(&result), [("https://127.0.0.1/hello".to_string(), "hello-from-origin".to_string())]);
        }
    }

    #[test]
    fn missing_pieces_are_explained() {
        let sessions = sessions();
        let (stream, log) = &sessions[0];
        let error = |stream: &Stream, log: &str| decrypt(stream, &parse(log)).unwrap_err();
        assert!(error(stream, "").contains("No key log") && error(stream, &sessions[1].1).contains("no secrets"));
        let part = |client: &[u8], server: &[u8]| Stream { meta: Json::object(), turns: vec![], client: client.into(), server: server.into() };
        assert!(error(&part(b"", b""), log).contains("No encrypted bytes") && error(&part(b"GET / HTTP/1.1\r\n\r\n", &stream.server), log).contains("TLS hello"));
        // Without the handshake secrets the application data still opens.
        let only: String = log.lines().filter(|line| !line.contains("HANDSHAKE")).map(|line| format!("{line}\n")).collect();
        assert_eq!(items(&decrypt(stream, &parse(&only)).unwrap(), "exchanges").len(), 3);
        // Damaged or cut streams never panic.
        for cut in (0..stream.server.len()).step_by(7) {
            let _ = decrypt(&part(&stream.client, &stream.server[..cut]), &parse(log));
            let mut damaged = stream.server.clone();
            damaged[cut] ^= 0x55;
            let _ = decrypt(&part(&stream.client, &damaged), &parse(log));
        }
    }

    #[test]
    fn order_follows_the_recorded_turns() {
        let (client, server) = (vec![(10, b"c1".to_vec()), (30, b"c2".to_vec())], vec![(20, b"s1".to_vec()), (40, b"s2".to_vec())]);
        let order = |turns: &[Turn]| in_order(turns, &client, &server).into_iter().map(|(_, piece)| String::from_utf8(piece).unwrap()).collect::<Vec<_>>();
        assert_eq!(order(&[(true, 10), (false, 20), (true, 20), (false, 20)]), ["c1", "s1", "c2", "s2"]);
        assert_eq!(order(&[]), ["c1", "s1", "c2", "s2"]);
        assert_eq!(order(&[(false, 20), (true, 30)])[..2], ["s1", "c1"]);
    }

    #[test]
    fn the_file_is_private_merged_and_only_has_key_lines() {
        let _sandbox = Sandbox::new();
        let first = format!("CLIENT_RANDOM {} {}", "ab".repeat(32), "cd".repeat(48));
        let second = format!("SERVER_TRAFFIC_SECRET_0 {} {}", "01".repeat(32), "02".repeat(32));
        assert_eq!(int(&store(&format!("not a key\n{first}\n$(rm -rf /)\n")).unwrap(), "secrets", 0), 1);
        assert_eq!(store(&second).unwrap().dump(), status().dump());
        assert_eq!((int(&status(), "connections", 0), mode(&path())), (2, 0o600));
        assert!(store("nothing").is_err() && store(&"x".repeat(MAX_BYTES + 1)).is_err());
        clear().unwrap();
        assert_eq!(int(&status(), "secrets", 9), 0);
    }
}

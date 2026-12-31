//! Hybrid post-quantum handshake (Noise_IK style) and AEAD transport.
//!
//! ```text
//! Msg1 (init): 1 | idx_i(4) | e_i(32) | ek_i ML-KEM-768(1184) | enc(s_i)(48) | enc(timestamp)(24)
//! Msg2 (resp): 2 | idx_r(4) | idx_i(4) | e_r(32) | ct ML-KEM-768(1088) | enc(empty)(16)
//! Data:        3 | receiver idx(4) | counter(8) | ciphertext+tag
//! ```
//!
//! Every handshake generates an ephemeral ML-KEM-768 pair (FIPS 203) besides the ephemeral X25519
//! ones. The ML-KEM secret is mixed into the key chain with the four DHs, so the transport keys
//! depend on both: recording traffic today and breaking X25519 later is not enough. `ek_i` and `ct`
//! enter the transcript hash. Peer authentication is still X25519 (classical). The classical v1
//! handshake (109-byte Msg1) is refused: there is no silent downgrade.

use std::collections::HashMap;
use std::fmt;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use wsbuilder::aead::ChaCha20Poly1305;
use wsbuilder::crypto::{base64_decode, base64_encode, hex};
use wsbuilder::ec::{x25519, x25519_shared, X25519_BASEPOINT};
use wsbuilder::hash::{hkdf_expand, hkdf_extract, HashAlg, Sha256};
use wsbuilder::mlkem::ML_KEM_768;

pub type Key = [u8; 32];

pub const PROTO: &[u8] = b"Vpn4hound_IK_25519+MLKEM768_ChaChaPoly_SHA256";
pub const MSG_INIT: u8 = 1;
pub const MSG_RESP: u8 = 2;
pub const MSG_DATA: u8 = 3;
pub const MSG_CTRL: u8 = 4;
pub const KEM_PUB_LEN: usize = 1184;
pub const KEM_CT_LEN: usize = 1088;
pub const INIT_LEN: usize = 1 + 4 + 32 + KEM_PUB_LEN + 48 + 24;
pub const RESP_LEN: usize = 1 + 4 + 4 + 32 + KEM_CT_LEN + 16;
pub const DATA_HDR: usize = 13;
/// Classical v1 Msg1, refused.
pub const LEGACY_INIT_LEN: usize = 1 + 4 + 32 + 48 + 24;
/// Header + AEAD tag + UDP + IPv4: path MTU needed = tunnel MTU + this.
pub const DATA_OVERHEAD: usize = DATA_HDR + 16 + 8 + 20;
pub const WINDOW: u64 = 2048;
pub const MAX_COUNTER: u64 = 1 << 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HandshakeError(pub &'static str);

impl fmt::Display for HandshakeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

impl std::error::Error for HandshakeError {}

type Res<T> = Result<T, HandshakeError>;

/// Why `respond` does not answer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Refused {
    Invalid(HandshakeError),
    /// Authentic, but not newer than the last one of its device: repeated by someone, or its clock went back.
    Late { peer: Key, behind: std::time::Duration },
}

impl From<HandshakeError> for Refused {
    fn from(error: HandshakeError) -> Refused {
        Refused::Invalid(error)
    }
}

/// Kernel randomness. Aborts if the kernel cannot provide it: keys must never come from anything weaker.
pub fn random<const N: usize>() -> [u8; N] {
    let mut out = [0u8; N];
    let mut filled = 0;
    while filled < N {
        // SAFETY: the pointer and length describe the unfilled tail of `out`.
        let got = unsafe { libc::getrandom(out[filled..].as_mut_ptr().cast(), N - filled, 0) };
        if got > 0 {
            filled += got as usize;
        } else if std::io::Error::last_os_error().raw_os_error() != Some(libc::EINTR) {
            panic!("the kernel random generator is unavailable");
        }
    }
    out
}

pub fn public_key(private: &Key) -> Key {
    x25519(private, &X25519_BASEPOINT)
}

/// `(private, public)`, both base64.
pub fn generate_keypair() -> (String, String) {
    let private = random::<32>();
    (base64_encode(&private), base64_encode(&public_key(&private)))
}

pub fn b64(raw: &[u8]) -> String {
    base64_encode(raw)
}

/// A 32-byte key from strict base64.
pub fn unb64(text: &str) -> Result<Key, String> {
    // Re-encoding rejects whitespace, missing padding and non-canonical text.
    base64_decode(text)
        .filter(|raw| base64_encode(raw) == text)
        .and_then(|raw| Key::try_from(raw).ok())
        .ok_or_else(|| "the key must be 32 bytes in base64".to_string())
}

/// Stable non-secret identifier derived from the device transport public key.
pub fn device_id(private: &Key) -> String {
    device_id_of_public(&public_key(private))
}

pub fn device_id_of_public(public: &Key) -> String {
    hex(&Sha256::digest(public))[..32].to_string()
}

fn hash(parts: &[&[u8]]) -> Key {
    let mut state = Sha256::new();
    for part in parts {
        state.update(part);
    }
    state.finalize()
}

fn kdf(ck: &Key, ikm: &[u8]) -> (Key, Key) {
    let prk = hkdf_extract(HashAlg::Sha256, ck, ikm);
    let out = hkdf_expand(HashAlg::Sha256, &prk, b"", 64);
    (out[..32].try_into().unwrap(), out[32..].try_into().unwrap())
}

/// Refuses low-order points (all-zero shared secret).
fn dh(private: &Key, public: &[u8]) -> Res<Key> {
    x25519_shared(private, public).ok_or(HandshakeError("invalid public key"))
}

fn nonce(counter: u64) -> [u8; 12] {
    let mut out = [0u8; 12];
    out[4..].copy_from_slice(&counter.to_le_bytes());
    out
}

fn seal(key: &Key, plaintext: &[u8], ad: &[u8]) -> Vec<u8> {
    let mut out = plaintext.to_vec();
    ChaCha20Poly1305::new(key).seal_in_place(&nonce(0), ad, &mut out);
    out
}

fn open(key: &Key, sealed: &[u8], ad: &[u8]) -> Res<Vec<u8>> {
    let mut out = sealed.to_vec();
    if ChaCha20Poly1305::new(key).open_in_place(&nonce(0), ad, &mut out) {
        Ok(out)
    } else {
        Err(HandshakeError("authentication failed"))
    }
}

const WORDS: usize = (WINDOW as usize / 64) * 2; // a power of two above the window, so words can be cleared lazily

/// Transport keys with a counter and an anti-replay window.
pub struct Session {
    pub local_idx: [u8; 4],
    pub remote_idx: [u8; 4],
    send: ChaCha20Poly1305,
    recv: ChaCha20Poly1305,
    counter: u64,
    next: u64, // highest authenticated counter + 1
    seen: [u64; WORDS],
    pub created: Instant,
}

impl Session {
    pub fn new(local_idx: [u8; 4], remote_idx: [u8; 4], send_key: &Key, recv_key: &Key) -> Session {
        Session {
            local_idx,
            remote_idx,
            send: ChaCha20Poly1305::new(send_key),
            recv: ChaCha20Poly1305::new(recv_key),
            counter: 0,
            next: 0,
            seen: [0; WORDS],
            created: Instant::now(),
        }
    }

    pub fn encrypt(&mut self, plaintext: &[u8]) -> Res<Vec<u8>> {
        self.encrypt_kind(plaintext, MSG_DATA)
    }

    pub fn encrypt_kind(&mut self, plaintext: &[u8], kind: u8) -> Res<Vec<u8>> {
        if kind != MSG_DATA && kind != MSG_CTRL {
            return Err(HandshakeError("invalid frame type"));
        }
        if self.counter >= MAX_COUNTER {
            return Err(HandshakeError("session exhausted, rekey required"));
        }
        let counter = self.counter;
        self.counter += 1;
        let mut header = [0u8; DATA_HDR];
        header[0] = kind;
        header[1..5].copy_from_slice(&self.remote_idx);
        header[5..].copy_from_slice(&counter.to_be_bytes());
        let mut body = Vec::with_capacity(plaintext.len() + 16);
        body.extend_from_slice(plaintext);
        self.send.seal_in_place(&nonce(counter), &header, &mut body);
        let mut out = Vec::with_capacity(DATA_HDR + body.len());
        out.extend_from_slice(&header);
        out.extend_from_slice(&body);
        Ok(out)
    }

    /// `(frame type, plaintext)` of a data or control frame.
    pub fn decrypt_frame(&mut self, msg: &[u8]) -> Res<(u8, Vec<u8>)> {
        if msg.len() < DATA_HDR + 16 || (msg[0] != MSG_DATA && msg[0] != MSG_CTRL) {
            return Err(HandshakeError("malformed packet"));
        }
        let counter = u64::from_be_bytes(msg[5..13].try_into().unwrap());
        if !self.fresh(counter) {
            return Err(HandshakeError("replay"));
        }
        let mut body = msg[DATA_HDR..].to_vec();
        if !self.recv.open_in_place(&nonce(counter), &msg[..DATA_HDR], &mut body) {
            return Err(HandshakeError("authentication failed"));
        }
        self.mark(counter); // only after authenticating, so garbage cannot advance the window
        Ok((msg[0], body))
    }

    pub fn decrypt(&mut self, msg: &[u8]) -> Res<Vec<u8>> {
        match self.decrypt_frame(msg)? {
            (MSG_DATA, plaintext) => Ok(plaintext),
            _ => Err(HandshakeError("expected a data frame")),
        }
    }

    fn slot(counter: u64) -> (usize, u64) {
        ((counter / 64) as usize % WORDS, 1 << (counter % 64))
    }

    fn fresh(&self, counter: u64) -> bool {
        if counter >= MAX_COUNTER || counter + WINDOW < self.next {
            return false;
        }
        let (word, bit) = Self::slot(counter);
        counter >= self.next || self.seen[word] & bit == 0
    }

    fn mark(&mut self, counter: u64) {
        if counter >= self.next {
            // Clear the words entered for the first time since the previous maximum.
            let first = if self.next == 0 { 0 } else { (self.next - 1) / 64 + 1 };
            let last = counter / 64;
            if last >= first {
                for word in 0..(last - first + 1).min(WORDS as u64) {
                    self.seen[((last - word) % WORDS as u64) as usize] = 0;
                }
            }
            self.next = counter + 1;
        }
        let (word, bit) = Self::slot(counter);
        self.seen[word] |= bit;
    }
}

/// Secrets of one handshake attempt.
struct Ephemeral {
    idx: [u8; 4],
    private: Key,
    kem_seed: [u8; 64],
    timestamp: u64,
}

struct Attempt {
    idx: [u8; 4],
    private: Key,
    kem_private: Vec<u8>,
    ck: Key,
    h: Key,
}

/// Nanoseconds since 1970.
pub fn clock() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64)
}

pub struct Initiator {
    private: Key,
    public: Key,
    server_public: Key,
    attempt: Option<Attempt>,
}

impl Initiator {
    pub fn new(private: Key, server_public: Key) -> Initiator {
        Initiator { public: public_key(&private), private, server_public, attempt: None }
    }

    pub fn create(&mut self) -> Res<Vec<u8>> {
        self.create_at(clock())
    }

    /// `timestamp` must be higher than in any earlier handshake of this device.
    pub fn create_at(&mut self, timestamp: u64) -> Res<Vec<u8>> {
        self.create_with(Ephemeral { idx: random(), private: random(), kem_seed: random(), timestamp })
    }

    fn create_with(&mut self, eph: Ephemeral) -> Res<Vec<u8>> {
        let e_pub = public_key(&eph.private);
        let (ek, kem_private) = ML_KEM_768.keygen_from_seed(&eph.kem_seed);
        let start = hash(&[PROTO]);
        let mut h = hash(&[&start, &self.server_public]);
        h = hash(&[&h, &e_pub]);
        h = hash(&[&h, &ek]);
        let (ck, k) = kdf(&start, &dh(&eph.private, &self.server_public)?);
        let enc_s = seal(&k, &self.public, &h);
        h = hash(&[&h, &enc_s]);
        let (ck, k) = kdf(&ck, &dh(&self.private, &self.server_public)?);
        let enc_t = seal(&k, &eph.timestamp.to_be_bytes(), &h);
        h = hash(&[&h, &enc_t]);
        let mut msg = Vec::with_capacity(INIT_LEN);
        msg.push(MSG_INIT);
        for part in [&eph.idx[..], &e_pub, &ek, &enc_s, &enc_t] {
            msg.extend_from_slice(part);
        }
        self.attempt = Some(Attempt { idx: eph.idx, private: eph.private, kem_private, ck, h });
        Ok(msg)
    }

    pub fn consume(&self, msg: &[u8]) -> Res<Session> {
        let attempt = self.attempt.as_ref().ok_or(HandshakeError("no handshake in progress"))?;
        if msg.len() != RESP_LEN || msg[0] != MSG_RESP || msg[5..9] != attempt.idx {
            return Err(HandshakeError("invalid response"));
        }
        let (e_r, ct, enc) = (&msg[9..41], &msg[41..41 + KEM_CT_LEN], &msg[41 + KEM_CT_LEN..]);
        let h = hash(&[&hash(&[&attempt.h, e_r]), ct]);
        let (ck, _) = kdf(&attempt.ck, &dh(&attempt.private, e_r)?);
        let (ck, _) = kdf(&ck, &dh(&self.private, e_r)?);
        // A modified ct yields a random secret, so `open` fails below.
        let shared = ML_KEM_768.decapsulate(&attempt.kem_private, ct).map_err(|_| HandshakeError("invalid response"))?;
        let (ck, k) = kdf(&ck, &shared);
        open(&k, enc, &h)?;
        let (send, recv) = kdf(&ck, b"");
        Ok(Session::new(attempt.idx, msg[1..5].try_into().unwrap(), &send, &recv))
    }
}

/// Outcome of a valid Msg1.
pub struct Accepted {
    pub reply: Vec<u8>,
    pub session: Session,
    pub peer: Key,
    pub timestamp: u64,
}

/// Processes Msg1. `peers` maps each authorized public key to the last timestamp seen (not modified).
pub fn respond(private: &Key, msg: &[u8], peers: &HashMap<Key, u64>) -> Result<Accepted, Refused> {
    if msg.first() == Some(&MSG_INIT) && msg.len() == LEGACY_INIT_LEN {
        return Err(HandshakeError("classical v1 handshake without ML-KEM refused: update the client").into());
    }
    if msg.len() != INIT_LEN || msg[0] != MSG_INIT {
        return Err(HandshakeError("malformed init").into());
    }
    let (idx_i, e_i, ek) = (&msg[1..5], &msg[5..37], &msg[37..37 + KEM_PUB_LEN]);
    let (enc_s, enc_t) = msg[37 + KEM_PUB_LEN..].split_at(48);
    let start = hash(&[PROTO]);
    let mut h = hash(&[&start, &public_key(private)]);
    h = hash(&[&h, e_i]);
    h = hash(&[&h, ek]);
    let (ck, k) = kdf(&start, &dh(private, e_i)?);
    let peer = Key::try_from(open(&k, enc_s, &h)?).map_err(|_| HandshakeError("malformed init"))?;
    let last = *peers.get(&peer).ok_or(HandshakeError("unauthorized peer"))?;
    h = hash(&[&h, enc_s]);
    let (ck, k) = kdf(&ck, &dh(private, &peer)?);
    let stamp = open(&k, enc_t, &h)?;
    let timestamp = u64::from_be_bytes(stamp.try_into().map_err(|_| HandshakeError("malformed init"))?);
    if timestamp <= last {
        return Err(Refused::Late { peer, behind: std::time::Duration::from_nanos(last - timestamp) });
    }
    h = hash(&[&h, enc_t]);
    // Only after authenticating the peer: anonymous Msg1 cannot trigger the ML-KEM cost.
    let (shared, ct) =
        ML_KEM_768.encapsulate_with(ek, &random()).map_err(|_| HandshakeError("invalid ML-KEM key"))?;
    let e_private: Key = random();
    let e_r = public_key(&e_private);
    h = hash(&[&hash(&[&h, &e_r]), &ct]);
    let (ck, _) = kdf(&ck, &dh(&e_private, e_i)?);
    let (ck, _) = kdf(&ck, &dh(&e_private, &peer)?);
    let (ck, k) = kdf(&ck, &shared);
    let idx_r: [u8; 4] = random();
    let mut reply = Vec::with_capacity(RESP_LEN);
    reply.push(MSG_RESP);
    for part in [&idx_r[..], idx_i, &e_r, &ct, &seal(&k, b"", &h)] {
        reply.extend_from_slice(part);
    }
    let (recv, send) = kdf(&ck, b"");
    Ok(Accepted { reply, session: Session::new(idx_r, idx_i.try_into().unwrap(), &send, &recv), peer, timestamp })
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Pair {
        client: Initiator,
        server: Key,
        peers: HashMap<Key, u64>,
    }

    fn pair() -> Pair {
        let (server, private) = (random(), random());
        Pair {
            client: Initiator::new(private, public_key(&server)),
            server,
            peers: HashMap::from([(public_key(&private), 0)]),
        }
    }

    fn sessions() -> (Session, Session) {
        let mut p = pair();
        let accepted = respond(&p.server, &p.client.create().unwrap(), &p.peers).unwrap();
        (p.client.consume(&accepted.reply).unwrap(), accepted.session)
    }

    #[test]
    fn roundtrip_both_directions_and_frame_types() {
        let (mut client, mut server) = sessions();
        assert_eq!(server.decrypt(&client.encrypt(b"hello").unwrap()).unwrap(), b"hello");
        assert_eq!(client.decrypt(&server.encrypt(b"").unwrap()).unwrap(), b"");
        let control = client.encrypt_kind(b"{}", MSG_CTRL).unwrap();
        assert_eq!(server.decrypt_frame(&control).unwrap(), (MSG_CTRL, b"{}".to_vec()));
        assert!(server.decrypt(&client.encrypt_kind(b"{}", MSG_CTRL).unwrap()).is_err());
        assert!(client.encrypt_kind(b"", MSG_INIT).is_err());
    }

    #[test]
    fn replay_and_tampering_are_refused() {
        let (mut client, mut server) = sessions();
        let good = client.encrypt(b"x").unwrap();
        for position in 0..good.len() {
            let mut bad = good.clone();
            bad[position] ^= 1;
            assert!(server.decrypt(&bad).is_err(), "byte {position}");
        }
        server.decrypt(&good).unwrap();
        assert_eq!(server.decrypt(&good).unwrap_err(), HandshakeError("replay"));
        for short in [&b""[..], b"\x03", &[3; 28]] {
            assert!(server.decrypt(short).is_err());
        }
    }

    #[test]
    fn window_matches_a_reference_model() {
        let (mut client, mut server) = sessions();
        let frames: Vec<_> = (0..12_000).map(|_| client.encrypt(b"").unwrap()).collect();
        let (mut seen, mut max, mut state) = (std::collections::HashSet::new(), -1i64, 7u64);
        for step in 0..40_000usize {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let jump = if step % 97 == 0 { 5000 } else { 200 };
            let center = (step / 5) as u64 + (state >> 33) % jump;
            let counter = center.saturating_sub((state >> 20) % 2300).min(11_999) as i64;
            let expected = counter + WINDOW as i64 > max && !seen.contains(&counter);
            assert_eq!(server.decrypt(&frames[counter as usize]).is_ok(), expected, "step {step} counter {counter}");
            if expected {
                seen.insert(counter);
                max = max.max(counter);
            }
        }
    }

    #[test]
    fn huge_counters_cannot_overflow_the_window() {
        let (_, mut server) = sessions();
        let mut frame = vec![MSG_DATA; 40];
        frame[5..13].copy_from_slice(&u64::MAX.to_be_bytes());
        assert_eq!(server.decrypt(&frame).unwrap_err(), HandshakeError("replay"));
    }

    #[test]
    fn unknown_peers_repeated_and_legacy_handshakes_are_refused() {
        let mut p = pair();
        let msg = p.client.create().unwrap();
        assert_eq!((msg.len(), INIT_LEN, RESP_LEN), (1293, 1293, 1145));
        let accepted = respond(&p.server, &msg, &p.peers).unwrap();
        assert_eq!(accepted.reply.len(), RESP_LEN);
        p.peers.insert(accepted.peer, accepted.timestamp);
        assert_eq!(respond(&p.server, &msg, &p.peers).err(), Some(Refused::Late { peer: accepted.peer, behind: std::time::Duration::ZERO }));
        assert_eq!(respond(&p.server, &msg, &HashMap::new()).err(), Some(HandshakeError("unauthorized peer").into()));
        assert!(respond(&random(), &msg, &p.peers).is_err());
        let legacy = respond(&p.server, &[MSG_INIT; LEGACY_INIT_LEN], &p.peers).err().unwrap();
        assert!(matches!(legacy, Refused::Invalid(error) if error.0.contains("v1")));
        assert!(respond(&p.server, b"", &p.peers).is_err());
    }

    #[test]
    fn tampering_with_the_ml_kem_parts_is_detected() {
        let mut p = pair();
        let mut msg = p.client.create().unwrap();
        msg[100] ^= 1;
        assert!(respond(&p.server, &msg, &p.peers).is_err());
        let first = p.client.create().unwrap();
        let second = p.client.create().unwrap();
        assert_ne!(first[37..37 + KEM_PUB_LEN], second[37..37 + KEM_PUB_LEN]);
        let stale = respond(&p.server, &first, &p.peers).unwrap().reply;
        assert!(p.client.consume(&stale).is_err());
        let reply = respond(&p.server, &second, &p.peers).unwrap().reply;
        for position in [1, 9, 41, 41 + KEM_CT_LEN - 1, RESP_LEN - 1] {
            let mut bad = reply.clone();
            bad[position] ^= 1;
            // idx_r (position 1) is not authenticated by Msg2; the data frames would simply not match.
            assert_eq!(p.client.consume(&bad).is_err(), position != 1, "byte {position}");
        }
        assert!(p.client.consume(&reply).is_ok());
    }

    #[test]
    fn keys_are_strict_base64() {
        let (private, public) = generate_keypair();
        assert_eq!(b64(&public_key(&unb64(&private).unwrap())), public);
        for bad in ["", "AAAA", "fake", &private[..43], &format!("{private}\n")] {
            assert!(unb64(bad).is_err(), "{bad:?}");
        }
    }

    /// Generated with the original Python implementation (`cryptography` 51): same wire format.
    #[test]
    fn known_answer_from_the_python_implementation() {
        let kat = wsbuilder::Json::parse(include_str!("../tests/handshake.json")).unwrap();
        let bytes = |name: &str| base64_decode(kat.get(name).unwrap().as_str().unwrap()).unwrap();
        let mut client = Initiator::new(bytes("client").try_into().unwrap(), bytes("server_public").try_into().unwrap());
        let msg = client
            .create_with(Ephemeral {
                idx: bytes("idx").try_into().unwrap(),
                private: bytes("ephemeral").try_into().unwrap(),
                kem_seed: bytes("kem_seed").try_into().unwrap(),
                timestamp: kat.get("timestamp").unwrap().as_i64().unwrap() as u64,
            })
            .unwrap();
        assert_eq!(msg, bytes("init"));
        let mut session = client.consume(&bytes("response")).unwrap();
        assert_eq!(session.encrypt(b"from client").unwrap(), bytes("client_frame"));
        assert_eq!(session.decrypt(&bytes("server_frame")).unwrap(), b"from server");
        assert_eq!(device_id(&bytes("client").try_into().unwrap()), kat.get("device_id").unwrap().as_str().unwrap());
    }
}

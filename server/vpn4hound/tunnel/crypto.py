"""Handshake híbrido post-cuántico tipo Noise_IK + transporte AEAD. Solo primitivas de `cryptography`.

Msg1 (init): 1 | idx_i(4) | e_i(32) | ek_i ML-KEM-768(1184) | enc(s_i)(48) | enc(timestamp)(24)
Msg2 (resp): 2 | idx_r(4) | idx_i(4) | e_r(32) | ct ML-KEM-768(1088) | enc(empty)(16)
Data:        3 | idx_receptor(4) | contador(8) | ciphertext+tag

Cada handshake genera un par ML-KEM-768 efímero (FIPS 203) además de los X25519 efímeros. El secreto
ML-KEM se mezcla en la cadena de claves junto con los cuatro DH, de modo que las claves de transporte
dependen de los dos: grabar el tráfico hoy y romper X25519 con un ordenador cuántico no basta para
descifrarlo. ek_i y ct entran en el hash de transcripción (los autentica el DH estático-estático de
enc(timestamp) y la confirmación de Msg2). La autenticación de los peers sigue siendo X25519 (clásica).
El handshake clásico v1 (Msg1 de 109 bytes) se rechaza: no hay degradación silenciosa.
"""
import base64
import hashlib
import os
import struct
import time

from cryptography.exceptions import UnsupportedAlgorithm
from cryptography.hazmat.primitives import hashes
from cryptography.hazmat.primitives.asymmetric.mlkem import MLKEM768PrivateKey, MLKEM768PublicKey
from cryptography.hazmat.primitives.asymmetric.x25519 import X25519PrivateKey, X25519PublicKey
from cryptography.hazmat.primitives.ciphers.aead import ChaCha20Poly1305
from cryptography.hazmat.primitives.kdf.hkdf import HKDF

PROTO = b"Vpn4hound_IK_25519+MLKEM768_ChaChaPoly_SHA256"
KEM = "ML-KEM-768"
MSG_INIT, MSG_RESP, MSG_DATA, MSG_CTRL = 1, 2, 3, 4
KEM_PUB_LEN, KEM_CT_LEN = 1184, 1088
INIT_LEN, RESP_LEN, DATA_HDR = 1 + 4 + 32 + KEM_PUB_LEN + 48 + 24, 1 + 4 + 4 + 32 + KEM_CT_LEN + 16, 13
LEGACY_INIT_LEN, LEGACY_RESP_LEN = 1 + 4 + 32 + 48 + 24, 1 + 4 + 4 + 32 + 16  # v1 clásico, rechazado
WINDOW = 2048
MAX_COUNTER = 2**60
HANDSHAKE_SKEW_NS = 120 * 10**9  # explicit clock tolerance for Msg1 timestamps (±120 s)


class HandshakeError(Exception):
    pass


def require_pq() -> None:
    """Falla al arrancar, no en el primer handshake, si `cryptography`/OpenSSL no traen ML-KEM."""
    try:
        MLKEM768PrivateKey.generate()
    except (UnsupportedAlgorithm, AttributeError) as exc:
        raise RuntimeError("ML-KEM-768 no disponible: se requiere cryptography>=47 con OpenSSL 3.5+ "
                           "(handshake post-cuántico obligatorio)") from exc


def generate_keypair() -> tuple[str, str]:
    k = X25519PrivateKey.generate()
    return b64(k.private_bytes_raw()), b64(k.public_key().public_bytes_raw())


def public_from_private(priv_b64: str) -> str:
    return b64(X25519PrivateKey.from_private_bytes(unb64(priv_b64)).public_key().public_bytes_raw())


def device_id_from_public(pub_b64: str) -> str:
    """Stable non-secret identifier derived from a peer transport public key."""
    return hashlib.sha256(unb64(pub_b64)).hexdigest()[:32]


def b64(raw: bytes) -> str:
    return base64.b64encode(raw).decode()


def unb64(text: str) -> bytes:
    raw = base64.b64decode(text, validate=True)
    if len(raw) != 32:
        raise ValueError("la clave debe tener 32 bytes")
    return raw


def _hash(*parts: bytes) -> bytes:
    h = hashlib.sha256()
    for p in parts:
        h.update(p)
    return h.digest()


def _kdf(ck: bytes, ikm: bytes, n: int = 2) -> list[bytes]:
    out = HKDF(hashes.SHA256(), 32 * n, ck, b"").derive(ikm)
    return [out[i * 32:(i + 1) * 32] for i in range(n)]


def _dh(priv: bytes, pub: bytes) -> bytes:
    shared = X25519PrivateKey.from_private_bytes(priv).exchange(X25519PublicKey.from_public_bytes(pub))
    if shared == bytes(32):  # punto de orden bajo
        raise HandshakeError("clave pública inválida")
    return shared


def _nonce(counter: int) -> bytes:
    return b"\0\0\0\0" + struct.pack("<Q", counter)


def _seal(key: bytes, counter: int, pt: bytes, ad: bytes) -> bytes:
    return ChaCha20Poly1305(key).encrypt(_nonce(counter), pt, ad)


def _open(key: bytes, counter: int, ct: bytes, ad: bytes) -> bytes:
    try:
        return ChaCha20Poly1305(key).decrypt(_nonce(counter), ct, ad)
    except Exception as exc:
        raise HandshakeError("autenticación fallida") from exc


class Session:
    """Claves de transporte con contador y ventana anti-replay."""

    def __init__(self, local_idx: bytes, remote_idx: bytes, send_key: bytes, recv_key: bytes):
        self.local_idx, self.remote_idx = local_idx, remote_idx
        self._send, self._recv = ChaCha20Poly1305(send_key), ChaCha20Poly1305(recv_key)
        self._counter = 0
        self._max, self._bits = -1, 0
        self.created = time.monotonic()

    def encrypt(self, plaintext: bytes, kind: int = MSG_DATA) -> bytes:
        if kind not in (MSG_DATA, MSG_CTRL):
            raise HandshakeError("tipo de frame inválido")
        if self._counter >= MAX_COUNTER:
            raise HandshakeError("sesión agotada, requiere rekey")
        c, self._counter = self._counter, self._counter + 1
        hdr = bytes([kind]) + self.remote_idx + struct.pack(">Q", c)
        return hdr + self._send.encrypt(_nonce(c), plaintext, hdr)

    def decrypt_frame(self, msg: bytes) -> tuple[int, bytes]:
        if len(msg) < DATA_HDR + 16 or msg[0] not in (MSG_DATA, MSG_CTRL):
            raise HandshakeError("paquete malformado")
        c = struct.unpack(">Q", msg[5:13])[0]
        if not self._fresh(c):
            raise HandshakeError("replay")
        try:
            pt = self._recv.decrypt(_nonce(c), msg[DATA_HDR:], msg[:DATA_HDR])
        except Exception as exc:
            raise HandshakeError("autenticación fallida") from exc
        self._mark(c)  # solo tras autenticar, para que basura no avance la ventana
        return msg[0], pt

    def decrypt(self, msg: bytes) -> bytes:
        kind, plaintext = self.decrypt_frame(msg)
        if kind != MSG_DATA:
            raise HandshakeError("se esperaba un frame de datos")
        return plaintext

    def _fresh(self, c: int) -> bool:
        if c + WINDOW <= self._max:
            return False
        return c > self._max or not (self._bits >> (self._max - c)) & 1

    def _mark(self, c: int) -> None:
        if c > self._max:
            self._bits = ((self._bits << (c - self._max)) | 1) & ((1 << WINDOW) - 1)
            self._max = c
        else:
            self._bits |= 1 << (self._max - c)


class Initiator:
    def __init__(self, priv: bytes, server_pub: bytes):
        self.priv = priv
        self.pub = X25519PrivateKey.from_private_bytes(priv).public_key().public_bytes_raw()
        self.server_pub = server_pub

    def create(self) -> bytes:
        self.idx = os.urandom(4)
        e = X25519PrivateKey.generate()
        self.e_priv, e_pub = e.private_bytes_raw(), e.public_key().public_bytes_raw()
        self.kem = MLKEM768PrivateKey.generate()
        ek = self.kem.public_key().public_bytes_raw()
        h = _hash(_hash(PROTO), self.server_pub)
        h = _hash(h, e_pub)
        h = _hash(h, ek)
        ck, k = _kdf(_hash(PROTO), _dh(self.e_priv, self.server_pub))
        enc_s = _seal(k, 0, self.pub, h)
        h = _hash(h, enc_s)
        ck, k = _kdf(ck, _dh(self.priv, self.server_pub))
        enc_t = _seal(k, 0, struct.pack(">Q", time.time_ns()), h)
        self._ck, self._h = ck, _hash(h, enc_t)
        return bytes([MSG_INIT]) + self.idx + e_pub + ek + enc_s + enc_t

    def consume(self, msg: bytes) -> Session:
        if len(msg) != RESP_LEN or msg[0] != MSG_RESP or msg[5:9] != self.idx:
            raise HandshakeError("respuesta inválida")
        idx_r, e_r, ct, enc = msg[1:5], msg[9:41], msg[41:41 + KEM_CT_LEN], msg[41 + KEM_CT_LEN:]
        h = _hash(_hash(self._h, e_r), ct)
        ck, = _kdf(self._ck, _dh(self.e_priv, e_r), 1)
        ck, = _kdf(ck, _dh(self.priv, e_r), 1)
        ck, k = _kdf(ck, self.kem.decapsulate(ct))  # ct alterado -> secreto aleatorio -> _open falla
        _open(k, 0, enc, h)
        send, recv = _kdf(ck, b"")
        return Session(self.idx, idx_r, send, recv)


def respond(priv: bytes, msg: bytes, peers: dict[bytes, int], now_ns: int | None = None):
    """Procesa Msg1. `peers` mapea clave pública autorizada -> último timestamp visto.
    Devuelve (Msg2, Session, clave_pública_del_peer, timestamp). No muta `peers`."""
    if msg[:1] == bytes([MSG_INIT]) and len(msg) == LEGACY_INIT_LEN:
        raise HandshakeError("handshake clásico v1 sin ML-KEM rechazado: actualiza el cliente")
    if len(msg) != INIT_LEN or msg[0] != MSG_INIT:
        raise HandshakeError("init malformado")
    pub = X25519PrivateKey.from_private_bytes(priv).public_key().public_bytes_raw()
    idx_i, e_i, ek = msg[1:5], msg[5:37], msg[37:37 + KEM_PUB_LEN]
    enc_s, enc_t = msg[37 + KEM_PUB_LEN:85 + KEM_PUB_LEN], msg[85 + KEM_PUB_LEN:]
    h = _hash(_hash(_hash(_hash(PROTO), pub), e_i), ek)
    ck, k = _kdf(_hash(PROTO), _dh(priv, e_i))
    s_i = _open(k, 0, enc_s, h)
    if s_i not in peers:
        raise HandshakeError("peer no autorizado")
    h = _hash(h, enc_s)
    ck, k = _kdf(ck, _dh(priv, s_i))
    ts = struct.unpack(">Q", _open(k, 0, enc_t, h))[0]
    if abs((time.time_ns() if now_ns is None else now_ns) - ts) > HANDSHAKE_SKEW_NS:
        raise HandshakeError("handshake fuera de ventana")
    if ts <= peers[s_i]:
        raise HandshakeError("handshake repetido")
    h = _hash(h, enc_t)
    try:  # solo tras autenticar al peer: el coste ML-KEM no queda expuesto a Msg1 anónimos
        shared, ct = MLKEM768PublicKey.from_public_bytes(ek).encapsulate()
    except ValueError as exc:
        raise HandshakeError("clave ML-KEM inválida") from exc
    e = X25519PrivateKey.generate()
    e_priv, e_r = e.private_bytes_raw(), e.public_key().public_bytes_raw()
    h = _hash(_hash(h, e_r), ct)
    ck, = _kdf(ck, _dh(e_priv, e_i), 1)
    ck, = _kdf(ck, _dh(e_priv, s_i), 1)
    ck, k = _kdf(ck, shared)
    idx_r = os.urandom(4)
    reply = bytes([MSG_RESP]) + idx_r + idx_i + e_r + ct + _seal(k, 0, b"", h)
    recv, send = _kdf(ck, b"")
    return reply, Session(idx_r, idx_i, send, recv), s_i, ts

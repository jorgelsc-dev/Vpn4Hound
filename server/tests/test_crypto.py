import pytest

from vpn4hound.tunnel import crypto as c


def pair():
    sp, sq = c.generate_keypair()
    cp, cq = c.generate_keypair()
    return c.unb64(sp), c.unb64(sq), c.unb64(cp), c.unb64(cq)


def handshake():
    s_priv, s_pub, c_priv, c_pub = pair()
    ini = c.Initiator(c_priv, s_pub)
    reply, srv, who, ts = c.respond(s_priv, ini.create(), {c_pub: 0})
    assert who == c_pub
    return ini.consume(reply), srv, (s_priv, s_pub, c_priv, c_pub, ini)


def test_roundtrip_both_directions():
    cli, srv, _ = handshake()
    assert srv.decrypt(cli.encrypt(b"hola")) == b"hola"
    assert cli.decrypt(srv.encrypt(b"mundo")) == b"mundo"
    assert srv.decrypt(cli.encrypt(b"")) == b""  # keepalive


def test_replay_and_tamper():
    cli, srv, _ = handshake()
    p = cli.encrypt(b"x")
    assert srv.decrypt(p) == b"x"
    with pytest.raises(c.HandshakeError):
        srv.decrypt(p)
    bad = bytearray(cli.encrypt(b"y"))
    bad[-1] ^= 1
    with pytest.raises(c.HandshakeError):
        srv.decrypt(bytes(bad))


def test_out_of_order_inside_window():
    cli, srv, _ = handshake()
    pk = [cli.encrypt(bytes([i])) for i in range(5)]
    for i in (4, 1, 0, 3, 2):
        assert srv.decrypt(pk[i]) == bytes([i])


def test_unknown_peer_and_handshake_replay():
    s_priv, s_pub, c_priv, c_pub = pair()
    msg = c.Initiator(c_priv, s_pub).create()
    with pytest.raises(c.HandshakeError):
        c.respond(s_priv, msg, {})
    _, _, _, ts = c.respond(s_priv, msg, {c_pub: 0})
    with pytest.raises(c.HandshakeError):
        c.respond(s_priv, msg, {c_pub: ts})


def test_wrong_server_key_fails():
    s_priv, s_pub, c_priv, c_pub = pair()
    _, other_pub, _, _ = pair()
    with pytest.raises(c.HandshakeError):
        c.respond(s_priv, c.Initiator(c_priv, other_pub).create(), {c_pub: 0})


def test_handshake_outside_clock_window_is_rejected():
    import time
    s_priv, s_pub, c_priv, c_pub = pair()
    msg = c.Initiator(c_priv, s_pub).create()
    now = time.time_ns()
    for skew in (c.HANDSHAKE_SKEW_NS + 10**9, -c.HANDSHAKE_SKEW_NS - 10**9):
        with pytest.raises(c.HandshakeError, match="ventana"):
            c.respond(s_priv, msg, {c_pub: 0}, now_ns=now + skew)
    c.respond(s_priv, msg, {c_pub: 0}, now_ns=now + c.HANDSHAKE_SKEW_NS // 2)


# --- post-quantum hybrid handshake (X25519 + ML-KEM-768) ---

def test_handshake_is_hybrid_post_quantum_and_sizes_are_fixed():
    s_priv, s_pub, c_priv, c_pub = pair()
    ini = c.Initiator(c_priv, s_pub)
    msg1 = ini.create()
    reply, *_ = c.respond(s_priv, msg1, {c_pub: 0})
    assert b"MLKEM768" in c.PROTO and c.KEM == "ML-KEM-768"
    assert (len(msg1), len(reply)) == (c.INIT_LEN, c.RESP_LEN) == (1293, 1145)
    assert len(reply) < len(msg1)  # the server never answers with more bytes than it received
    ini.consume(reply)


def test_every_handshake_uses_a_fresh_ml_kem_key():
    s_priv, s_pub, c_priv, c_pub = pair()
    ini = c.Initiator(c_priv, s_pub)
    ek = slice(37, 37 + c.KEM_PUB_LEN)
    assert ini.create()[ek] != ini.create()[ek]


def test_classical_v1_handshake_is_refused_not_downgraded():
    s_priv, s_pub, c_priv, c_pub = pair()
    legacy = bytes([c.MSG_INIT]) + bytes(c.LEGACY_INIT_LEN - 1)
    with pytest.raises(c.HandshakeError, match="clásico"):
        c.respond(s_priv, legacy, {c_pub: 0})
    ini = c.Initiator(c_priv, s_pub)
    msg1 = ini.create()
    v1_reply = bytes([c.MSG_RESP]) + bytes(4) + msg1[1:5] + bytes(c.LEGACY_RESP_LEN - 9)
    with pytest.raises(c.HandshakeError):
        ini.consume(v1_reply)


def test_tampered_ml_kem_public_key_is_rejected():
    s_priv, s_pub, c_priv, c_pub = pair()
    msg1 = bytearray(c.Initiator(c_priv, s_pub).create())
    msg1[37 + 100] ^= 1
    with pytest.raises(c.HandshakeError):
        c.respond(s_priv, bytes(msg1), {c_pub: 0})


def test_tampered_or_substituted_ml_kem_ciphertext_is_rejected():
    from cryptography.hazmat.primitives.asymmetric.mlkem import MLKEM768PublicKey
    s_priv, s_pub, c_priv, c_pub = pair()
    ct = slice(41, 41 + c.KEM_CT_LEN)
    for change in ("flip", "substitute"):
        ini = c.Initiator(c_priv, s_pub)
        msg1 = ini.create()
        reply = bytearray(c.respond(s_priv, msg1, {c_pub: 0})[0])
        if change == "flip":
            reply[41] ^= 1
        else:  # an attacker can encapsulate to the public ek; without the DH secrets the reply still fails
            _, own_ct = MLKEM768PublicKey.from_public_bytes(msg1[37:37 + c.KEM_PUB_LEN]).encapsulate()
            reply[ct] = own_ct
        with pytest.raises(c.HandshakeError):
            ini.consume(bytes(reply))


def test_require_pq_passes_with_ml_kem_available():
    c.require_pq()

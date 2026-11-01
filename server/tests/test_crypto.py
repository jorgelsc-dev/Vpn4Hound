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

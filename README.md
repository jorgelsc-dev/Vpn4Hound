# Vpn4Hound

Encrypted UDP VPN for Linux, in one repository with two independent packages:

| Folder | Package | Executable | What it is |
|---|---|---|---|
| [`server/`](server/README.md) | `vpn4hound` | `Vpn4HoundServer` | Isolated VPN server, traffic capture/inspection and web control panel |
| [`cli/`](cli/README.md) | `vpn4hound_cli` | `Vpn4HoundCli` | Full-tunnel Linux client |

Neither package imports the other. The wire protocol (`crypto.py`) is copied in both and kept compatible; `cli/tests/test_interop.py` checks it against `server/`.

## Cryptography

VPN handshake (`crypto.py`, identical wire format in both packages): Noise_IK-style with **hybrid post-quantum key exchange**: ephemeral X25519 plus an ephemeral **ML-KEM-768** (FIPS 203) key per handshake; the transport keys depend on both, so traffic recorded today cannot be decrypted later by breaking X25519 alone. Data: ChaCha20-Poly1305 (256-bit keys). Requirements: `cryptography>=47` with OpenSSL 3.5+; both programs refuse to start otherwise.

- No downgrade: the classical v1 handshake is refused (`handshakesClassicRefused` in server status, warning in the log). Old clients and servers do not interoperate with this version.
- Handshake size: Msg1 1293 bytes, Msg2 1145 bytes (the reply is never larger than the request). The path to the server must carry 1321-byte IPv4 / 1341-byte IPv6 UDP datagrams; the client warns if it does not.
- Limits: peer **authentication** is still X25519 static keys (classical), and the client's identity in Msg1 is hidden only classically. A future quantum computer could not read recorded sessions, but an attacker with one at handshake time could impersonate a peer.
- TLS (dashboard over wsbuilder 2.1.0, MITM, profile downloads) negotiates hybrid `X25519MLKEM768` through OpenSSL 3.5+ when the other side supports it; certificates remain classical (ECDSA/RSA).

## Development

```sh
cd server && python3 -m venv .venv && .venv/bin/pip install -e . pytest && .venv/bin/python -m pytest -q
cd cli    && python3 -m venv .venv && .venv/bin/pip install -e . pytest && .venv/bin/python -m pytest -q
```

CI: `.github/workflows/server.yml` and `.github/workflows/cli.yml`, each triggered only by changes to its own folder.

History of the former `Vpn4houndServer` and `Vpn4houndCli` repositories is preserved under `server/` and `cli/`.

"""Open retained encrypted (passthrough) TCP/TLS streams with a client-supplied NSS key log.

The client app writes its own session secrets (SSLKEYLOGFILE); nothing is guessed and no certificate is forged,
so pinned apps the user controls can be read. TLS 1.2/1.3 over TCP with AEAD suites only; QUIC is not covered.
"""
import base64
import hmac
import os
import re
import tempfile
from pathlib import Path

from cryptography.exceptions import InvalidTag
from cryptography.hazmat.primitives.ciphers.aead import AESGCM, ChaCha20Poly1305

from ..mitm.observe import Observer
from ..tunnel import config

MAX_BYTES, MAX_LINES = 5 * 1024 * 1024, 200000
LINE = re.compile(r"^(CLIENT_RANDOM|CLIENT_HANDSHAKE_TRAFFIC_SECRET|SERVER_HANDSHAKE_TRAFFIC_SECRET|CLIENT_TRAFFIC_SECRET_0|SERVER_TRAFFIC_SECRET_0) ([0-9a-fA-F]{64}) ([0-9a-fA-F]{64,128})$")
# id: (name, AEAD class, key length, hash). The hash drives HKDF (1.3) or the PRF (1.2).
SUITES = {
    0x1301: ("TLS_AES_128_GCM_SHA256", AESGCM, 16, "sha256"), 0x1302: ("TLS_AES_256_GCM_SHA384", AESGCM, 32, "sha384"),
    0x1303: ("TLS_CHACHA20_POLY1305_SHA256", ChaCha20Poly1305, 32, "sha256"),
    0xC02B: ("ECDHE_ECDSA_AES_128_GCM_SHA256", AESGCM, 16, "sha256"), 0xC02F: ("ECDHE_RSA_AES_128_GCM_SHA256", AESGCM, 16, "sha256"),
    0xC02C: ("ECDHE_ECDSA_AES_256_GCM_SHA384", AESGCM, 32, "sha384"), 0xC030: ("ECDHE_RSA_AES_256_GCM_SHA384", AESGCM, 32, "sha384"),
    0xCCA8: ("ECDHE_RSA_CHACHA20_POLY1305", ChaCha20Poly1305, 32, "sha256"), 0xCCA9: ("ECDHE_ECDSA_CHACHA20_POLY1305", ChaCha20Poly1305, 32, "sha256"),
    0x009C: ("RSA_AES_128_GCM_SHA256", AESGCM, 16, "sha256"), 0x009D: ("RSA_AES_256_GCM_SHA384", AESGCM, 32, "sha384"),
}


def path():
    return config.home() / "keylog.txt"


def parse(text):
    """{(label, client_random): secret} from valid NSS lines only; anything else is ignored."""
    found = {}
    for line in text.splitlines()[:MAX_LINES]:
        match = LINE.match(line.strip())
        if match:
            found[(match[1], bytes.fromhex(match[2]))] = bytes.fromhex(match[3])
    return found


def load():
    try:
        return parse(path().read_text())
    except OSError:
        return {}


def status():
    secrets = load()
    return {"secrets": len(secrets), "connections": len({random for _label, random in secrets})}


def store(text):
    """Merge valid lines into the private key log file (0600, atomic). Returns the new status."""
    if not isinstance(text, str) or len(text) > MAX_BYTES:
        raise ValueError("Send the key log as text of at most 5 MiB.")
    added = parse(text)
    if not added:
        raise ValueError("No valid NSS key log lines found (expected CLIENT_RANDOM / *_TRAFFIC_SECRET_* lines).")
    merged = {**load(), **added}
    lines = [f"{label} {random.hex()} {secret.hex()}" for (label, random), secret in list(merged.items())[-MAX_LINES:]]
    target = path()
    target.parent.mkdir(parents=True, exist_ok=True)
    handle, temporary = tempfile.mkstemp(dir=target.parent, prefix=".keylog-")
    with os.fdopen(handle, "w") as out:
        out.write("\n".join(lines) + "\n")
    os.chmod(temporary, 0o600)
    os.replace(temporary, target)
    return status()


def clear():
    path().unlink(missing_ok=True)


def records(stream):
    """TLS records (type, version bytes, body) from a contiguous byte stream; a truncated tail is dropped."""
    cursor = 0
    while cursor + 5 <= len(stream):
        kind, length = stream[cursor], int.from_bytes(stream[cursor + 3:cursor + 5], "big")
        if kind not in (0x14, 0x15, 0x16, 0x17) or length > 18432 or cursor + 5 + length > len(stream):
            return
        start, cursor = cursor, cursor + 5 + length
        yield kind, stream[start + 1:start + 3], stream[start + 5:cursor], cursor


def _hello(stream, kind):
    for record_kind, _version, body, _end in records(stream):
        if record_kind == 0x16 and len(body) > 38 and body[0] == kind:
            return body
        if record_kind == 0x17:
            return None
    return None


def _expand(secret, info, length, algorithm):
    out, block, counter = b"", b"", 1
    while len(out) < length:
        block = hmac.new(secret, block + info + bytes([counter]), algorithm).digest()
        out += block
        counter += 1
    return out[:length]


def _label(secret, label, length, algorithm):  # RFC 8446 HKDF-Expand-Label
    full = b"tls13 " + label.encode()
    return _expand(secret, length.to_bytes(2, "big") + bytes([len(full)]) + full + b"\x00", length, algorithm)


def _prf(secret, label, seed, length, algorithm):  # RFC 5246 PRF
    seed, out, a = label + seed, b"", label + seed
    while len(out) < length:
        a = hmac.new(secret, a, algorithm).digest()
        out += hmac.new(secret, a + seed, algorithm).digest()
    return out[:length]


def _has_finished(handshake):
    cursor = 0
    while cursor + 4 <= len(handshake):
        if handshake[cursor] == 20:
            return True
        cursor += 4 + int.from_bytes(handshake[cursor + 1:cursor + 4], "big")
    return False


def _decrypt13(stream, handshake_secret, app_secret, suite):
    """(end offset, plaintext) application-data chunks of one direction. Handshake keys end at the Finished message."""
    _name, aead, key_length, algorithm = suite
    keys = [(_label(secret, "key", key_length, algorithm), _label(secret, "iv", 12, algorithm)) if secret else None for secret in (handshake_secret, app_secret)]
    chunks, phase, sequence = [], 0, 0
    for kind, version, body, end in records(stream):
        if kind != 0x17:
            continue
        header = bytes([kind]) + version + len(body).to_bytes(2, "big")
        for candidate in ((0, 1) if phase == 0 else (1,)):
            if keys[candidate] is None:
                continue
            number = sequence if candidate == phase else 0
            nonce = (int.from_bytes(keys[candidate][1], "big") ^ number).to_bytes(12, "big")
            try:
                inner = aead(keys[candidate][0]).decrypt(nonce, body, header)
            except InvalidTag:
                continue
            phase, sequence = candidate, number + 1
            break
        else:
            return chunks, bool(chunks)  # Wrong secrets, a key update or truncation: keep what authenticated.
        inner = inner.rstrip(b"\x00")
        if not inner:
            continue
        content, content_type = inner[:-1], inner[-1]
        if content_type == 0x17:
            chunks.append((end, content))
        elif content_type == 0x16 and phase == 0 and _has_finished(content):
            phase, sequence = 1, 0
        elif content_type == 0x15:
            break
    return chunks, True


def _decrypt12(stream, key, iv, suite):
    _name, aead, _key_length, _algorithm = suite
    chacha, chunks, encrypted, sequence = aead is ChaCha20Poly1305, [], False, 0
    for kind, version, body, end in records(stream):
        if kind == 0x14:
            encrypted, sequence = True, 0
            continue
        if not encrypted:
            continue
        if chacha:
            nonce, data = (int.from_bytes(iv, "big") ^ sequence).to_bytes(12, "big"), body
        elif len(body) < 24:
            break
        else:
            nonce, data = iv + body[:8], body[8:]
        header = sequence.to_bytes(8, "big") + bytes([kind]) + version + (len(data) - 16).to_bytes(2, "big")
        try:
            plain = aead(key).decrypt(nonce, data, header)
        except InvalidTag:
            return chunks, bool(chunks)
        sequence += 1
        if kind == 0x17:
            chunks.append((end, plain))
    return chunks, True


def decrypt_streams(client, server, secrets):
    """Decrypt a captured connection. Returns {version, suite, client: [(end_offset, plaintext)], server: [...]} or {error}."""
    hello, answer = _hello(client, 1), _hello(server, 2)
    if hello is None or answer is None:
        return {"error": "The retained bytes do not start with a full TLS hello in both directions (not TLS, or the capture began mid-connection)."}
    client_random, server_random = hello[6:38], answer[6:38]
    session = 39 + answer[38]
    suite_id = int.from_bytes(answer[session:session + 2], "big")
    suite = SUITES.get(suite_id)
    if suite is None:
        return {"error": f"Cipher suite 0x{suite_id:04x} is not supported (AES-GCM and ChaCha20-Poly1305 only)."}
    tls13, position = False, session + 3
    try:
        end = position + 2 + int.from_bytes(answer[position:position + 2], "big")
        position += 2
        while position + 4 <= end:
            kind, length = int.from_bytes(answer[position:position + 2], "big"), int.from_bytes(answer[position + 2:position + 4], "big")
            tls13 |= kind == 43 and answer[position + 4:position + 6] == b"\x03\x04"
            position += 4 + length
    except IndexError:
        pass
    name, aead, key_length, algorithm = suite
    if tls13:
        wanted = {label: secrets.get((label, client_random)) for label in ("CLIENT_HANDSHAKE_TRAFFIC_SECRET", "SERVER_HANDSHAKE_TRAFFIC_SECRET", "CLIENT_TRAFFIC_SECRET_0", "SERVER_TRAFFIC_SECRET_0")}
        if not (wanted["CLIENT_TRAFFIC_SECRET_0"] or wanted["SERVER_TRAFFIC_SECRET_0"]):
            return {"error": f"The key log has no secrets for this connection (client random {client_random.hex()[:8]}…). Upload the log written by the client app for this session."}
        sent, received = (_decrypt13(client, wanted["CLIENT_HANDSHAKE_TRAFFIC_SECRET"], wanted["CLIENT_TRAFFIC_SECRET_0"], suite),
                          _decrypt13(server, wanted["SERVER_HANDSHAKE_TRAFFIC_SECRET"], wanted["SERVER_TRAFFIC_SECRET_0"], suite))
    else:
        master = secrets.get(("CLIENT_RANDOM", client_random))
        if master is None:
            return {"error": f"The key log has no secrets for this connection (client random {client_random.hex()[:8]}…). Upload the log written by the client app for this session."}
        implicit = 12 if aead is ChaCha20Poly1305 else 4
        block = _prf(master, b"key expansion", server_random + client_random, 2 * key_length + 2 * implicit, algorithm)
        client_key, server_key = block[:key_length], block[key_length:2 * key_length]
        client_iv, server_iv = block[2 * key_length:2 * key_length + implicit], block[2 * key_length + implicit:]
        sent, received = _decrypt12(client, client_key, client_iv, suite), _decrypt12(server, server_key, server_iv, suite)
    if not (sent[0] or received[0]):
        return {"error": "Records did not authenticate. The key log belongs to another session, or the retained bytes are incomplete."}
    return {"version": "TLS 1.3" if tls13 else "TLS 1.2", "suite": name, "client": sent[0], "server": received[0]}


def _b64(body):
    try:
        return base64.b64decode((body or {}).get("base64") or "")
    except ValueError:
        return b""


def _replay(order, result):
    """Plaintext chunks as the relay saw them. `order` holds [direction, bytes] runs; chunks past the
    recorded runs (or flows without them) alternate client/server, the best guess without timestamps."""
    spans = {1: [], 0: []}
    seen = {1: 0, 0: 0}
    for index, (side, size) in enumerate(order or []):
        seen[side] += size
        spans[side].append((seen[side], index))
    tail, keyed = len(order or []), []
    for direction, chunks in ((1, result["client"]), (0, result["server"])):
        for position, (end, chunk) in enumerate(chunks):
            run = next((index for limit, index in spans[direction] if limit >= end), tail)
            keyed.append(((run, position if run == tail else end, 1 - direction), bool(direction), chunk))
    return [(direction, chunk) for _key, direction, chunk in sorted(keyed, key=lambda item: item[0])]


def decrypt_flow(detail, secrets):
    """Open one retained TCP/TLS flow record (as stored by the transparent MITM) and decode its HTTP."""
    if not detail:
        return {"error": "Flow not found or evicted."}
    if not secrets:
        return {"error": "No key log uploaded yet."}
    client, server = _b64(detail.get("requestBody")), _b64(detail.get("responseBody"))
    if not client or not server:
        return {"error": "No encrypted bytes were retained for this connection. Enable bounded body retention before it happens, and keep its domain outside the MITM scope."}
    result = decrypt_streams(client, server, secrets)
    if "error" in result:
        return result
    exchanges = []
    authority = (detail.get("url") or "tcp://unknown").split("://", 1)[-1]
    decoder = Observer(exchanges.append, authority, tls=True)
    for direction, chunk in _replay(detail.get("order"), result):
        decoder.feed(direction, chunk)
    decoder.close()
    return {"version": result["version"], "suite": result["suite"], "exchanges": exchanges, "clientBytes": sum(len(chunk) for _end, chunk in result["client"]),
            "serverBytes": sum(len(chunk) for _end, chunk in result["server"]), "decoderNote": decoder.error,
            "truncated": bool((detail.get("requestBody") or {}).get("truncated") or (detail.get("responseBody") or {}).get("truncated")),
            "preview": "" if exchanges else b"".join(chunk for _end, chunk in result["client"][:3])[:2048].decode("utf-8", "replace")}

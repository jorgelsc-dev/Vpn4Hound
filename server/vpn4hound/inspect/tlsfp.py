"""Passive TLS ClientHello fingerprint (JA3) and ALPN offers: who is talking, even when the content stays encrypted."""
import hashlib

_GREASE = {0x0A0A + 0x1010 * step for step in range(16)}


def client_hello_fingerprint(payload: bytes) -> dict:
    """{"tls_ja3": md5, "tls_alpn": "h2,http/1.1"} for a complete ClientHello record, else {}. Never raises."""
    try:
        if len(payload) < 48 or payload[0] != 0x16 or payload[5] != 0x01:
            return {}
        end = min(len(payload), 5 + int.from_bytes(payload[3:5], "big"))
        cursor = 9  # record header (5) + handshake type/length (4)
        version = int.from_bytes(payload[cursor:cursor + 2], "big")
        cursor += 2 + 32
        cursor += 1 + payload[cursor]
        size = int.from_bytes(payload[cursor:cursor + 2], "big")
        ciphers = [int.from_bytes(payload[i:i + 2], "big") for i in range(cursor + 2, cursor + 2 + size, 2)]
        cursor += 2 + size
        cursor += 1 + payload[cursor]
        extensions_end = min(end, cursor + 2 + int.from_bytes(payload[cursor:cursor + 2], "big"))
        cursor += 2
        kinds, groups, formats, alpn = [], [], [], []
        while cursor + 4 <= extensions_end:
            kind, length = int.from_bytes(payload[cursor:cursor + 2], "big"), int.from_bytes(payload[cursor + 2:cursor + 4], "big")
            body = payload[cursor + 4:cursor + 4 + length]
            cursor += 4 + length
            if kind in _GREASE:
                continue
            kinds.append(kind)
            if kind == 10 and len(body) >= 2:
                groups = [int.from_bytes(body[i:i + 2], "big") for i in range(2, len(body) - 1, 2)]
            elif kind == 11 and body:
                formats = list(body[1:1 + body[0]])
            elif kind == 16 and len(body) >= 3:
                position = 2
                while position < len(body):
                    name = body[position + 1:position + 1 + body[position]]
                    alpn.append(name.decode("ascii", "replace"))
                    position += 1 + body[position]
        keep = lambda values: "-".join(str(value) for value in values if value not in _GREASE)
        text = f"{version},{keep(ciphers)},{'-'.join(map(str, kinds))},{keep(groups)},{'-'.join(map(str, formats))}"
        return {"tls_ja3": hashlib.md5(text.encode(), usedforsecurity=False).hexdigest(), **({"tls_alpn": ",".join(alpn)} if alpn else {})}
    except (IndexError, ValueError):
        return {}

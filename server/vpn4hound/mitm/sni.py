"""Extrae el SNI de un ClientHello TLS sin consumirlo (se usa con MSG_PEEK)."""


def parse_sni(data: bytes) -> str | None:
    try:
        if data[0] != 0x16 or data[5] != 0x01:  # record handshake / ClientHello
            return None
        p = 9 + 2 + 32                          # cabecera record+handshake, versión, random
        p += 1 + data[p]                        # session id
        p += 2 + int.from_bytes(data[p:p + 2], "big")   # cipher suites
        p += 1 + data[p]                        # compresión
        end = p + 2 + int.from_bytes(data[p:p + 2], "big")
        p += 2
        while p + 4 <= end:
            typ, ln = int.from_bytes(data[p:p + 2], "big"), int.from_bytes(data[p + 2:p + 4], "big")
            if typ == 0:  # server_name
                if data[p + 6] == 0:
                    n = int.from_bytes(data[p + 7:p + 9], "big")
                    return data[p + 9:p + 9 + n].decode("ascii").lower()
                return None
            p += 4 + ln
    except (IndexError, UnicodeDecodeError):
        pass
    return None

"""Bounded ClientHello inspection and immutable per-ALPN upstream contexts."""
import select
import socket
import ssl
import threading
import time


def client_hello(data):
    """Return (SNI, ALPN offers) only after a complete TLS ClientHello."""
    handshake, position = bytearray(), 0
    while position + 5 <= len(data):
        if data[position] != 22:
            raise ValueError("Not a TLS handshake")
        size = int.from_bytes(data[position + 3:position + 5], "big")
        if not 0 < size <= 18432:
            raise ValueError("Invalid TLS record")
        if len(data) < position + 5 + size:
            return None
        handshake.extend(data[position + 5:position + 5 + size])
        position += 5 + size
        if len(handshake) < 4:
            continue
        length = int.from_bytes(handshake[1:4], "big")
        if handshake[0] != 1 or length > 131072:
            raise ValueError("Invalid ClientHello")
        if len(handshake) < 4 + length:
            continue
        value = memoryview(handshake)[4:4 + length]
        try:
            p = 34
            p += 1 + value[p]
            p += 2 + int.from_bytes(value[p:p + 2], "big")
            p += 1 + value[p]
            if p == len(value):
                return None, ()
            end = p + 2 + int.from_bytes(value[p:p + 2], "big")
            p += 2
            if end != len(value):
                raise ValueError("Invalid extensions")
            host, offers = None, []
            while p + 4 <= end:
                kind = int.from_bytes(value[p:p + 2], "big")
                size = int.from_bytes(value[p + 2:p + 4], "big")
                extension = bytes(value[p + 4:p + 4 + size])
                if len(extension) != size:
                    raise ValueError("Truncated extension")
                p += 4 + size
                if kind == 0:
                    if len(extension) < 5 or extension[2] != 0:
                        raise ValueError("Invalid SNI")
                    name_size = int.from_bytes(extension[3:5], "big")
                    if len(extension) != 5 + name_size:
                        raise ValueError("Invalid SNI length")
                    host = extension[5:].decode("ascii").lower()
                elif kind == 16:
                    if len(extension) < 2 or int.from_bytes(extension[:2], "big") != len(extension) - 2:
                        raise ValueError("Invalid ALPN")
                    offset = 2
                    while offset < len(extension):
                        count = extension[offset]
                        item = extension[offset + 1:offset + 1 + count]
                        if not count or len(item) != count:
                            raise ValueError("Invalid ALPN offer")
                        offers.append(item.decode("ascii"))
                        offset += 1 + count
                    if len(offers) > 16:
                        raise ValueError("Too many ALPN offers")
            if p != end:
                raise ValueError("Invalid extension boundary")
            return host, tuple(offers)
        except (IndexError, UnicodeError):
            raise ValueError("Invalid ClientHello") from None
    return None


def peek_hello(connection, timeout=3):
    """Do not consume bytes; tolerate fragmentation across TCP and TLS records."""
    deadline = time.monotonic() + timeout
    data = b""
    while time.monotonic() < deadline:
        if not select.select([connection], [], [], max(0, deadline - time.monotonic()))[0]:
            return None
        data = connection.recv(131072, socket.MSG_PEEK)
        if not data or data[0] != 22:
            return None
        result = client_hello(data)
        if result is not None:
            return result
        if len(data) == 131072:
            raise ValueError("ClientHello exceeds capture limit")
        time.sleep(0.005)
    if data:
        raise TimeoutError("Incomplete ClientHello")
    return None


class Contexts:
    def __init__(self, base):
        self.base, self.cache, self.lock = base, {}, threading.Lock()

    def for_alpn(self, offers):
        offers = tuple(offers)
        with self.lock:
            if offers in self.cache:
                return self.cache[offers]
            ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_CLIENT)
            ctx.minimum_version = max(self.base.minimum_version, ssl.TLSVersion.TLSv1_2)
            ctx.maximum_version = self.base.maximum_version
            ctx.verify_flags = self.base.verify_flags
            roots = "".join(ssl.DER_cert_to_PEM_cert(cert) for cert in self.base.get_ca_certs(binary_form=True))
            if roots:
                ctx.load_verify_locations(cadata=roots)
            ctx.set_alpn_protocols(list(offers))
            if len(self.cache) < 16:
                self.cache[offers] = ctx
            return ctx

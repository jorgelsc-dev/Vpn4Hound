"""Passive, bounded application decoders. Observation never changes forwarded bytes."""
import struct
import time
import zlib

import h11
from hpack import Decoder
from hyperframe.frame import Frame, HeadersFrame, ContinuationFrame, DataFrame, RstStreamFrame, SettingsFrame

from ..web.capture import Body, headers_preview

PREFACE = b"PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n"


def text(value):
    return value.decode("utf-8", "replace") if isinstance(value, bytes) else value


def entry(method, url, protocol, limit):
    return {"time": time.time(), "method": method, "url": url, "status": None, "mode": protocol,
            "requestHeaders": [], "responseHeaders": [], "requestBody": Body(limit), "responseBody": Body(limit)}


def finish(row, emit, note=""):
    for side in ("request", "response"):
        body = row[side + "Body"]
        encoding = next((value for key, value in row[side + "Headers"] if key.lower() == "content-encoding"), "")
        if isinstance(body, Body):
            row[side + "Body"] = body.preview(encoding)
    row.update(upBytes=row["requestBody"]["bytes"], downBytes=row["responseBody"]["bytes"],
               durationMs=round((time.time() - row["time"]) * 1000))
    if note:
        row["note"] = note
    emit(row)


class WebSocket:
    """Decode frames, masking, fragmentation and bounded permessage-deflate."""
    def __init__(self, emit, url, limit, compressed=False, window_bits=(15, 15), no_context=(False, False)):
        self.emit, self.url, self.limit, self.compressed = emit, url, limit, compressed
        self.buffers = [bytearray(), bytearray()]
        self.messages, self.decompressors = [None, None], [None, None]
        self.window_bits, self.no_context = window_bits, no_context

    def feed(self, request, data):
        side = 0 if request else 1
        buffer = self.buffers[side]
        buffer.extend(data)
        while len(buffer) >= 2:
            first, second = buffer[0], buffer[1]
            if bool(second & 128) != request or first & 48:
                raise ValueError("Invalid WebSocket masking or reserved bits")
            size, offset = second & 127, 2
            if size in (126, 127):
                count = 2 if size == 126 else 8
                if len(buffer) < 2 + count:
                    return
                size, offset = int.from_bytes(buffer[2:2 + count], "big"), 2 + count
            if size > 1048576:
                raise ValueError("WebSocket frame exceeds inspection limit; raw relay continues")
            mask = bytes(buffer[offset:offset + 4]) if second & 128 else None
            offset += 4 if mask is not None else 0
            if len(buffer) < offset + size:
                return
            payload = bytes(buffer[offset:offset + size])
            del buffer[:offset + size]
            if mask:
                payload = bytes(value ^ mask[i % 4] for i, value in enumerate(payload))
            opcode = first & 15
            if opcode in (8, 9, 10):
                if size > 125 or not first & 128:
                    raise ValueError("Invalid WebSocket control frame")
                continue
            if opcode in (1, 2):
                if self.messages[side] is not None:
                    raise ValueError("Invalid WebSocket fragment sequence")
                self.messages[side] = (opcode, bool(first & 64), Body(self.limit))
            elif opcode != 0 or self.messages[side] is None:
                raise ValueError("Unsupported WebSocket opcode")
            opcode, packed, body = self.messages[side]
            if packed:
                if not self.compressed:
                    raise ValueError("Unknown WebSocket compression")
                decoder = self.decompressors[side]
                if decoder is None:
                    decoder = self.decompressors[side] = zlib.decompressobj(-self.window_bits[side])
                budget = max(self.limit, 65536)
                payload = decoder.decompress(payload + (b"\x00\x00\xff\xff" if first & 128 else b""), max(1, budget - body.total + 1))
                if body.total + len(payload) > budget or decoder.unconsumed_tail:
                    raise ValueError("WebSocket decompression exceeds inspection limit")
            body.feed(payload)
            if first & 128:
                row = entry("WS →" if request else "WS ←", self.url, "WebSocket text" if opcode == 1 else "WebSocket binary", self.limit)
                row["requestBody" if request else "responseBody"] = body
                finish(row, self.emit)
                self.messages[side] = None
                if self.no_context[side]:
                    self.decompressors[side] = None


class HTTP1:
    def __init__(self, emit, host, tls, limit):
        self.emit, self.host, self.tls, self.limit = emit, host, tls, limit
        self.connections = [h11.Connection(h11.SERVER, max_incomplete_event_size=65536), h11.Connection(h11.CLIENT, max_incomplete_event_size=65536)]
        self.current, self.websocket = None, None

    def feed(self, request, data):
        if self.websocket:
            self.websocket.feed(request, data)
            return
        side = 0 if request else 1
        self.connections[side].receive_data(data)
        self._drain(side)

    def _drain(self, side):
        parser, mirror = self.connections[side], self.connections[1 - side]
        while True:
            event = parser.next_event()
            if event in (h11.NEED_DATA, h11.PAUSED) or isinstance(event, h11.ConnectionClosed):
                return
            # h11's writer emits 1.1 only. Normalize the synthetic state-mirror
            # event, while forwarding the original 1.0/1.1 bytes unchanged.
            mirrored = event
            if isinstance(event, h11.Request):
                fields = list(event.headers)
                if not any(key == b"host" for key, _value in fields):
                    fields.append((b"host", self.host.encode("ascii")))
                mirrored = h11.Request(method=event.method, target=event.target, headers=fields)
            elif isinstance(event, (h11.Response, h11.InformationalResponse)):
                mirrored = type(event)(status_code=event.status_code, headers=event.headers, reason=event.reason)
            mirror.send(mirrored)  # Generated bytes are discarded.
            if isinstance(event, h11.Request):
                headers = [(text(key), text(value)) for key, value in event.headers]
                host = next((value for key, value in headers if key == "host"), self.host)
                path = text(event.target)
                url = path if path.startswith(("http://", "https://")) else ("https://" if self.tls else "http://") + host + path
                self.current = entry(text(event.method), url, "HTTPS decrypted" if self.tls else "HTTP plaintext", self.limit)
                self.current["requestHeaders"] = headers_preview(headers)
            elif isinstance(event, (h11.Response, h11.InformationalResponse)) and self.current:
                if event.status_code < 200 and event.status_code != 101:
                    continue
                self.current["status"] = event.status_code
                self.current["responseHeaders"] = headers_preview([(text(key), text(value)) for key, value in event.headers])
                if event.status_code == 101:
                    headers = dict(self.current["responseHeaders"])
                    extensions = headers.get("sec-websocket-extensions", "")
                    if headers.get("upgrade", "").lower() != "websocket":
                        raise ValueError("Unrecognized protocol upgrade; raw relay continues")
                    parameters = {}
                    if extensions:
                        values = [item.strip().lower() for item in extensions.split(";")]
                        if values[0] != "permessage-deflate":
                            raise ValueError("Unknown WebSocket extension; raw relay continues")
                        for value in values[1:]:
                            key, separator, number = value.partition("=")
                            if key not in {"client_no_context_takeover", "server_no_context_takeover", "client_max_window_bits", "server_max_window_bits"}:
                                raise ValueError("Unknown WebSocket compression parameter")
                            if "window_bits" in key:
                                if not separator or not number.isdigit() or not 8 <= int(number) <= 15:
                                    raise ValueError("Invalid WebSocket window size")
                                parameters[key] = int(number)
                            elif separator:
                                raise ValueError("Invalid WebSocket no-context parameter")
                            else:
                                parameters[key] = True
                    self.websocket = WebSocket(self.emit, self.current["url"], self.limit, compressed=bool(extensions),
                                               window_bits=(parameters.get("client_max_window_bits", 15), parameters.get("server_max_window_bits", 15)),
                                               no_context=(parameters.get("client_no_context_takeover", False), parameters.get("server_no_context_takeover", False)))
                    finish(self.current, self.emit)
                    self.current = None
                    for i, connection in enumerate(self.connections):
                        trailing, _closed = connection.trailing_data
                        if trailing:
                            self.websocket.feed(i == 0, trailing)
                    return
            elif isinstance(event, h11.Data) and self.current:
                self.current["requestBody" if side == 0 else "responseBody"].feed(event.data)
            elif isinstance(event, h11.EndOfMessage):
                if self.current:
                    field = "requestHeaders" if side == 0 else "responseHeaders"
                    self.current[field].extend(headers_preview([(text(key), text(value)) for key, value in event.headers]))
                if side == 1 and self.current:
                    finish(self.current, self.emit)
                    self.current = None
                    if all(c.our_state is h11.DONE and c.their_state is h11.DONE for c in self.connections):
                        for connection in self.connections:
                            connection.start_next_cycle()
                        self._drain(0)  # A pipelined request may already be buffered.

    def close(self):
        try:
            self.feed(False, b"")
        except (h11.ProtocolError, ValueError):
            pass
        if self.current:
            finish(self.current, self.emit, "Connection ended before the HTTP exchange completed.")
            self.current = None


class HTTP2:
    def __init__(self, emit, host, tls, limit):
        self.emit, self.host, self.tls, self.limit = emit, host, tls, limit
        self.buffers, self.decoders = [bytearray(), bytearray()], [Decoder(65536), Decoder(65536)]
        self.preface, self.streams, self.blocks = False, {}, [None, None]

    def feed(self, request, data):
        side = 0 if request else 1
        buffer = self.buffers[side]
        buffer.extend(data)
        if side == 0 and not self.preface:
            if len(buffer) < len(PREFACE):
                return
            if buffer[:len(PREFACE)] != PREFACE:
                raise ValueError("Missing HTTP/2 preface")
            del buffer[:len(PREFACE)]
            self.preface = True
        while len(buffer) >= 9:
            frame, size = Frame.parse_frame_header(memoryview(bytes(buffer[:9])))
            if size > 1048576:
                raise ValueError("HTTP/2 frame exceeds inspection limit; raw relay continues")
            if len(buffer) < 9 + size:
                return
            frame.parse_body(memoryview(bytes(buffer[9:9 + size])))
            del buffer[:9 + size]
            self._frame(side, frame)

    def _frame(self, side, frame):
        if self.blocks[side] and not isinstance(frame, ContinuationFrame):
            raise ValueError("HTTP/2 header block interrupted")
        if isinstance(frame, SettingsFrame):
            # Peer settings constrain the opposite direction's HPACK encoder.
            if 1 in frame.settings:
                self.decoders[1 - side].max_allowed_table_size = min(frame.settings[1], 65536)
        elif isinstance(frame, (HeadersFrame, ContinuationFrame)):
            if isinstance(frame, HeadersFrame):
                self.blocks[side] = [frame.stream_id, bytearray(), "END_STREAM" in frame.flags]
            block = self.blocks[side]
            if block is None or block[0] != frame.stream_id:
                raise ValueError("Invalid HTTP/2 continuation")
            block[1].extend(frame.data)
            if len(block[1]) > 65536:
                raise ValueError("HTTP/2 headers exceed inspection limit")
            if "END_HEADERS" in frame.flags:
                self._headers(side, block[0], self.decoders[side].decode(bytes(block[1])), block[2])
                self.blocks[side] = None
        elif isinstance(frame, DataFrame):
            row = self.streams.get(frame.stream_id)
            if row:
                row["requestBody" if side == 0 else "responseBody"].feed(frame.data)
                if side == 1 and "END_STREAM" in frame.flags:
                    finish(self.streams.pop(frame.stream_id), self.emit)
        elif isinstance(frame, RstStreamFrame) and frame.stream_id in self.streams:
            finish(self.streams.pop(frame.stream_id), self.emit, f"HTTP/2 stream reset ({frame.error_code}).")

    def _headers(self, side, stream, headers, ended):
        headers = [(text(k), text(v)) for k, v in headers]
        fields = dict(headers)
        if side == 0 and ":method" in fields:
            if len(self.streams) >= 32:
                raise ValueError("Concurrent HTTP/2 inspection stream limit reached")
            url = fields.get(":scheme", "https" if self.tls else "http") + "://" + fields.get(":authority", self.host) + fields.get(":path", "/")
            self.streams[stream] = entry(fields[":method"], url, "HTTP/2 HTTPS decrypted" if self.tls else "HTTP/2 plaintext", self.limit)
        row = self.streams.get(stream)
        if row:
            if side == 1 and ":status" in fields:
                status = int(fields[":status"])
                if status < 200:
                    return
                row["status"] = status
            row["requestHeaders" if side == 0 else "responseHeaders"].extend(headers_preview(headers))
            if side == 1 and ended:
                finish(self.streams.pop(stream), self.emit)

    def close(self):
        for row in self.streams.values():
            finish(row, self.emit, "HTTP/2 stream incomplete at disconnect.")
        self.streams.clear()


class Observer:
    def __init__(self, emit, host, tls=False, protocol=None, limit=65536):
        self.emit, self.host, self.tls, self.limit = emit, host, tls, limit
        self.decoder = HTTP2(emit, host, tls, limit) if protocol == "h2" else None
        self.pending, self.disabled, self.error = bytearray(), False, None

    def feed(self, request, data):
        if self.disabled:
            return
        try:
            if self.decoder is None:
                if not request:
                    return  # Server-first TCP stays raw.
                self.pending.extend(data)
                if len(self.pending) < 24 and (PREFACE.startswith(self.pending) or b" " not in self.pending):
                    return
                if self.pending.startswith(PREFACE):
                    self.decoder = HTTP2(self.emit, self.host, self.tls, self.limit)
                elif bytes(self.pending).split(b" ", 1)[0] in {b"GET", b"POST", b"PUT", b"PATCH", b"DELETE", b"HEAD", b"OPTIONS", b"CONNECT", b"TRACE"}:
                    self.decoder = HTTP1(self.emit, self.host, self.tls, self.limit)
                else:
                    self.disabled = True
                    self.pending.clear()
                    return
                data, self.pending = bytes(self.pending), bytearray()
            self.decoder.feed(request, data)
        except Exception as exc:
            # Relay remains byte-for-byte intact even for malformed/compressed
            # inputs. Surface the failure rather than reporting decrypted HTTP.
            self.error = type(exc).__name__
            self.disabled = True

    def close(self):
        if self.decoder:
            try:
                self.decoder.close()
            except Exception as exc:
                self.error = type(exc).__name__

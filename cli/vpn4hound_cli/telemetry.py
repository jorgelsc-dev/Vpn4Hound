"""Telemetry off the data plane: bounded queues, one writer thread, counted drops, redaction.

The packet path only increments integers and enqueues without blocking. A slow or dead consumer
(stdout pipe, terminal, log reader) can never stall forwarding: overflow drops the newest event
and is counted per kind, then reported in the next health line.
"""
import atexit
import collections
import json
import logging
import logging.handlers
import queue
import re
import sys
import threading

SCHEMA = 1  # version of the VPN4HOUND_CLIENT_STATE / VPN4HOUND_CLIENT_HEALTH lines
_SECRET = re.compile(r"key|token|secret|password|passwd|cookie|authorization|cmdline|body", re.IGNORECASE)


def redact(value):
    """Copy of `value` with secret-looking fields replaced, at any depth."""
    if isinstance(value, dict):
        return {key: "[redacted]" if _SECRET.search(str(key)) else redact(item) for key, item in value.items()}
    if isinstance(value, (list, tuple)):
        return [redact(item) for item in value]
    return value


class Telemetry:
    def __init__(self, write=None, maxsize=1024):
        self.queue = queue.Queue(maxsize)
        self.dropped = collections.Counter()
        self.write = write or (lambda line: print(line, file=sys.stdout, flush=True))
        self.thread = threading.Thread(target=self._run, name="telemetry", daemon=True)
        self.thread.start()

    def emit(self, kind, payload, critical=False):
        """Never blocks the caller beyond 0.5 s, and only for rare critical events (state changes)."""
        item = f"VPN4HOUND_CLIENT_{kind} " + json.dumps({"schema": SCHEMA, **redact(payload)})
        try:
            if critical:
                self.queue.put(item, timeout=0.5)
            else:
                self.queue.put_nowait(item)
        except queue.Full:
            self.dropped[kind] += 1

    def _run(self):
        while (item := self.queue.get()) is not None:
            try:
                self.write(item)
            except Exception:  # a broken consumer must not kill telemetry or reach the data plane
                self.dropped["write_error"] += 1

    def close(self, timeout=2.0):
        """Flush pending events (bounded wait) and stop the writer."""
        try:
            self.queue.put(None, timeout=timeout)
        except queue.Full:
            return
        self.thread.join(timeout)


class _BoundedQueueHandler(logging.handlers.QueueHandler):
    dropped = 0

    def enqueue(self, record):
        try:
            self.queue.put_nowait(record)
        except queue.Full:
            type(self).dropped += 1


def install_logging(level, maxsize=1024):
    """Route logging through a bounded queue to a stderr writer thread."""
    records = queue.Queue(maxsize)
    stream = logging.StreamHandler(sys.stderr)
    stream.setFormatter(logging.Formatter("%(message)s"))
    listener = logging.handlers.QueueListener(records, stream)
    listener.start()
    root = logging.getLogger()
    root.handlers[:] = [_BoundedQueueHandler(records)]
    root.setLevel(level)
    atexit.register(listener.stop)
    return listener


def dropped_logs():
    return _BoundedQueueHandler.dropped

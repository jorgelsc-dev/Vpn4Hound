"""Proceso web de escritorio: sin privilegios y ligado a la vida de Electron por su stdin.

La captura vive en el servidor VPN (`sudo Vpn4HoundServer up`), que expone un socket IPC 0600 del usuario.
Aquí no hay elevación ni código de seguridad: la API solo escucha en loopback.
"""

from __future__ import annotations

import os
import signal
import sys
import threading

from .process_control import request_process_shutdown


def _terminate_runtime() -> None:
    request_process_shutdown(signum=signal.SIGINT)


def _watch_parent(stream, stop: threading.Event, terminate=_terminate_runtime) -> None:
    try:
        while stream.read(1):
            pass
    except (OSError, ValueError):
        pass
    # During an ordinary shutdown main() closes the pipe to release this
    # blocking read. Do not send SIGINT while the interpreter is finalizing.
    if not stop.is_set():
        terminate()


def _defaults() -> None:
    run = os.environ.get("VPN4HOUND_RUN", "/run/vpn4hound")
    os.environ.setdefault("SNIFF4HOUND_IPC_SOCKET", f"{run}/capture.sock")
    os.environ.setdefault("SNIFF4HOUND_IPC_TOKEN_FILE", f"{run}/capture.token")
    os.environ.setdefault("SNIFF4HOUND_REQUIRE_AUTH", "0")  # settings lo permite solo con HOST en loopback
    os.environ.setdefault("SNIFF4HOUND_HOST", "127.0.0.1")
    os.environ["VPN4HOUND_KEEP_CAPTURE"] = "1"


def main() -> int:
    _defaults()
    from . import manage

    stop = threading.Event()
    stream = sys.stdin.buffer
    watcher = threading.Thread(
        target=_watch_parent,
        args=(stream, stop),
        name="vpn4hound-desktop-lifetime",
        daemon=False,
    )
    watcher.start()
    try:
        return manage.main_web()
    finally:
        # The watcher must be fully stopped before Python begins interpreter
        # finalization; otherwise a late EOF/SIGINT can trigger CPython's
        # fatal "runtime state: finalizing" abort.
        stop.set()
        try:
            stream.close()
        except (OSError, ValueError):
            pass
        watcher.join()


if __name__ == "__main__":
    raise SystemExit(main())

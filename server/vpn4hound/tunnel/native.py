"""Small, auditable boundary for the few Linux operations the server needs.

The rest of the application never invokes a shell.  Arguments are passed as
an argv vector to a fixed runner, validated as strings, and are easy to
replace with a test double or a future netlink backend.
"""
from __future__ import annotations

import re
import subprocess
from collections.abc import Callable


_EXECUTABLES = {"ip", "iptables", "ip6tables"}
_IFACE = re.compile(r"^[A-Za-z0-9_.-]{1,15}$")


class NativeOps:
    """Validated platform operation boundary; no shell mode is ever enabled."""

    def __init__(self, runner: Callable[..., subprocess.CompletedProcess] | None = None):
        self.runner = runner or subprocess.run

    def run(self, *args: str, check: bool = True) -> str:
        if not args or args[0] not in _EXECUTABLES:
            raise ValueError("unsupported native executable")
        if any(not isinstance(arg, str) or not arg or "\x00" in arg for arg in args):
            raise ValueError("native arguments must be non-empty strings without NULs")
        result = self.runner(args, capture_output=True, text=True, check=False)
        if check and result.returncode:
            raise RuntimeError(f"{' '.join(args)}: {result.stderr.strip()}")
        return result.stdout

    @staticmethod
    def interface(name: str) -> str:
        if not _IFACE.fullmatch(name):
            raise ValueError(f"invalid interface name: {name!r}")
        return name


OPS = NativeOps()


def run(*args: str, check: bool = True) -> str:
    return OPS.run(*args, check=check)

"""Linux client TUN helpers. No server, TAP mirror or firewall management.

`sh` remains only for resolvectl: systemd-resolved is configured over D-Bus, which the stdlib lacks.
"""
import errno
import fcntl
import ipaddress
import os
import re
import struct
import subprocess
import sys

from . import netlink


def sh(*args, check=True):
    result = subprocess.run(args, capture_output=True, text=True)
    if check and result.returncode:
        raise RuntimeError(f"{' '.join(args)}: {result.stderr.strip()}")
    return result.stdout


def open_tun(name, address, mtu, address6=None):
    if not sys.platform.startswith("linux"):
        raise RuntimeError("TUN backend is unavailable on this platform; no interface was changed")
    if not re.fullmatch(r"[a-zA-Z0-9_-][a-zA-Z0-9_.-]{0,14}", name):
        raise ValueError("Invalid TUN interface name.")
    ipaddress.IPv4Interface(address)
    if address6 is not None:
        ipaddress.IPv6Interface(address6)
    descriptor = os.open("/dev/net/tun", os.O_RDWR | os.O_NONBLOCK)
    try:
        # IFF_TUN_EXCL: the kernel refuses (EBUSY) any existing interface of this name,
        # atomically, so we never attach to or reconfigure one we did not create. The TUN is
        # not IFF_PERSIST: closing the descriptor destroys it, which reverts addr/MTU/state.
        try:
            fcntl.ioctl(descriptor, 0x400454CA, struct.pack("16sH", name.encode(), 0x0001 | 0x1000 | 0x8000))
        except OSError as exc:
            if exc.errno == errno.EBUSY:
                raise RuntimeError(f"Interface {name} already exists; refusing to reuse it. Choose another iface in the peer profile.") from None
            raise
        netlink.add_address(name, address)
        if address6 is not None:
            netlink.add_address(name, address6)
        netlink.set_link(name, mtu=mtu)
        return descriptor
    except Exception:
        os.close(descriptor)
        raise

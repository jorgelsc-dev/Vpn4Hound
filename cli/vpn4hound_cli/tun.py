"""Linux client TUN helpers. No server, TAP mirror or firewall management."""
import fcntl
import ipaddress
import os
import re
import struct
import subprocess


def sh(*args, check=True):
    result = subprocess.run(args, capture_output=True, text=True)
    if check and result.returncode:
        raise RuntimeError(f"{' '.join(args)}: {result.stderr.strip()}")
    return result.stdout


def open_tun(name, address, mtu):
    if not re.fullmatch(r"[a-zA-Z0-9_-][a-zA-Z0-9_.-]{0,14}", name):
        raise ValueError("Invalid TUN interface name.")
    ipaddress.IPv4Interface(address)
    descriptor = os.open("/dev/net/tun", os.O_RDWR | os.O_NONBLOCK)
    try:
        fcntl.ioctl(descriptor, 0x400454CA, struct.pack("16sH", name.encode(), 0x0001 | 0x1000))
        sh("ip", "addr", "add", address, "dev", name)
        sh("ip", "link", "set", "dev", name, "mtu", str(int(mtu)), "up")
        return descriptor
    except Exception:
        os.close(descriptor)
        raise

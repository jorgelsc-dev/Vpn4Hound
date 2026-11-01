"""Dispositivos TUN (L3) y TAP (espejo para inspección) vía /dev/net/tun."""
import fcntl
import ipaddress
import os
import re
import struct
import subprocess

TUNSETIFF = 0x400454CA
IFF_TUN, IFF_TAP, IFF_NO_PI = 0x0001, 0x0002, 0x1000
_IFNAME = re.compile(r"^[a-zA-Z0-9_.-]{1,15}$")


def sh(*args: str, check: bool = True) -> str:
    r = subprocess.run(args, capture_output=True, text=True)
    if check and r.returncode:
        raise RuntimeError(f"{' '.join(args)}: {r.stderr.strip()}")
    return r.stdout


def _open(name: str, flags: int) -> int:
    if not _IFNAME.match(name):
        raise ValueError(f"nombre de interfaz inválido: {name!r}")
    fd = os.open("/dev/net/tun", os.O_RDWR | os.O_NONBLOCK)
    try:
        fcntl.ioctl(fd, TUNSETIFF, struct.pack("16sH", name.encode(), flags | IFF_NO_PI))
    except OSError:
        os.close(fd)
        raise
    return fd


def open_tun(name: str, addr_cidr: str, mtu: int) -> int:
    ipaddress.ip_interface(addr_cidr)
    fd = _open(name, IFF_TUN)
    try:
        sh("ip", "addr", "add", addr_cidr, "dev", name)
        sh("ip", "link", "set", "dev", name, "mtu", str(int(mtu)), "up")
    except BaseException:
        os.close(fd)
        raise
    return fd


def open_mirror(name: str) -> int:
    """TAP sin IP: el sniffer lo ve como una interfaz Ethernet normal."""
    fd = _open(name, IFF_TAP)
    try:
        # This is an inspection mirror, not a host IP interface. Suppress its
        # automatic IPv6 address/DAD packets before bringing it up.
        sh("ip", "link", "set", "dev", name, "addrgenmode", "none")
        sh("ip", "link", "set", "dev", name, "up")
        # No ARP/multicast: only authenticated peer traffic is mirrored.
        sh("ip", "link", "set", "dev", name, "arp", "off", "multicast", "off")
    except BaseException:
        os.close(fd)
        raise
    return fd


def peer_mac(ip: str) -> bytes:
    """MAC sintética y estable por IP de peer (02:56:xx:xx:xx:xx) para atribuir tráfico."""
    return b"\x02\x56" + ipaddress.ip_address(ip).packed


def mirror_frame(pkt: bytes, src_ip: str, dst_ip: str) -> bytes:
    return peer_mac(dst_ip) + peer_mac(src_ip) + b"\x08\x00" + pkt

"""Bounded parsing of IPv4/IPv6 packets crossing the tunnel.

The tunnel must inspect addresses and transport headers without trusting a
kernel parser or walking attacker-controlled extension-header chains forever.
This module deliberately exposes only the fields needed by forwarding and
policy decisions.
"""
from dataclasses import dataclass
import ipaddress


_IPV6_EXTENSIONS = {0, 43, 44, 51, 60}


@dataclass(frozen=True)
class PacketInfo:
    family: int
    src: ipaddress._BaseAddress
    dst: ipaddress._BaseAddress
    protocol: int
    transport_offset: int | None
    fragmented: bool


def parse_packet(packet: bytes) -> PacketInfo | None:
    """Return bounded metadata for a complete IPv4/IPv6 packet, else ``None``."""
    if not packet:
        return None
    version = packet[0] >> 4
    if version == 4:
        return _ipv4(packet)
    if version == 6:
        return _ipv6(packet)
    return None


def _ipv4(packet: bytes) -> PacketInfo | None:
    if len(packet) < 20:
        return None
    ihl = (packet[0] & 0x0F) * 4
    total = int.from_bytes(packet[2:4], "big")
    if ihl < 20 or total < ihl or total > len(packet):
        return None
    try:
        src = ipaddress.IPv4Address(packet[12:16])
        dst = ipaddress.IPv4Address(packet[16:20])
    except ipaddress.AddressValueError:
        return None
    fragment = int.from_bytes(packet[6:8], "big")
    return PacketInfo(4, src, dst, packet[9], ihl if not fragment & 0x1FFF else None,
                      bool(fragment & 0x3FFF))


def _ipv6(packet: bytes) -> PacketInfo | None:
    if len(packet) < 40:
        return None
    payload_end = 40 + int.from_bytes(packet[4:6], "big")
    if payload_end > len(packet):
        return None
    try:
        src = ipaddress.IPv6Address(packet[8:24])
        dst = ipaddress.IPv6Address(packet[24:40])
    except ipaddress.AddressValueError:
        return None
    next_header, offset, fragmented = packet[6], 40, False
    # Eight headers and 256 bytes is enough for valid traffic while bounding
    # CPU spent on deliberately pathological extension chains.
    for _ in range(8):
        if next_header not in _IPV6_EXTENSIONS:
            break
        if next_header == 44:  # Fragment
            if offset + 8 > payload_end:
                return None
            fragment = int.from_bytes(packet[offset + 2:offset + 4], "big")
            fragmented = True
            next_header = packet[offset]
            offset += 8
            if fragment >> 3:
                return PacketInfo(6, src, dst, next_header, None, True)
            continue
        if offset + 2 > payload_end:
            return None
        next = packet[offset]
        if next_header == 51:  # Authentication Header: length is in 32-bit words minus 2.
            length = (packet[offset + 1] + 2) * 4
        else:
            length = (packet[offset + 1] + 1) * 8
        if length < 8 or offset + length > payload_end:
            return None
        offset += length
        next_header = next
        if offset > 40 + 256:
            return None
    else:
        return None
    if next_header in _IPV6_EXTENSIONS:
        return None
    transport = None if next_header == 59 or fragmented else offset
    return PacketInfo(6, src, dst, next_header, transport, fragmented)

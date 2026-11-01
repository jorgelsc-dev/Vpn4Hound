"""Minimal rtnetlink client (stdlib only): links, addresses, routes and policy rules.

Replaces iproute2 subprocesses for every network change the client makes. Structures and
constants follow linux/netlink.h, linux/rtnetlink.h, linux/if_addr.h and linux/fib_rules.h.
"""
import errno
import ipaddress
import itertools
import os
import socket
import struct

NETLINK_ROUTE = 0
REQUEST, ACK, DUMP, CREATE_EXCL = 0x1, 0x4, 0x300, 0x400 | 0x200
ERROR, DONE = 2, 3
NEWLINK, NEWADDR, NEWROUTE, DELROUTE, GETROUTE, NEWRULE, DELRULE, GETRULE = 16, 20, 24, 25, 26, 32, 33, 34
IFLA_MTU, IFA_ADDRESS, IFA_LOCAL = 4, 1, 2
RTA_OIF, RTA_TABLE = 4, 15
FRA_DST, FRA_IIFNAME, FRA_PRIORITY, FRA_TABLE = 1, 3, 6, 15
FR_ACT_TO_TBL, FR_ACT_PROHIBIT = 1, 8
MAIN = 254
_HEADER = "=BBBBBBBBI"  # rtmsg and fib_rule_hdr share this 12-byte layout
_sequence = itertools.count(1)


def _attr(kind, value):
    data = value if isinstance(value, bytes) else struct.pack("=I", value)
    return struct.pack("=HH", 4 + len(data), kind) + data + b"\0" * (-len(data) % 4)


def _attrs(data):
    found = {}
    while len(data) >= 4:
        length, kind = struct.unpack_from("=HH", data)
        if length < 4:
            break
        found[kind & 0x3FFF] = data[4:length]
        data = data[(length + 3) & ~3:]
    return found


def _u32(attrs, kind, default):
    return struct.unpack("=I", attrs[kind][:4])[0] if kind in attrs else default


def _raise(code):
    if code in (errno.EPERM, errno.EACCES):
        raise PermissionError(code, "Network configuration needs CAP_NET_ADMIN (run the client as root)")
    raise OSError(code, os.strerror(code))


def request(kind, flags, payload):
    """Send one rtnetlink request; return reply bodies (dumps) or [] once acknowledged."""
    seq = next(_sequence)
    with socket.socket(socket.AF_NETLINK, socket.SOCK_RAW, NETLINK_ROUTE) as sock:
        sock.bind((0, 0))
        sock.sendall(struct.pack("=IHHII", 16 + len(payload), kind, REQUEST | flags, seq, 0) + payload)
        replies = []
        while True:
            data, offset = sock.recv(1 << 16), 0
            while offset + 16 <= len(data):
                length, message, _flags, message_seq, _pid = struct.unpack_from("=IHHII", data, offset)
                if length < 16:
                    raise OSError(errno.EPROTO, "Malformed netlink reply")
                body = data[offset + 16:offset + length]
                offset += (length + 3) & ~3
                if message_seq != seq:
                    continue
                if message == ERROR:
                    code = -struct.unpack_from("=i", body)[0]
                    if code:
                        _raise(code)
                    return replies
                if message == DONE:
                    return replies
                replies.append(body)


def set_link(name, mtu=None, up=True):
    payload = struct.pack("=BxHiII", socket.AF_UNSPEC, 0, socket.if_nametoindex(name), int(up), 1)  # change IFF_UP
    if mtu:
        payload += _attr(IFLA_MTU, int(mtu))
    request(NEWLINK, ACK, payload)


def add_address(name, cidr):
    interface = ipaddress.ip_interface(cidr)
    family = socket.AF_INET if isinstance(interface, ipaddress.IPv4Interface) else socket.AF_INET6
    payload = struct.pack("=BBBBI", family, interface.network.prefixlen, 0, 0, socket.if_nametoindex(name))
    request(NEWADDR, ACK | CREATE_EXCL, payload + _attr(IFA_LOCAL, interface.ip.packed) + _attr(IFA_ADDRESS, interface.ip.packed))


def default_route(add, dev, table, family=4):
    """`ip -4|-6 route add|del default dev DEV table TABLE`."""
    header = struct.pack(_HEADER, socket.AF_INET if family == 4 else socket.AF_INET6, 0, 0, 0, table if table < 256 else 0,
                         3 if add else 0, 253 if add else 255, 1 if add else 0, 0)  # boot/link/unicast; del: wildcards
    payload = header + _attr(RTA_TABLE, table) + _attr(RTA_OIF, socket.if_nametoindex(dev))
    request(NEWROUTE if add else DELROUTE, ACK | (CREATE_EXCL if add else 0), payload)


def rule(add, family, priority, table=None, dst=None, iif="lo"):
    """`ip -4|-6 rule add|del pref P iif IIF [to DST] lookup TABLE|prohibit`."""
    network = ipaddress.ip_network(dst) if dst else None
    header = struct.pack(_HEADER, socket.AF_INET if family == 4 else socket.AF_INET6, network.prefixlen if network else 0,
                         0, 0, table if table and table < 256 else 0, 0, 0, FR_ACT_TO_TBL if table else FR_ACT_PROHIBIT, 0)
    payload = header + _attr(FRA_PRIORITY, priority) + _attr(FRA_IIFNAME, iif.encode() + b"\0")
    if network:
        payload += _attr(FRA_DST, network.network_address.packed)
    if table:
        payload += _attr(FRA_TABLE, table)
    request(NEWRULE if add else DELRULE, ACK | (CREATE_EXCL if add else 0), payload)


def rules(family):
    """[{"priority", "table"}] for every policy rule of the family."""
    found = []
    for body in request(GETRULE, DUMP, struct.pack(_HEADER, socket.AF_INET if family == 4 else socket.AF_INET6, 0, 0, 0, 0, 0, 0, 0, 0)):
        attrs = _attrs(body[12:])
        found.append({"priority": _u32(attrs, FRA_PRIORITY, 0), "table": _u32(attrs, FRA_TABLE, body[4])})
    return found


def routes(table, family=4):
    """Number of routes in `table` for one address family."""
    bodies = request(GETROUTE, DUMP, struct.pack(_HEADER, socket.AF_INET if family == 4 else socket.AF_INET6, 0, 0, 0, 0, 0, 0, 0, 0))
    return sum(_u32(_attrs(body[12:]), RTA_TABLE, body[4]) == table for body in bodies)


def apply(spec, add):
    """Apply or remove one journaled change; specs are plain JSON so a later run can undo them."""
    if spec["kind"] == "rule":
        rule(add, spec["family"], spec["priority"], spec.get("table"), spec.get("dst"))
    elif spec["kind"] == "route":
        default_route(add, spec["dev"], spec["table"], spec.get("family", 4))
    else:
        raise ValueError(f"unknown network change {spec['kind']!r}")

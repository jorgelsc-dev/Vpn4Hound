"""Server-side TUN/NAT isolation. Never install client policy routes on the host."""
from contextlib import contextmanager
import ipaddress
import json
import os
from pathlib import Path
import re
import secrets
import time

from . import tun
from .nat import Nat

NETNS_DIR = Path("/run/netns")
SERVER_NAMESPACE = re.compile(r"v4hs-[0-9a-f]{8}\Z")
HOST_LINK = re.compile(r"v4hh[0-9a-f]{8}\Z")
CLONE_NEWNET = 0x40000000


@contextmanager
def namespace(name):
    if not SERVER_NAMESPACE.fullmatch(name):
        raise ValueError("Invalid server network namespace.")
    if not hasattr(os, "setns"):
        raise RuntimeError("Server isolation requires Linux network namespaces and Python os.setns.")
    original = os.open("/proc/self/ns/net", os.O_RDONLY)
    target = None
    try:
        target = os.open(NETNS_DIR / name, os.O_RDONLY)
        os.setns(target, CLONE_NEWNET)
        try:
            yield
        finally:
            os.setns(original, CLONE_NEWNET)
    finally:
        if target is not None:
            os.close(target)
        os.close(original)


def journal_path() -> Path:
    return Path(os.environ.get("VPN4HOUND_RUN", "/run/vpn4hound")) / "network-owned.json"


def _alive(pid) -> bool:
    try:
        return type(pid) is int and pid > 0 and b"vpn4hound" in Path(f"/proc/{pid}/cmdline").read_bytes()
    except OSError:
        return False


def recover_crashed() -> dict | None:
    """After a crash, remove only what the dead server recorded as its own: its tagged rules, link and namespace."""
    path = journal_path()
    try:
        owned = json.loads(path.read_text()) if path.is_file() and not path.is_symlink() else None
    except (OSError, ValueError):
        owned = None
    if not isinstance(owned, dict):
        return None
    if _alive(owned.get("pid")):
        raise RuntimeError("Another Vpn4hound server still owns its isolated network; stop it first.")
    removed = {"rules": 0, "namespace": None, "hostLink": None}
    for rule in owned.get("hostRules", []):
        # Only exact delete commands for vpn4hound-tagged rules are replayed; anything else in the file is ignored.
        if (isinstance(rule, list) and len(rule) > 6 and all(isinstance(a, str) for a in rule)
                and rule[0] in ("iptables", "ip6tables") and "-D" in rule and rule[-4:] == ["-m", "comment", "--comment", "vpn4hound"]):
            tun.sh(*rule, check=False)
            removed["rules"] += 1
    for key, target in (("4", "/proc/sys/net/ipv4/ip_forward"), ("6", "/proc/sys/net/ipv6/conf/all/forwarding")):
        value = (owned.get("forwarding") or {}).get(key)
        if value in ("0", "1"):
            try:
                Path(target).write_text(value)
            except OSError:
                pass
    if isinstance(owned.get("hostLink"), str) and HOST_LINK.fullmatch(owned["hostLink"]):
        tun.sh("ip", "link", "del", owned["hostLink"], check=False)
        removed["hostLink"] = owned["hostLink"]
    if isinstance(owned.get("namespace"), str) and SERVER_NAMESPACE.fullmatch(owned["namespace"]):
        tun.sh("ip", "netns", "del", owned["namespace"], check=False)
        removed["namespace"] = owned["namespace"]
    path.unlink(missing_ok=True)
    return removed


def active_namespace(run):
    """Only a fresh isolated server can host transparent MITM; no host fallback."""
    try:
        status = json.loads((Path(run) / "status.json").read_text())
        name = status.get("network_namespace", "")
        if status.get("role") != "server" or not isinstance(name, str) or not SERVER_NAMESPACE.fullmatch(name):
            raise ValueError
        if not 0 <= time.time() - status["updated"] < 15 or not (NETNS_DIR / name).exists():
            raise ValueError
        return name
    except (OSError, ValueError, TypeError, KeyError):
        raise ValueError("Start the isolated server listener first and wait until it is ready. MITM will not run in the host network.") from None


def transit_network(cfg):
    occupied = [ipaddress.IPv4Network(cfg["subnet"])]
    routes = json.loads(tun.sh("ip", "-j", "-4", "route", "show", "table", "all"))
    for route in routes:
        destination = route.get("dst", "default")
        if destination == "default":
            continue
        occupied.append(ipaddress.IPv4Network(destination, strict=False))
    for pool in ("172.31.252.0/22", "10.255.252.0/22", "192.168.252.0/22"):
        for candidate in ipaddress.IPv4Network(pool).subnets(new_prefix=30):
            if not any(candidate.overlaps(network) for network in occupied):
                return candidate
    raise ValueError("No unused transit subnet is available for the isolated server.")


def transit6_network(cfg):
    occupied = [ipaddress.IPv6Network(cfg["subnet6"])]
    routes = json.loads(tun.sh("ip", "-j", "-6", "route", "show", "table", "all") or "[]")
    for route in routes:
        destination = route.get("dst", "default")
        if destination != "default":
            occupied.append(ipaddress.IPv6Network(destination, strict=False))
    pool = ipaddress.IPv6Network("fd00:ffff:fc00::/48")
    for candidate in pool.subnets(new_prefix=126):
        if not any(candidate.overlaps(network) for network in occupied):
            return candidate
    raise ValueError("No unused IPv6 transit subnet is available for the isolated server.")


class ServerNetwork:
    def __init__(self, cfg):
        self.cfg = cfg
        suffix = secrets.token_hex(4)
        self.name, self.host_link, self.peer_link = "v4hs-" + suffix, "v4hh" + suffix, "v4hp" + suffix
        self.transit = None
        self.transit6 = None
        self.host_nat = self.inner_nat = None
        self.created_namespace = self.created_link = False
        self.tun_fd = self.mirror_fd = None

    def _journal(self):
        nat = self.host_nat
        data = {"pid": os.getpid(), "namespace": self.name, "hostLink": self.host_link,
                "hostRules": list(getattr(nat, "_rules", [])),
                "forwarding": {"4": getattr(nat, "_prev", None), "6": getattr(nat, "_prev6", None)}}
        path = journal_path()
        path.parent.mkdir(parents=True, exist_ok=True)
        tmp = path.with_name(".network-owned.json.tmp")
        fd = os.open(tmp, os.O_WRONLY | os.O_CREAT | os.O_TRUNC | os.O_NOFOLLOW, 0o600)
        with os.fdopen(fd, "w") as f:
            json.dump(data, f)
        os.replace(tmp, path)

    def details(self):
        ipv6_ready = bool(self.cfg.get("subnet6") and self.host_nat and self.host_nat.wan6)
        return {"wan": self.host_nat.wan if self.host_nat else None, "hostLink": self.host_link,
                "transitSubnet": str(self.transit) if self.transit else None, "routeTable": "main",
                "ipv6": {"configured": bool(self.cfg.get("subnet6")),
                         "egress": "nat66" if ipv6_ready else "unsupported" if self.cfg.get("subnet6") else "disabled",
                         "wan": self.host_nat.wan6 if self.host_nat and self.cfg.get("subnet6") else None,
                         "transitSubnet": str(self.transit6) if self.transit6 else None,
                         "reason": "" if ipv6_ready else getattr(self.host_nat, "ipv6_error", "IPv6 uplink unavailable") if self.cfg.get("subnet6") else "not configured"}}

    def up(self):
        network = ipaddress.IPv4Network(self.cfg["subnet"])
        if network.prefixlen == 0 or network.num_addresses < 4 or self.cfg["server_ip"] != str(network[1]):
            raise ValueError("Invalid server subnet/address.")
        self.transit = transit_network(self.cfg)
        if self.cfg.get("subnet6"):
            self.transit6 = transit6_network(self.cfg)
        addresses = [f"{self.cfg['server_ip']}/{network.prefixlen}"]
        if self.cfg.get("subnet6"):
            network6 = ipaddress.IPv6Network(self.cfg["subnet6"])
            if self.cfg.get("server_ip6") != str(network6[1]):
                raise ValueError("Invalid IPv6 server subnet/address.")
            addresses.append(f"{self.cfg['server_ip6']}/{network6.prefixlen}")
        # Resolve the existing WAN before creating virtual links. This is a
        # read-only lookup; no host route, rule, resolver or connection profile
        # is replaced. A connected /30 is added only for this private veth.
        host_nat_args = {"subnet6": str(self.transit6)} if self.transit6 else {}
        self.host_nat = Nat(self.host_link, str(self.transit), **host_nat_args)
        try:
            self._journal()  # recorded before creation: deleting a name that never existed is harmless
            tun.sh("ip", "netns", "add", self.name)
            self.created_namespace = True
            tun.sh("ip", "link", "add", self.host_link, "type", "veth", "peer", "name", self.peer_link)
            self.created_link = True
            tun.sh("ip", "link", "set", self.peer_link, "netns", self.name)
            tun.sh("ip", "addr", "add", f"{self.transit[1]}/30", "dev", self.host_link)
            if self.transit6:
                tun.sh("ip", "addr", "add", f"{self.transit6[1]}/126", "dev", self.host_link)
            tun.sh("ip", "link", "set", self.host_link, "up")
            with namespace(self.name):
                tun.sh("ip", "link", "set", "lo", "up")
                tun.sh("ip", "addr", "add", f"{self.transit[2]}/30", "dev", self.peer_link)
                if self.transit6:
                    tun.sh("ip", "-6", "addr", "add", f"{self.transit6[2]}/126", "dev", self.peer_link)
                tun.sh("ip", "link", "set", self.peer_link, "up")
                tun.sh("ip", "route", "add", "default", "via", str(self.transit[1]), "dev", self.peer_link)
                if self.transit6:
                    tun.sh("ip", "-6", "route", "add", "default", "via", str(self.transit6[1]), "dev", self.peer_link)
                self.tun_fd = tun.open_tun(self.cfg["iface"], addresses, self.cfg["mtu"])
                self.mirror_fd = tun.open_mirror(self.cfg["mirror"])
                inner_nat_args = {"subnet6": self.cfg["subnet6"], "wan6": self.peer_link} if self.cfg.get("subnet6") else {}
                self.inner_nat = Nat(self.cfg["iface"], self.cfg["subnet"], wan=self.peer_link,
                                     **inner_nat_args)
                self.inner_nat.up()
            self.host_nat.up()
            self._journal()
        except BaseException:
            self.close()
            raise
        return self.tun_fd, self.mirror_fd

    def close(self):
        try:
            if self.host_nat is not None:
                self.host_nat.down()
                self.host_nat = None
            if self.inner_nat is not None:
                with namespace(self.name):
                    self.inner_nat.down()
                self.inner_nat = None
        finally:
            for field in ("tun_fd", "mirror_fd"):
                fd = getattr(self, field)
                if fd is not None:
                    os.close(fd)
                    setattr(self, field, None)
            if self.created_link:
                tun.sh("ip", "link", "del", self.host_link, check=False)
                self.created_link = False
            if self.created_namespace:
                tun.sh("ip", "netns", "del", self.name, check=False)
                self.created_namespace = False
            journal_path().unlink(missing_ok=True)

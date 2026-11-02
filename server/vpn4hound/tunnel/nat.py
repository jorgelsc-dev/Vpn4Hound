"""Reenvío IP + NAT del servidor. Reglas marcadas y revertidas al salir."""
import ipaddress
import json
import re

from .native import run as sh

FWD = "/proc/sys/net/ipv4/ip_forward"
FWD6 = "/proc/sys/net/ipv6/conf/all/forwarding"
TAG = ["-m", "comment", "--comment", "vpn4hound"]


def default_iface(family=4) -> str:
    # A local route lookup follows the CLI's iif-lo policy and can return
    # vpn4h1 while a client is reconnecting. Server-forwarded egress uses the
    # ordinary gateway, so select its main-table default without that policy.
    routes = json.loads(sh("ip", "-j", f"-{family}", "route", "show", "table", "main", "default"))
    candidates = []
    for route in routes:
        if route.get("type", "unicast") != "unicast" or "linkdown" in route.get("flags", []):
            continue
        for hop in route.get("nexthops", [route]):
            device = hop.get("dev", "")
            if re.fullmatch(r"[a-zA-Z0-9_.-]{1,15}", device) and "linkdown" not in hop.get("flags", []) and "dead" not in hop.get("flags", []):
                candidates.append((route.get("metric", 0), device))
    if not candidates:
        raise ValueError(f"No usable IPv{family} default gateway in table main. Connect the server's uplink before starting it.")
    return min(candidates, key=lambda candidate: candidate[0])[1]


class Nat:
    def __init__(self, tun: str, subnet: str, wan: str | None = None, subnet6: str | None = None,
                 wan6: str | None = None):
        self.tun, self.subnet = tun, str(ipaddress.ip_network(subnet))
        self.subnet6 = str(ipaddress.IPv6Network(subnet6)) if subnet6 else None
        # IPv4 and IPv6 may leave through different uplinks. Keep ``wan`` as
        # the established IPv4/public status field and resolve IPv6
        # independently unless an explicit namespace-local link is supplied.
        self.wan = wan or default_iface(4)
        self.ipv6_error = ""
        if self.subnet6:
            try:
                self.wan6 = wan6 or wan or default_iface(6)
            except ValueError as exc:
                # IPv6 is optional. Keep IPv4 forwarding available and make
                # the degradation visible through ServerNetwork.details().
                self.wan6 = None
                self.ipv6_error = str(exc)
        else:
            self.wan6 = None
        self._prev = None
        self._rules: list[list[str]] = []
        self._prev6 = None

    def up(self) -> None:
        self._prev = open(FWD).read().strip()
        if self.subnet6 and self.wan6:
            self._prev6 = open(FWD6).read().strip()
        try:
            open(FWD, "w").write("1")
            for r in (
                ["-t", "nat", "POSTROUTING", "-s", self.subnet, "-o", self.wan, "-j", "MASQUERADE"],
                ["FORWARD", "-i", self.tun, "-s", self.subnet, "-o", self.wan, "-j", "ACCEPT"],
                ["FORWARD", "-i", self.wan, "-o", self.tun, "-d", self.subnet, "-m", "conntrack", "--ctstate", "RELATED,ESTABLISHED", "-j", "ACCEPT"],
            ):
                self._add(r)
            if self.subnet6 and self.wan6:
                open(FWD6, "w").write("1")
                for r in (
                    ["-t", "nat", "POSTROUTING", "-s", self.subnet6, "-o", self.wan6, "-j", "MASQUERADE"],
                    ["FORWARD", "-i", self.tun, "-s", self.subnet6, "-o", self.wan6, "-j", "ACCEPT"],
                    ["FORWARD", "-i", self.wan6, "-o", self.tun, "-d", self.subnet6, "-m", "conntrack", "--ctstate", "RELATED,ESTABLISHED", "-j", "ACCEPT"],
                ):
                    self._add(r, "ip6tables")
        except BaseException:
            self.down()
            raise

    def _add(self, rule: list[str], binary="iptables") -> None:
        pre = rule[:2] if rule[0] == "-t" else []
        body = rule[2:] if pre else rule
        sh(binary, *pre, "-I", body[0], *body[1:], *TAG)
        self._rules.append([binary, *pre, "-D", body[0], *body[1:], *TAG])

    def down(self) -> None:
        for cmd in reversed(self._rules):
            sh(*cmd, check=False)
        self._rules.clear()
        if self._prev is not None:
            open(FWD, "w").write(self._prev)
            self._prev = None
        if self._prev6 is not None:
            open(FWD6, "w").write(self._prev6)
            self._prev6 = None

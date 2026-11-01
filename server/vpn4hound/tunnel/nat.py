"""Reenvío IP + NAT del servidor. Reglas marcadas y revertidas al salir."""
import ipaddress
import json
import re

from .native import run as sh

FWD = "/proc/sys/net/ipv4/ip_forward"
TAG = ["-m", "comment", "--comment", "vpn4hound"]


def default_iface() -> str:
    # A local route lookup follows the CLI's iif-lo policy and can return
    # vpn4h1 while a client is reconnecting. Server-forwarded egress uses the
    # ordinary gateway, so select its main-table default without that policy.
    routes = json.loads(sh("ip", "-j", "-4", "route", "show", "table", "main", "default"))
    candidates = []
    for route in routes:
        if route.get("type", "unicast") != "unicast" or "linkdown" in route.get("flags", []):
            continue
        for hop in route.get("nexthops", [route]):
            device = hop.get("dev", "")
            if re.fullmatch(r"[a-zA-Z0-9_.-]{1,15}", device) and "linkdown" not in hop.get("flags", []) and "dead" not in hop.get("flags", []):
                candidates.append((route.get("metric", 0), device))
    if not candidates:
        raise ValueError("No usable IPv4 default gateway in table main. Connect the server's uplink before starting it.")
    return min(candidates, key=lambda candidate: candidate[0])[1]


class Nat:
    def __init__(self, tun: str, subnet: str, wan: str | None = None):
        self.tun, self.subnet = tun, str(ipaddress.ip_network(subnet))
        self.wan = wan or default_iface()
        self._prev = None
        self._rules: list[list[str]] = []

    def up(self) -> None:
        self._prev = open(FWD).read().strip()
        try:
            open(FWD, "w").write("1")
            for r in (
                ["-t", "nat", "POSTROUTING", "-s", self.subnet, "-o", self.wan, "-j", "MASQUERADE"],
                ["FORWARD", "-i", self.tun, "-s", self.subnet, "-o", self.wan, "-j", "ACCEPT"],
                ["FORWARD", "-i", self.wan, "-o", self.tun, "-d", self.subnet, "-m", "conntrack", "--ctstate", "RELATED,ESTABLISHED", "-j", "ACCEPT"],
            ):
                self._add(r)
        except BaseException:
            self.down()
            raise

    def _add(self, rule: list[str]) -> None:
        pre = rule[:2] if rule[0] == "-t" else []
        body = rule[2:] if pre else rule
        sh("iptables", *pre, "-I", body[0], *body[1:], *TAG)
        self._rules.append(["iptables", *pre, "-D", body[0], *body[1:], *TAG])

    def down(self) -> None:
        for cmd in reversed(self._rules):
            sh(*cmd, check=False)
        self._rules.clear()
        if self._prev is not None:
            open(FWD, "w").write(self._prev)
            self._prev = None

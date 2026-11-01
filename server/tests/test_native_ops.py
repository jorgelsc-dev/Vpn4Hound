from types import SimpleNamespace

import pytest

from vpn4hound.tunnel import nat
from vpn4hound.tunnel.native import NativeOps


def test_native_ops_uses_argv_without_shell_and_validates_executable():
    calls = []

    def runner(args, **kwargs):
        calls.append((args, kwargs))
        return SimpleNamespace(returncode=0, stdout='[]', stderr='')

    ops = NativeOps(runner)
    assert ops.run("ip", "-j", "route", "show") == "[]"
    assert calls == [(("ip", "-j", "route", "show"), {"capture_output": True, "text": True, "check": False})]
    with pytest.raises(ValueError):
        ops.run("sh", "-c", "echo unsafe")
    with pytest.raises(ValueError):
        ops.run("ip", "addr\x00add")


def test_nat_rolls_back_rules_and_forwarding_when_a_rule_fails(tmp_path, monkeypatch):
    forwarding = tmp_path / "ip_forward"
    forwarding.write_text("0")
    monkeypatch.setattr(nat, "FWD", str(forwarding))
    calls = []

    def run(*args, **kwargs):
        calls.append((args, kwargs))
        if args[0] == "iptables" and "-I" in args and sum(1 for item in calls if "-I" in item[0]) == 2:
            raise RuntimeError("injected rule failure")
        return ""

    monkeypatch.setattr(nat, "sh", run)
    gateway = nat.Nat("vpn4h0", "10.77.0.0/24", wan="eth-test")
    with pytest.raises(RuntimeError, match="injected"):
        gateway.up()
    assert forwarding.read_text() == "0"
    deletes = [args for args, _kwargs in calls if "-D" in args]
    assert len(deletes) == 1 and gateway._rules == []

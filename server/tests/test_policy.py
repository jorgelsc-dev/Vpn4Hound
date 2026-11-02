import ipaddress
import json
import os
import time

import pytest

from test_server_logic import setup
from test_web_service import lab, certificates, web_request  # noqa: F401  (fixtures)
from test_web_rbac import login
from vpn4hound import policy, snapshots
from vpn4hound.tunnel import config

JSON = {"Content-Type": "application/json"}


def packet(dst="8.8.8.8", proto=6, dport=443, sport=40000, src="10.77.0.2", fragment=0):
    body = sport.to_bytes(2, "big") + dport.to_bytes(2, "big") + bytes(16)
    total = 20 + len(body)
    header = bytes([0x45, 0]) + total.to_bytes(2, "big") + bytes(2) + fragment.to_bytes(2, "big") + bytes([64, proto]) + bytes(2)
    return header + ipaddress.IPv4Address(src).packed + ipaddress.IPv4Address(dst).packed + body


DOC = {"default": "allow", "groups": {"kids": ["phone"]}, "rules": [
    {"id": "no-smb", "priority": 100, "action": "drop", "peers": ["@kids"], "proto": ["tcp"], "ports": [[445, 445]]},
    {"id": "lan-ok", "priority": 100, "action": "allow", "peers": ["phone"], "dst": ["192.168.0.0/16"]},
    {"id": "old", "action": "drop", "state": "deleted"},
]}


@pytest.mark.parametrize("bad", [
    {"rules": [{"id": "a", "action": "maybe"}]}, {"rules": [{"id": "a", "action": "drop"}, {"id": "a", "action": "drop"}]},
    {"rules": [{"id": "a", "action": "drop", "dst": ["10.0.0.1/8"]}]}, {"rules": [{"id": "a", "action": "drop", "peers": ["@nope"]}]},
    {"rules": [{"id": "a", "action": "drop", "ports": [[90, 80]]}]}, {"default": "reject"}, {"rules": [{"id": "a", "action": "drop", "sql": "x"}]},
])
def test_invalid_policies_are_rejected(bad):
    with pytest.raises(ValueError):
        policy.compile_policy(bad)


def test_priority_ties_are_deterministic_and_tombstones_are_kept():
    compiled = policy.compile_policy(DOC)
    assert [r.id for r in compiled.rules] == ["lan-ok", "no-smb"] and compiled.tombstones == ("old",)
    enforcer = policy.Enforcer(compiled)
    assert enforcer.decide("phone", packet(dst="192.168.1.5", dport=445)) == (True, "lan-ok")  # same priority, id order
    assert enforcer.decide("phone", packet(dport=445)) == (False, "no-smb")
    assert enforcer.decide("laptop", packet(dport=445)) == (True, "default")


def test_unknown_port_of_a_fragment_cannot_bypass_a_block():
    enforcer = policy.Enforcer(policy.compile_policy(DOC))
    assert enforcer.decide("phone", packet(dport=445, fragment=100))[0] is False
    allow_only = policy.Enforcer(policy.compile_policy({"default": "drop", "rules": [{"id": "web", "action": "allow", "ports": [[443, 443]]}]}))
    assert allow_only.decide("phone", packet(dport=443, fragment=100)) == (False, "default")


def test_new_rules_spare_existing_flows_unless_terminate():
    enforcer = policy.Enforcer(policy.compile_policy({"rules": []}))
    flow = packet(dport=22)
    assert enforcer.decide("phone", flow) == (True, "default")
    enforcer.swap(policy.compile_policy({"rules": [{"id": "no-ssh", "action": "drop", "ports": [[22, 22]]}]}))
    assert enforcer.decide("phone", flow) == (True, "existing-flow")
    assert enforcer.decide("phone", packet(dport=22, sport=40001)) == (False, "no-ssh")  # new flow
    enforcer.swap(policy.compile_policy({"rules": [{"id": "no-ssh", "action": "drop", "ports": [[22, 22]], "terminate": True}]}))
    assert enforcer.decide("phone", flow) == (False, "no-ssh")


def test_flow_table_is_bounded_under_saturation(monkeypatch):
    monkeypatch.setattr(policy, "FLOW_TABLE", 100)
    enforcer = policy.Enforcer()
    for port in range(1000, 3000):
        enforcer.decide("phone", packet(sport=port))
    assert len(enforcer.flows) == 100


def test_server_enforces_reloads_and_keeps_policy_on_invalid_file(tmp_path, monkeypatch):
    srv, cli, _srv_sock, cli_sock, r = setup(tmp_path, monkeypatch)
    os.set_blocking(r, False)
    send = lambda pkt: (cli.on_tun(pkt), srv.on_udp(cli_sock.out[-1][0], ("1.2.3.4", 5555)))
    (config.home() / "policy.json").write_text(json.dumps({"rules": [{"id": "no-dns", "action": "drop", "peers": ["phone"], "proto": ["udp"], "ports": [[53, 53]]}]}))
    srv.load_policy()
    send(packet(proto=17, dport=53))
    assert srv.traffic["policyDropped"] == 1
    assert srv.status()["peers"][0]["policyDecision"] == {
        "allowed": False, "reason": "no-dns", "version": srv.policy.policy.version}
    with pytest.raises(BlockingIOError):
        os.read(r, 100)  # never reached the TUN
    send(packet(proto=6, dport=443))
    assert os.read(r, 100)
    assert srv.status()["peers"][0]["policyDecision"] == {
        "allowed": True, "reason": "default", "version": srv.policy.policy.version}
    version = srv.policy.policy.version
    time.sleep(0.01)
    (config.home() / "policy.json").write_text("{ not json")
    srv.load_policy()
    assert srv.policy.policy.version == version and srv.policy.error and srv.status()["policy"]["error"]


def test_simulation_previews_impact_without_side_effects():
    rows = [{"src_ip": "10.77.0.2", "dst_ip": "8.8.8.8", "dst_port": 445, "proto": "tcp"},
            {"src_ip": "10.77.0.2", "dst_ip": "8.8.8.8", "dst_port": 53, "proto": "udp"},
            {"src_ip": "1.1.1.1", "dst_ip": "8.8.8.8", "dst_port": 445, "proto": "tcp"}]
    result = policy.simulate(DOC, rows, {"10.77.0.2": "phone"})
    assert result["impact"] == {"drop:no-smb": 1, "allow:default": 1} and result["evaluated"] == 2


def test_panel_saves_validated_policy_snapshots_it_and_restricts_roles(lab):
    with lab() as (ui, _proxy, _origin):
        config.init_server()
        post = lambda path, doc: web_request(ui, path, method="POST", body=json.dumps({"document": doc}), headers=JSON)[0]
        assert post("/api/manage/policy", {"default": "maybe"}) == 400 and not (config.home() / "policy.json").exists()
        assert post("/api/manage/policy", DOC) == 200
        state = json.loads(web_request(ui, "/api/manage/policy")[2])
        assert state["document"] == DOC and state["version"] == policy.compile_policy(DOC).version
        assert post("/api/manage/policy", {"rules": []}) == 200
        assert any("policy.json" in m["files"] for m in snapshots.list_snapshots())  # rollback possible
        analyst = login(ui, "analyst")
        assert analyst("/api/manage/policy/simulate", "POST", {"document": DOC}) == 200
        assert analyst("/api/manage/policy", "POST", {"document": DOC}) == 403

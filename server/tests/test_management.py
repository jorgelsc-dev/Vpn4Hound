import json
from pathlib import Path
import sqlite3
import time

import pytest

from vpn4hound import cli
from vpn4hound.tunnel import config
from test_web_service import lab, certificates, web_request


@pytest.fixture(autouse=True)
def local_hints_only(monkeypatch):
    monkeypatch.setattr("vpn4hound.web.management.endpoint_suggestion", lambda _server: {
        "suggestedHost": "192.0.2.44", "suggestedPort": 51821, "addressSource": "listen",
    })


class Process:
    counter = 7000

    def __init__(self):
        Process.counter += 1
        self.pid, self.code, self.terminated = Process.counter, None, False

    def poll(self):
        return self.code

    def terminate(self):
        self.terminated, self.code = True, -15

    def wait(self, timeout=None):
        return self.code


def action(server, path, data=None):
    status, _headers, body = web_request(server, "/api/manage/" + path, method="POST",
                                       body=json.dumps(data or {}), headers={"Content-Type": "application/json"})
    return status, json.loads(body)


def test_web_initializes_adds_downloads_edits_and_revokes_full_peers(lab):
    with lab() as (ui, _proxy, _origin):
        assert json.loads(web_request(ui, "/api/manage/state")[2])["initialized"] is False
        assert action(ui, "init", {"listen": "0.0.0.0:51821", "subnet": "10.77.0.0/24"})[0] == 200
        server_private = config.load()["private_key"]
        assert action(ui, "peers", {"name": "phone", "endpoint": "192.0.2.44:51821"})[0] == 200
        status, _headers, exported = web_request(ui, "/api/manage/peers/phone/download")
        first = json.loads(exported)
        assert status == 200 and first["full_tunnel"] is True
        assert first["server"] == "192.0.2.44:51821"
        assert action(ui, "peers/phone/edit", {"endpoint": "vpn.example.com:12345", "dns": ["1.1.1.1"]})[0] == 200
        second = json.loads(web_request(ui, "/api/manage/peers/phone/download")[2])
        assert second["private_key"] == first["private_key"] and second["server"] == "vpn.example.com:12345"
        snapshot = web_request(ui, "/api/manage/state")[2].decode()
        assert server_private not in snapshot and first["private_key"] not in snapshot
        assert "PRIVATE KEY" not in snapshot
        assert action(ui, "peers/phone/remove", {"confirm": "wrong"})[0] == 400
        assert action(ui, "peers/phone/remove", {"confirm": "phone"})[0] == 200
        assert config.list_peers() == []


def test_existing_configuration_is_never_overwritten_by_init(lab):
    with lab() as (ui, _proxy, _origin):
        config.init_server()
        before = (config.home() / "server.json").read_bytes()
        assert action(ui, "init")[0] == 409
        assert (config.home() / "server.json").read_bytes() == before


@pytest.mark.parametrize("name", ["../server", "../../escape", "/tmp/escape", "a/b", "a\\b"])
def test_web_peer_paths_and_names_cannot_traverse(lab, name):
    with lab() as (ui, _proxy, _origin):
        config.init_server()
        before = (config.home() / "server.json").read_bytes()
        assert action(ui, "peers", {"name": name, "endpoint": "vpn.example.com:51821"})[0] == 400
        assert (config.home() / "server.json").read_bytes() == before


def test_server_settings_validate_and_preserve_private_keys(lab):
    with lab() as (ui, _proxy, _origin):
        config.init_server()
        private = config.load()["private_key"]
        assert action(ui, "server", {"listen": "0.0.0.0:12345", "mtu": 1280, "client_dns": ["1.1.1.1"]})[0] == 200
        assert config.load()["private_key"] == private and config.load()["mtu"] == 1280
        assert action(ui, "server", {"private_key": "fake-key"})[0] == 400
        assert action(ui, "server", {"iface": "../escape"})[0] == 400
        assert action(ui, "server", {"iface": "vpn4m0"})[0] == 400
        assert action(ui, "server", {"client_dns": ["127.0.0.53"]})[0] == 400
        config.add_peer("phone", "vpn.example.com:12345")
        assert action(ui, "server", {"subnet": "10.78.0.0/24"})[0] == 400
        assert json.loads(config.export_peer("phone"))["dns"] == ["1.1.1.1"]


def test_owned_service_lifecycle_uses_fixed_arguments_and_graceful_stop(lab):
    with lab() as (ui, _proxy, _origin):
        config.init_server()
        calls, processes = [], []

        def spawn(command, **kwargs):
            calls.append((command, {key: value for key, value in kwargs.items() if key != "env"}))
            kwargs["stdout"].write(b"temporary service log\n")
            process = Process()
            processes.append(process)
            return process

        ui.manager.spawn = spawn
        assert action(ui, "services/vpn/start")[0] == 200
        assert calls[0][0][-3:] == ["-m", "vpn4hound.cli", "up"]
        assert "shell" not in calls[0][1]
        assert action(ui, "services/vpn/start")[0] == 200 and len(calls) == 1
        assert action(ui, "server", {"mtu": 1280})[0] == 400
        assert action(ui, "services/vpn/restart")[0] == 200
        assert processes[0].terminated and len(calls) == 2
        mitm_status, mitm_result = action(ui, "services/mitm/start")
        assert mitm_status == 200 and "empty TLS scope" in mitm_result["message"]
        assert calls[-1][0][-2:] == ["mitm", "run"]
        assert "temporary service log" in json.loads(web_request(ui, "/api/manage/logs/vpn")[2])["text"]
        ui.manager.close()
        assert all(process.terminated for process in processes)


def test_external_services_are_never_signalled_or_adopted(lab, monkeypatch):
    with lab() as (ui, _proxy, _origin):
        config.init_server()
        monkeypatch.setattr(ui.manager, "_external_status", lambda: {"updated": time.time(), "pid": 99999, "peers": []})
        ui.manager.spawn = lambda *_args, **_kwargs: pytest.fail("attempted duplicate VPN launch")
        assert action(ui, "services/vpn/start")[0] == 400
        assert action(ui, "services/vpn/stop")[0] == 200
        assert ui.manager.services()["vpn"]["external"] is True
        assert not ui.manager.children


def test_server_restart_stops_owned_mitm_before_replacing_its_namespace(lab):
    with lab() as (ui, _proxy, _origin):
        config.init_server()
        stopped = []
        class Owned(Process):
            def __init__(self, role):
                super().__init__()
                self.role = role
            def terminate(self):
                stopped.append(self.role)
                super().terminate()
        ui.manager.spawn = lambda command, **_kwargs: Owned("server" if command[-1] == "up" else "mitm")
        assert action(ui, "services/vpn/start")[0] == 200
        assert action(ui, "services/mitm/start")[0] == 200
        assert action(ui, "services/vpn/restart")[0] == 200
        assert stopped == ["mitm", "server"]
        state = ui.manager.services()
        assert state["vpn"]["running"] is True and state["mitm"]["running"] is False
        assert state["vpn"]["role"] == "server"
        ui.manager.close()


def test_mitm_requires_a_server_listener(lab):
    with lab() as (ui, _proxy, _origin):
        config.init_server()
        ui.manager.spawn = lambda *_args, **_kwargs: pytest.fail("MITM was started without the server")
        assert action(ui, "services/mitm/start")[0] == 400


def test_lightweight_inspection_status_distinguishes_saved_and_proxy_scope(lab, monkeypatch):
    with lab(all_domains=True) as (ui, _proxy, _origin):
        config._write(config.home() / "mitm.json", {"all_domains": False, "domains": [], "retain_bodies": False})
        monkeypatch.setattr(ui.manager, "snapshot", lambda: pytest.fail("Traffic status must not load peer configuration/route hints"))
        status, _headers, body = web_request(ui, "/api/inspection")
        result = json.loads(body)
        assert status == 200 and result["transparent"]["domainCount"] == 0
        assert result["transparent"]["retainBodies"] is False and result["transparent"]["managedRunning"] is False
        assert result["proxy"]["allDomains"] is True and result["proxy"]["retainBodies"] is True
        assert "private_key" not in body.decode() and "requestBody" not in body.decode()


def test_own_stale_status_does_not_block_restart(lab, monkeypatch):
    with lab() as (ui, _proxy, _origin):
        config.init_server()
        ui.manager.spawn = lambda *_args, **_kwargs: Process()
        assert action(ui, "services/vpn/start")[0] == 200
        pid = ui.manager.children["vpn"].pid
        monkeypatch.setattr(ui.manager, "_external_status", lambda: {"updated": time.time(), "pid": pid, "peers": []})
        assert action(ui, "services/vpn/restart")[0] == 200
        assert ui.manager.children["vpn"].pid != pid
        ui.manager.close()


def test_mitm_scope_and_capture_settings_apply_and_persist(lab):
    with lab() as (ui, proxy, _origin):
        assert action(ui, "mitm", {"domains": ["Example.COM"], "all_domains": True, "port": 8443})[0] == 200
        assert proxy.all_domains and proxy.domains == {"example.com"}
        assert action(ui, "web", {"request_limit": 10, "body_limit": 1024, "socks": "127.0.0.1:49152", "port": 8766, "proxy_port": 8081})[0] == 200
        assert proxy.body_limit == 1024 and proxy.connector.socks == ("127.0.0.1", 49152)
        assert json.loads((config.home() / "web.json").read_text())["request_limit"] == 10
        snapshot = ui.manager.snapshot()
        assert snapshot["web"]["nextPort"] == 8766
        assert snapshot["web"]["vpnVerified"] is False
        assert action(ui, "web", {"request_limit": 500, "body_limit": 262144})[0] == 400
        assert action(ui, "web", {"socks": "192.0.2.44:49152"})[0] == 400
        assert action(ui, "web", {"port": 8081, "proxy_port": 8081})[0] == 400
        assert action(ui, "mitm", {"domains": ["https://bad.example/"]})[0] == 400
        assert action(ui, "mitm", {"all_tcp": True, "retain_bodies": True, "body_limit": 4096})[0] == 200
        before = (config.home() / "mitm.json").read_bytes()
        settings = ui.manager.snapshot()["mitm"]
        assert settings["all_tcp"] is True and settings["retain_bodies"] is True and settings["body_limit"] == 4096
        assert action(ui, "mitm", {"bypass_domains": ["Api.Example.test", "corp.example"]})[0] == 200
        assert proxy.bypass == {"api.example.test", "corp.example"} and ui.manager.snapshot()["mitm"]["bypass_domains"] == ["api.example.test", "corp.example"]
        assert action(ui, "mitm", {"bypass_domains": ["https://bad/"]})[0] == 400 and action(ui, "mitm", {"bypass_domains": "x"})[0] == 400
        assert action(ui, "mitm", {"record_limit": 1500, "block_quic": True})[0] == 200
        assert ui.mitm_requests.limit == ui.mitm_flows.limit == 1500 and ui.manager.snapshot()["mitm"]["block_quic"] is True
        before = (config.home() / "mitm.json").read_bytes()
        for invalid in ({"all_tcp": "true"}, {"retain_bodies": 1}, {"body_limit": 5000000}, {"record_limit": 50}, {"record_limit": 99999}, {"block_quic": "yes"}):
            assert action(ui, "mitm", invalid)[0] == 400
            assert (config.home() / "mitm.json").read_bytes() == before


def test_datastore_counts_and_http_export_do_not_change_database(lab, tmp_path):
    database = tmp_path / "history.db"
    with sqlite3.connect(database) as db:
        db.execute("CREATE TABLE packets(id INTEGER)")
        db.execute("INSERT INTO packets VALUES (1)")
    before = database.read_bytes()
    with lab(packets=database) as (ui, _proxy, _origin):
        data = json.loads(web_request(ui, "/api/manage/datastore")[2])
        assert data["tables"]["packets"] == 1
        assert data["httpPersistence"] == "memory only"
        assert json.loads(web_request(ui, "/api/manage/export")[2]) == {"rows": []}
    assert database.read_bytes() == before


def test_management_mutations_require_same_origin_and_json(lab):
    with lab() as (ui, _proxy, _origin):
        assert web_request(ui, "/api/manage/init", method="POST", body="{}", headers={"Content-Type": "application/json", "Origin": "http://attacker.test"})[0] == 403
        assert web_request(ui, "/api/manage/init", method="POST", body="{}", headers={"Content-Type": "text/plain"})[0] == 415
        assert not (config.home() / "server.json").exists()


def test_no_argument_server_starts_only_web_controller(monkeypatch):
    calls = []
    monkeypatch.setattr(cli, "_cmd_web", lambda args: calls.append(args.cmd))
    cli.main([])
    assert calls == ["web"]


def test_server_package_has_no_runtime_client_modules():
    root = Path(__file__).resolve().parents[1] / "vpn4hound/tunnel"
    for name in ("client.py", "browser_client.py", "local_server.py"):
        assert not (root / name).exists()


def test_transparent_mitm_metadata_is_read_only_redacted_and_separate_from_bodies(lab):
    from vpn4hound.mitm.proxy import Log
    with lab() as (ui, _proxy, _origin):
        path = ui.mitm_requests.path
        assert json.loads(web_request(ui, "/api/mitm-requests")[2])["rows"] == []
        assert not path.exists()
        path.parent.mkdir()
        Log(str(path)).add(client="10.77.0.2", host="example.test", method="GET", path="/fixture",
                           req={"Cookie": "fixture-secret", "Accept": "text/plain"}, status=200,
                           resp={"Set-Cookie": "fixture-secret"}, up=12, down=24)
        before = path.read_bytes()
        listing = json.loads(web_request(ui, "/api/mitm-requests")[2])
        assert listing["rows"][0]["url"] == "https://example.test/fixture"
        response = web_request(ui, "/api/mitm-requests/1")[2]
        detail = json.loads(response)
        assert b"fixture-secret" not in response
        assert detail["requestHeaders"][0] == ["Cookie", "<redacted>"]
        assert detail["responseBody"]["bytes"] == 24 and detail["responseBody"]["capturedBytes"] == 0
        assert "not bodies" in detail["note"]
        assert web_request(ui, "/api/mitm-requests/999")[0] == 404
        assert path.read_bytes() == before

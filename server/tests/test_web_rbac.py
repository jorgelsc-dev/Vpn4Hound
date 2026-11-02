import json
import time

import pytest

from test_web_service import lab, certificates, web_request  # noqa: F401  (fixtures)
from test_web_auth import raw
from vpn4hound.tunnel import config
from vpn4hound.web import access as access_module

JSON = {"Content-Type": "application/json"}


def login(ui, role):
    status, _h, body = web_request(ui, "/api/manage/sessions", method="POST", body=json.dumps({"role": role}), headers=JSON)
    assert status == 200
    status, headers, _ = raw(ui, json.loads(body)["path"])
    assert status == 303
    cookie = headers["Set-Cookie"].split(";", 1)[0]
    origin = f"http://127.0.0.1:{ui.server_port}"
    return lambda path, method="GET", payload=None: raw(
        ui, path, method=method, body=None if payload is None else json.dumps(payload),
        headers={"Cookie": cookie, **({"Origin": origin, **JSON} if method == "POST" else {})})[0]


# route -> roles allowed (admin always). Status != 403 means authorized.
MATRIX = [
    ("GET", "/api/status", None, {"operator", "analyst", "auditor"}),
    ("GET", "/api/manage/state", None, {"operator", "analyst", "auditor"}),
    ("GET", "/api/manage/ca", None, {"operator", "analyst", "auditor"}),
    ("GET", "/api/packets", None, {"operator", "analyst"}),
    ("GET", "/api/flows", None, {"operator", "analyst"}),
    ("GET", "/api/manage/export", None, {"operator", "analyst"}),
    ("GET", "/api/manage/peers/phone/download", None, set()),
    ("GET", "/api/manage/audit", None, {"auditor"}),
    ("GET", "/api/manage/sessions", None, set()),
    ("GET", "/api/manage/snapshots", None, {"auditor"}),
    ("POST", "/api/manage/snapshots/restore", {"id": "x"}, set()),
    ("POST", "/api/manage/services/vpn/status", {}, {"operator"}),
    ("POST", "/api/fetch", {"url": "ftp://x"}, {"operator"}),
    ("POST", "/api/manage/mitm", {"port": 1}, set()),
    ("POST", "/api/manage/peers", {"name": "x"}, set()),
    ("POST", "/api/manage/peers/phone/remove", {"confirm": "nope"}, set()),
    ("POST", "/api/manage/ca", {"step": "x"}, set()),
    ("POST", "/api/clear", {"confirm": "clear"}, set()),
    ("POST", "/api/manage/sessions", {"role": "admin"}, set()),
]


@pytest.mark.parametrize("role", ["admin", "operator", "analyst", "auditor"])
def test_permission_matrix(lab, role):
    with lab() as (ui, _proxy, _origin):
        config.init_server()
        client = config.add_peer("phone", "vpn.example.com:51821")
        call = login(ui, role)
        for method, path, payload, allowed in MATRIX:
            status = call(path, method, payload)
            assert (status != 403) == (role == "admin" or role in allowed), (role, method, path, status)
        if role != "admin":
            assert client["private_key"] not in raw(ui, "/api/manage/peers/phone/download")[2].decode()
        assert config.list_peers() == [{"name": "phone", "ip": client["address"].split("/")[0]}]


def test_invite_is_one_time_expires_and_revocation_is_immediate(lab, monkeypatch):
    with lab() as (ui, _proxy, _origin):
        body = json.loads(web_request(ui, "/api/manage/sessions", method="POST", body=json.dumps({"role": "analyst"}), headers=JSON)[2])
        status, headers, _ = raw(ui, body["path"])
        assert status == 303
        assert raw(ui, body["path"])[0] == 401  # replayed invite
        cookie = {"Cookie": headers["Set-Cookie"].split(";", 1)[0]}
        assert raw(ui, "/api/status", headers=cookie)[0] == 200
        sessions = json.loads(web_request(ui, "/api/manage/sessions")[2])["sessions"]
        [analyst] = [s for s in sessions if s["role"] == "analyst"]
        assert web_request(ui, "/api/manage/sessions/revoke", method="POST", body=json.dumps({"id": analyst["id"]}), headers=JSON)[0] == 400
        assert web_request(ui, "/api/manage/sessions/revoke", method="POST", body=json.dumps({"id": analyst["id"], "confirm": "revoke"}), headers=JSON)[0] == 200
        assert raw(ui, "/api/status", headers=cookie)[0] == 401
        late = json.loads(web_request(ui, "/api/manage/sessions", method="POST", body=json.dumps({"role": "auditor"}), headers=JSON)[2])
        real = time.time
        monkeypatch.setattr(access_module.time, "time", lambda: real() + access_module.INVITE_TTL + 1)
        assert raw(ui, late["path"])[0] == 401


def test_idle_session_expires(lab, monkeypatch):
    with lab() as (ui, _proxy, _origin):
        call = login(ui, "analyst")
        assert call("/api/status") == 200
        real = time.time
        monkeypatch.setattr(access_module.time, "time", lambda: real() + access_module.IDLE_TTL + 1)
        assert call("/api/status") == 401


def test_cookie_post_without_origin_is_rejected(lab):
    with lab() as (ui, _proxy, _origin):
        status, headers, _ = raw(ui, f"/?token={ui.token}")
        cookie = headers["Set-Cookie"].split(";", 1)[0]
        assert ui.token not in cookie  # session id, not the bootstrap token
        assert raw(ui, "/api/clear", method="POST", body="{}", headers={"Cookie": cookie, **JSON})[0] == 403
        headers = {"Cookie": cookie, "Origin": f"http://127.0.0.1:{ui.server_port}", **JSON}
        assert raw(ui, "/api/clear", method="POST", body="{}", headers=headers)[0] == 400
        assert raw(ui, "/api/clear", method="POST", body=json.dumps({"confirm": "clear"}), headers=headers)[0] == 200


def test_invalid_credentials_are_throttled_and_audited_without_secrets(lab):
    with lab() as (ui, _proxy, _origin):
        statuses = [raw(ui, "/api/status", headers={"Authorization": "Bearer guess"})[0] for _ in range(access_module.FAILURES + 3)]
        assert statuses[0] == 401 and statuses[-1] == 429
        assert web_request(ui, "/api/status")[0] == 200  # a valid credential still works
        config.init_server()
        config.add_peer("phone", "vpn.example.com:51821")
        login(ui, "auditor")("/api/manage/peers/phone/download")
        web_request(ui, "/api/manage/peers/phone/download")
        events = json.loads(web_request(ui, "/api/manage/audit?limit=1000")[2])["events"]
        text = json.dumps(events)
        assert ui.token not in text and "guess" not in text and "PRIVATE" not in text
        assert any(e["reason"] == "throttled" for e in events)
        denied = [e for e in events if e["result"] == 403]
        assert denied and denied[-1]["role"] == "auditor" and denied[-1]["action"].endswith("/download")
        assert any(e["role"] == "admin" and e["result"] == 200 and e["target"] == "phone" for e in events)
        assert all("configVersion" in event for event in events)
        assert any(event["configVersion"] for event in events)
        assert (config.home() / "logs" / "audit.ndjson").stat().st_mode & 0o777 == 0o600

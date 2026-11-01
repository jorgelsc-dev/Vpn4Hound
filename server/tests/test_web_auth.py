import http.client
import json

import pytest

from test_web_service import lab, certificates, web_request  # noqa: F401  (fixtures)
from vpn4hound.tunnel import config


def raw(server, path, *, method="GET", headers=None, body=None):
    connection = http.client.HTTPConnection(*server.server_address, timeout=5)
    try:
        connection.request(method, path, body=body, headers=headers or {})
        response = connection.getresponse()
        return response.status, dict(response.getheaders()), response.read()
    finally:
        connection.close()


GETS = ["/", "/viewer/viewer.js", "/ca.pem", "/api/status", "/api/manage/state", "/api/manage/export",
        "/api/manage/diagnostics", "/api/manage/peers/phone/download", "/api/packets", "/api/requests", "/api/flows"]


def test_requests_without_credentials_cannot_read_profiles_or_act(lab):
    with lab() as (ui, _proxy, _origin):
        config.init_server()
        client = config.add_peer("phone", "vpn.example.com:51821")
        for path in GETS:
            status, _headers, body = raw(ui, path)
            assert status == 401, path
            assert client["private_key"] not in body.decode()
        before = (config.home() / "server.json").read_bytes()
        json_headers = {"Content-Type": "application/json"}
        for path in ("/api/manage/peers/phone/remove", "/api/manage/services/vpn/start", "/api/manage/server",
                     "/api/manage/mitm", "/api/manage/init", "/api/clear", "/api/fetch"):
            assert raw(ui, path, method="POST", headers=json_headers, body=json.dumps({"confirm": "phone"}))[0] == 401, path
        assert (config.home() / "server.json").read_bytes() == before and not ui.manager.children
        assert raw(ui, "/favicon.ico")[0] == 204


def test_wrong_credentials_and_query_token_outside_bootstrap_are_rejected(lab):
    with lab() as (ui, _proxy, _origin):
        port = ui.server_port
        for headers in ({"Authorization": "Bearer nope"}, {"Authorization": ui.token},
                        {"Cookie": f"vpn4hound_{port}=nope"}, {"Cookie": f"vpn4hound_1={ui.token}"}):
            assert raw(ui, "/api/manage/state", headers=headers)[0] == 401, headers
        assert raw(ui, f"/api/manage/state?token={ui.token}")[0] == 401
        assert raw(ui, "/", method="POST", headers={"Content-Type": "application/json"}, body="{}")[0] == 401


def test_printed_url_token_bootstraps_a_private_cookie_session(lab):
    with lab() as (ui, _proxy, _origin):
        status, headers, body = raw(ui, f"/?token={ui.token}")
        assert status == 303 and headers["Location"] == "/" and ui.token not in body.decode()
        cookie = headers["Set-Cookie"]
        assert "HttpOnly" in cookie and "SameSite=Strict" in cookie
        session = cookie.split(";", 1)[0]
        assert raw(ui, "/", headers={"Cookie": session})[0] == 200
        assert raw(ui, "/api/manage/state", headers={"Cookie": session})[0] == 200
        assert raw(ui, "/?token=wrong")[0] == 401
        assert web_request(ui, "/api/manage/state")[0] == 200  # Bearer for scripts

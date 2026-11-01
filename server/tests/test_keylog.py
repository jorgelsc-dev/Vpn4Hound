import base64
import socket
import ssl
import threading

import pytest

from vpn4hound.web import keylog
from test_web_service import certificates, lab

REQUEST = b"GET /hello HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n"
BODY = b"hello-from-origin"


def exchange(origin_ca, tmp_path, *, maximum=None, ciphers=None, paths=None):
    """A real TLS exchange through a recording TCP relay: the retained streams a passthrough flow would hold."""
    server_context = origin_ca.server_context("127.0.0.1")
    origin = socket.socket()
    origin.bind(("127.0.0.1", 0))
    origin.listen(1)

    def serve():
        connection, _ = origin.accept()
        with server_context.wrap_socket(connection, server_side=True) as tls:
            while request := tls.recv(4096):
                body = BODY if b"/hello" in request else b"answer-for-" + request.split(b" ")[1][1:]
                tls.sendall(b"HTTP/1.1 200 OK\r\nContent-Length: %d\r\n\r\n%s" % (len(body), body))
                if not paths:
                    return

    relay = socket.socket()
    relay.bind(("127.0.0.1", 0))
    relay.listen(1)
    captured = {"client": bytearray(), "server": bytearray()}
    order, lock = [], threading.Lock()

    def pump(source, target, key):
        side = int(key == "client")
        while data := source.recv(65536):
            with lock:
                captured[key].extend(data)
                if order and order[-1][0] == side:
                    order[-1][1] += len(data)
                else:
                    order.append([side, len(data)])
            target.sendall(data)
        try:
            target.shutdown(socket.SHUT_WR)
        except OSError:  # the other side already closed
            pass

    def forward():
        client, _ = relay.accept()
        upstream = socket.create_connection(origin.getsockname())
        threads = [threading.Thread(target=pump, args=(client, upstream, "client")), threading.Thread(target=pump, args=(upstream, client, "server"))]
        for thread in threads:
            thread.start()
        for thread in threads:
            thread.join(5)
        client.close(), upstream.close()

    workers = [threading.Thread(target=serve, daemon=True), threading.Thread(target=forward, daemon=True)]
    for worker in workers:
        worker.start()
    keys = tmp_path / "client-keys.log"
    context = ssl.create_default_context(cadata=origin_ca.pem.decode())
    context.keylog_filename = str(keys)
    if maximum:
        context.maximum_version = maximum
    if ciphers:
        context.set_ciphers(ciphers)
    with socket.create_connection(relay.getsockname()) as raw, context.wrap_socket(raw, server_hostname="127.0.0.1") as tls:
        if paths:  # keep-alive: one request, one response, repeat
            for path in paths:
                tls.sendall(b"GET %s HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n" % path.encode())
                tls.recv(4096)
        else:
            tls.sendall(REQUEST)
            while tls.recv(4096):
                pass
    for worker in workers:
        worker.join(5)
    origin.close(), relay.close()
    return bytes(captured["client"]), bytes(captured["server"]), keys.read_text(), order


def flow(client, server, order=None):
    body = lambda data: {"base64": base64.b64encode(data).decode(), "truncated": False}
    return {"id": 1, "url": "tcp://127.0.0.1:443", "requestBody": body(client), "responseBody": body(server), **({"order": order} if order else {})}


@pytest.mark.parametrize("maximum,ciphers,version", [
    (None, None, "TLS 1.3"),
    (ssl.TLSVersion.TLSv1_2, None, "TLS 1.2"),
    (ssl.TLSVersion.TLSv1_2, "ECDHE-RSA-CHACHA20-POLY1305:ECDHE-ECDSA-CHACHA20-POLY1305", "TLS 1.2"),
])
def test_retained_encrypted_streams_open_with_the_clients_key_log(certificates, tmp_path, maximum, ciphers, version):
    client, server, log, order = exchange(certificates[1], tmp_path, maximum=maximum, ciphers=ciphers)
    assert REQUEST not in client and BODY not in server  # what the relay really saw is ciphertext
    result = keylog.decrypt_flow(flow(client, server, order), keylog.parse(log))
    assert result["version"] == version and result["serverBytes"] > len(BODY) and b"hello" not in client
    [record] = result["exchanges"]
    assert record["method"] == "GET" and record["status"] == 200 and record["url"] == "https://127.0.0.1/hello" and record["mode"] == "HTTPS decrypted"
    assert BODY.decode() in record["responseBody"]["text"]


def test_wrong_missing_or_cut_off_key_logs_fail_with_a_clear_error(certificates, tmp_path):
    client, server, log, _order = exchange(certificates[1], tmp_path)
    (tmp_path / "other").mkdir()  # SSLKEYLOGFILE appends: a second session needs its own file
    other = exchange(certificates[1], tmp_path / "other")[2]
    assert "no secrets" in keylog.decrypt_flow(flow(client, server), keylog.parse(other))["error"]
    assert keylog.decrypt_flow(flow(client, server), {})["error"] == "No key log uploaded yet."
    assert "No encrypted bytes" in keylog.decrypt_flow(flow(b"", b""), keylog.parse(log))["error"]
    assert "full TLS hello" in keylog.decrypt_flow(flow(b"GET / HTTP/1.1\r\n\r\n", server), keylog.parse(log))["error"]
    cut = keylog.decrypt_flow(flow(client, server[:len(server) // 2]), keylog.parse(log))
    assert "exchanges" in cut or "error" in cut  # truncated retention never raises


def test_key_log_is_stored_privately_merged_and_never_trusts_other_lines(tmp_path, monkeypatch):
    monkeypatch.setenv("VPN4HOUND_HOME", str(tmp_path))
    first = "CLIENT_RANDOM " + "ab" * 32 + " " + "cd" * 48
    second = "SERVER_TRAFFIC_SECRET_0 " + "01" * 32 + " " + "02" * 32
    assert keylog.store("not a key line\n" + first + "\n$(rm -rf /)\n") == {"secrets": 1, "connections": 1}
    assert keylog.store(second) == {"secrets": 2, "connections": 2}
    assert keylog.path().stat().st_mode & 0o777 == 0o600
    with pytest.raises(ValueError):
        keylog.store("nothing valid here")
    with pytest.raises(ValueError):
        keylog.store("x" * (keylog.MAX_BYTES + 1))
    keylog.clear()
    assert keylog.status() == {"secrets": 0, "connections": 0}


def test_key_log_api_stores_without_echoing_secrets_and_reports_missing_flows(lab, tmp_path):
    import json
    from test_web_service import web_request
    line = "CLIENT_RANDOM " + "ab" * 32 + " " + "cd" * 48
    post = lambda body: web_request(ui, "/api/manage/keylog", method="POST", body=json.dumps(body), headers={"Content-Type": "application/json"})
    with lab() as (ui, _proxy, _origin):
        status, _headers, reply = post({"text": line})
        assert status == 200 and json.loads(reply)["secrets"] == 1 and "cd" * 48 not in reply.decode()
        assert json.loads(web_request(ui, "/api/manage/keylog")[2]) == {"secrets": 1, "connections": 1}
        assert "cd" * 48 not in web_request(ui, "/api/manage/keylog")[2].decode()
        assert post({"text": "garbage"})[0] == 400 and post({"text": line, "extra": 1})[0] == 400
        assert json.loads(web_request(ui, "/api/keylog/flow/1")[2])["error"] == "Flow not found or evicted."
        assert web_request(ui, "/api/keylog/flow/x")[0] == 400
        assert post({"clear": True})[0] == 200 and json.loads(web_request(ui, "/api/manage/keylog")[2])["secrets"] == 0


def test_diagnostics_flags_recent_proxy_dns_failures(lab, monkeypatch):
    import time
    from vpn4hound import diagnostics
    with lab() as (ui, _proxy, _origin):
        ui.captures.add({"time": time.time(), "method": "CONNECT", "url": "https://x.example:443", "status": 502, "errorStage": "dns", "errorNumber": -3})
        monkeypatch.setattr("vpn4hound.web.proxy.resolvers", lambda: ["192.0.2.53"])
        check = next(item for item in diagnostics.diagnose(ui)["checks"] if item["code"] == "proxy_dns")
        assert check["level"] == "warning" and "192.0.2.53" in check["message"] and "x.example" not in check["message"]


@pytest.mark.parametrize("recorded", [True, False])
def test_keep_alive_requests_pair_with_their_own_responses(certificates, tmp_path, recorded):
    client, server, log, order = exchange(certificates[1], tmp_path, paths=["/one", "/two", "/three"])
    result = keylog.decrypt_flow(flow(client, server, order if recorded else None), keylog.parse(log))
    assert [(item["url"].rsplit("/", 1)[1], item["status"], item["responseBody"]["text"]) for item in result["exchanges"]] == [
        ("one", 200, "answer-for-one"), ("two", 200, "answer-for-two"), ("three", 200, "answer-for-three")]


def test_replay_follows_recorded_runs_and_falls_back_to_alternation():
    chunks = {"client": [(10, b"c1"), (30, b"c2")], "server": [(20, b"s1"), (40, b"s2")]}
    # relay order: client 0-10, server 0-20, client 10-30, server 20-40
    assert [chunk for _d, chunk in keylog._replay([[1, 10], [0, 20], [1, 20], [0, 20]], chunks)] == [b"c1", b"s1", b"c2", b"s2"]
    assert [chunk for _d, chunk in keylog._replay(None, chunks)] == [b"c1", b"s1", b"c2", b"s2"]
    assert [chunk for _d, chunk in keylog._replay([[0, 20], [1, 30]], chunks)][:2] == [b"s1", b"c1"]  # real order wins over the guess


def test_default_snapshot_never_decrypts_the_operators_own_ai_tooling(lab):
    with lab() as (ui, proxy, _origin):
        assert ui.manager.snapshot()["mitm"]["bypass_domains"] == ["anthropic.com", "claude.ai"] and proxy.bypass == {"anthropic.com", "claude.ai"}

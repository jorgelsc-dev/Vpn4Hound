from pathlib import Path

from wsbuilder import App, Request

from vpn4hound.inspect.dashboard import dashboard_dist, register_dashboard


def request(app, path="/", method="GET"):
    return app.dispatch(Request(method, path, "", {}, b"", ("127.0.0.1", 12345)))


def test_dashboard_defaults_to_server_frontend_and_honors_override(tmp_path, monkeypatch):
    monkeypatch.delenv("VPN4HOUND_DASHBOARD_DIST", raising=False)
    assert dashboard_dist() == Path(__file__).resolve().parents[1] / "dashboard/frontend/dist"
    monkeypatch.setenv("VPN4HOUND_DASHBOARD_DIST", str(tmp_path))
    assert dashboard_dist() == tmp_path


def test_dashboard_serves_index_assets_and_head_without_starting_services(tmp_path):
    (tmp_path / "index.html").write_text('<script src="./assets/app.js"></script>')
    (tmp_path / "assets").mkdir()
    (tmp_path / "assets/app.js").write_text("console.log('dashboard')")
    app = App()
    register_dashboard(app, tmp_path)
    assert request(app).body == (tmp_path / "index.html").read_bytes()
    assert request(app, "/index.html").status == 200
    asset = request(app, "/assets/app.js")
    assert asset.status == 200 and "javascript" in asset.headers["Content-Type"]
    head = request(app, "/assets/app.js", "HEAD")
    assert not head.body and int(head.headers["Content-Length"]) == len(asset.body)
    assert request(app, "/", "POST").status == 405


def test_dashboard_does_not_expose_source_hidden_files_or_symlinks(tmp_path):
    dist = tmp_path / "dist"
    dist.mkdir()
    (tmp_path / "server.json").write_text("fake-private-server-config")
    (dist / "leak.json").symlink_to(tmp_path / "server.json")
    (dist / ".env").write_text("fake-private-env")
    (dist / "api").mkdir()
    (dist / "api/status").write_text("must not shadow API")
    (dist / "index.html").write_text("dashboard")
    app = App()
    register_dashboard(app, dist)
    for path in ("/../server.json", "/%2e%2e/server.json", "/leak.json", "/.env", "/api/status", "/src/main.js"):
        assert request(app, path).status == 404
    # A public file replaced by a symlink after startup is also rejected.
    (dist / "index.html").unlink()
    (dist / "index.html").symlink_to(tmp_path / "server.json")
    assert request(app).status == 503


def test_missing_dashboard_build_has_actionable_response(tmp_path):
    app = App()
    register_dashboard(app, tmp_path / "missing")
    response = request(app)
    assert response.status == 503
    assert b"dashboard/frontend/dist/index.html" in response.body

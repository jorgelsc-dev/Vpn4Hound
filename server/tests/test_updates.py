import hashlib
import json
import os
import threading
import time
from types import SimpleNamespace

import pytest

from vpn4hound import updates
from vpn4hound.web import service
from vpn4hound.web.access import ROLES, permission
from vpn4hound.web.management import Manager

RELEASE = {"version": "0.2.0", "url": "https://github.com/x/releases/tag/v0.2.0", "published": "", "notes": "## Fixes",
           "assets": {"vpn4hound-server_0.2.0_amd64.deb": {"url": "https://github.com/a.deb", "size": 3},
                      "SHA256SUMS": {"url": "https://github.com/SHA256SUMS", "size": 100}}}


@pytest.fixture
def release(monkeypatch):
    monkeypatch.setattr(updates, "latest", lambda timeout=5: json.loads(json.dumps(RELEASE)))
    monkeypatch.setattr(updates, "installed_from_package", lambda package: True)
    monkeypatch.setattr(updates.shutil, "which", lambda name: "/usr/bin/" + name)
    monkeypatch.setattr(updates.platform, "machine", lambda: "x86_64")


def test_check_reports_newer_installable_release(release):
    result = updates.check("0.1.0", "vpn4hound-server")
    assert (result["latest"], result["available"], result["installable"]) == ("0.2.0", True, True)
    assert updates.check("0.2.0", "vpn4hound-server")["available"] is False


def test_check_never_installs_over_a_source_checkout_or_without_the_asset(release, monkeypatch):
    assert updates.check("dev", "vpn4hound-server")["installable"] is False
    monkeypatch.setattr(updates, "installed_from_package", lambda package: False)
    result = updates.check("0.1.0", "vpn4hound-server")
    assert result["available"] and not result["installable"] and ".deb" in result["reason"]
    monkeypatch.setattr(updates, "installed_from_package", lambda package: True)
    assert updates.check("0.1.0", "vpn4hound-cli")["installable"] is False  # no cli asset in this release


def test_check_failure_is_reported_not_raised(monkeypatch):
    def offline(timeout=5):
        raise updates.UpdateError("cannot reach GitHub: offline")
    monkeypatch.setattr(updates, "latest", offline)
    assert updates.check("0.1.0", "vpn4hound-server")["error"] == "cannot reach GitHub: offline"


def test_download_refuses_checksum_mismatch_and_foreign_hosts(release, monkeypatch):
    payload = b"deb"
    sums = f"{hashlib.sha256(b'other').hexdigest()}  vpn4hound-server_0.2.0_amd64.deb\n".encode()
    monkeypatch.setattr(updates, "_get", lambda url, limit, timeout: sums if url.endswith("SHA256SUMS") else payload)
    with pytest.raises(updates.UpdateError, match="checksum"):
        updates.download("vpn4hound-server", "0.2.0")
    monkeypatch.undo()
    with pytest.raises(updates.UpdateError, match="outside GitHub"):
        updates._get("https://example.com/x.deb", 10, 1)


def test_update_is_an_admin_only_destructive_action():
    assert permission("POST", "/api/manage/update") == "destructive"
    assert [role for role, allowed in ROLES.items() if "destructive" in allowed] == ["admin"]
    assert permission("GET", "/api/manage/update") == "telemetry"


class Panel(Manager):
    def __init__(self):
        self.shutdowns = []
        super().__init__(SimpleNamespace(shutdown=lambda: self.shutdowns.append(1), restart=None))
        self.calls, self.running = [], {"vpn": True, "mitm": True}

    def services(self):
        return {name: {"running": alive} for name, alive in self.running.items()}

    def service(self, name, action):
        self.calls.append((name, action))
        self.running[name] = action == "start"
        return {"ok": True}

    def _fresh_vpn_status(self):
        return True


def wait_for(job, states):
    deadline = time.monotonic() + 5
    while job.update_job["state"] not in states and time.monotonic() < deadline:
        time.sleep(0.01)
    return job.update_job["state"]


def test_update_stops_services_installs_and_hands_them_to_the_new_panel(release, monkeypatch, tmp_path):
    deb = tmp_path / "dl" / "vpn4hound-server_0.2.0_amd64.deb"
    deb.parent.mkdir()
    deb.write_bytes(b"x")
    monkeypatch.setattr(updates, "current", lambda dist: "0.1.0")
    monkeypatch.setattr(updates, "download", lambda package, version: deb)
    installed = []
    monkeypatch.setattr(updates, "install", lambda path: installed.append(path) or "ok")
    panel = Panel()
    with pytest.raises(ValueError):
        panel.update_start({"confirm": "install", "version": "0.1.5"})  # not the latest
    panel.update_start({"confirm": "install", "version": "0.2.0"})
    assert wait_for(panel, ("restarting", "failed")) == "restarting"
    time.sleep(0.05)
    assert panel.calls == [("mitm", "stop"), ("vpn", "stop")] and installed == [deb]
    assert panel.inspector.restart == {"services": ["vpn", "mitm"]} and panel.shutdowns == [1]
    assert not deb.parent.exists()  # the download is removed after installing


def test_failed_install_resumes_the_previous_services(release, monkeypatch, tmp_path):
    deb = tmp_path / "dl" / "vpn4hound-server_0.2.0_amd64.deb"
    deb.parent.mkdir()
    deb.write_bytes(b"x")
    monkeypatch.setattr(updates, "current", lambda dist: "0.1.0")
    monkeypatch.setattr(updates, "download", lambda package, version: deb)

    def broken(path):
        raise updates.UpdateError("apt-get failed (100): lock")
    monkeypatch.setattr(updates, "install", broken)
    panel = Panel()
    panel.update_start({"confirm": "install", "version": "0.2.0"})
    assert wait_for(panel, ("failed",)) == "failed"
    assert "lock" in panel.update_job["error"] and panel.inspector.restart is None and not panel.shutdowns
    assert panel.calls[-2:] == [("vpn", "start"), ("mitm", "start")]


def test_handoff_keeps_token_and_sessions_through_the_pipe(monkeypatch):
    read_end, write_end = os.pipe()
    os.write(write_end, json.dumps({"token": "t0k", "port": 9, "sessions": {"sid": {"role": "admin", "created": 1, "seen": 1}},
                                    "services": ["vpn"]}).encode())
    os.close(write_end)
    monkeypatch.setenv(service.HANDOFF_FD, str(read_end))
    handoff = service._read_handoff()
    assert handoff["token"] == "t0k" and handoff["services"] == ["vpn"] and service.HANDOFF_FD not in os.environ
    with pytest.raises(OSError):
        os.fstat(read_end)  # consumed and closed

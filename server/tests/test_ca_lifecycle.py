import json
import os
import ssl
from datetime import datetime, timedelta, timezone

import pytest

from test_web_service import lab, certificates, web_request  # noqa: F401  (fixtures)
from vpn4hound.mitm import ca as ca_module
from vpn4hound.mitm.ca import CA, ca_info, rotate


def test_rotation_prepare_activate_retire_keeps_identities_separate(tmp_path):
    directory = tmp_path / "mitm"
    old = CA(directory)
    first = ca_info(directory)["active"]["fingerprintSha256"]
    staged = rotate(directory, "prepare")["next"]
    assert staged["fingerprintSha256"] != first and CA(directory).cert.serial_number == old.cert.serial_number
    with pytest.raises(ValueError):
        rotate(directory, "prepare")
    info = rotate(directory, "activate")
    assert info["active"]["fingerprintSha256"] == staged["fingerprintSha256"]
    assert info["previous"]["fingerprintSha256"] == first and info["previous"]["privateKey"] and "next" not in info
    new = CA(directory)
    assert new.cert.serial_number != old.cert.serial_number
    leaf = new.server_context("example.com")  # signed by the new identity only
    assert leaf is not None
    rotate(directory, "prepare")
    with pytest.raises(ValueError, match="Retire"):
        rotate(directory, "activate")
    info = rotate(directory, "retire")
    assert not info["previous"]["privateKey"] and not (directory / "previous" / "ca.key").exists()
    assert (directory / "previous" / "ca.pem").exists()  # public inventory kept


def test_interrupted_activation_is_completed_on_next_load(tmp_path):
    directory = tmp_path / "mitm"
    CA(directory)
    staged = rotate(directory, "prepare")["next"]["fingerprintSha256"]
    os.replace(directory / "next" / "ca.key", directory / "ca.key")  # crash after the first rename
    assert ca_info(CA(directory).dir)["active"]["fingerprintSha256"] == staged
    assert not (directory / "next").exists()


def test_exposed_key_or_mismatched_pair_fails_closed(tmp_path):
    directory = tmp_path / "mitm"
    CA(directory)
    os.chmod(directory / "ca.key", 0o644)
    with pytest.raises(PermissionError):
        CA(directory)
    os.chmod(directory / "ca.key", 0o600)
    other = tmp_path / "other"
    CA(other)
    (directory / "ca.pem").write_bytes((other / "ca.pem").read_bytes())
    with pytest.raises(ValueError, match="do not match"):
        CA(directory)


def test_expired_ca_refuses_to_forge_and_counts_errors(tmp_path, monkeypatch):
    ca = CA(tmp_path / "mitm")
    ca.server_context("ok.example")
    later = datetime.now(timezone.utc) + timedelta(days=900)

    class Clock(datetime):
        @classmethod
        def now(cls, tz=None):
            return later

    monkeypatch.setattr(ca_module, "datetime", Clock)
    with pytest.raises(ssl.SSLError, match="expired"):
        ca.server_context("new.example")
    assert ca.stats["issued"] == 1 and ca.stats["errors"] == 1


def test_panel_inventory_never_exposes_private_keys_and_rotation_needs_confirmation(lab):
    with lab() as (ui, _proxy, _origin):
        ca_dir = ui.ca.dir
        status, _headers, body = web_request(ui, "/api/manage/ca")
        assert status == 200 and b"PRIVATE KEY" not in body
        data = json.loads(body)
        assert ":" in data["inventory"]["active"]["fingerprintSha256"] and set(data["issuance"]) == {"issued", "evicted", "errors"}
        post = lambda payload: web_request(ui, "/api/manage/ca", method="POST", body=json.dumps(payload), headers={"Content-Type": "application/json"})
        assert post({"step": "prepare"})[0] == 400 and not (ca_dir / "next").exists()
        status, _headers, body = post({"step": "prepare", "confirm": "rotate"})
        assert status == 200 and b"PRIVATE KEY" not in body
        status, _headers, pem = web_request(ui, "/ca-next.pem")
        assert status == 200 and b"BEGIN CERTIFICATE" in pem and b"PRIVATE" not in pem

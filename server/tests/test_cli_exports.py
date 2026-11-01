import json
import os
import subprocess
import sys
from pathlib import Path

import pytest
from cryptography import x509

from vpn4hound.cli import main
from vpn4hound.desktop_export import export_credentials
from vpn4hound.mitm.ca import CA
from vpn4hound.tunnel import config


@pytest.fixture
def installation(tmp_path, monkeypatch):
    monkeypatch.setenv("VPN4HOUND_HOME", str(tmp_path / "home"))
    server = config.init_server()
    client = config.add_peer("phone-1", "vpn.example.com:51821")
    return server, client


@pytest.mark.parametrize("command", ["show-peer", "export-peer"])
def test_peer_stdout_is_reusable_and_warning_is_private(installation, capsys, command):
    server, client = installation
    before = (config.home() / "server.json").read_bytes()
    main([command, "phone-1"])
    output = capsys.readouterr()
    assert json.loads(output.out) == client
    assert "peer private key" in output.err
    assert client["private_key"] not in output.err
    assert server["private_key"] not in output.out + output.err
    assert (config.home() / "server.json").read_bytes() == before


@pytest.mark.parametrize("arguments", [["show-ca"], ["mitm", "ca"]])
def test_ca_stdout_contains_only_public_pem(installation, capsys, arguments):
    server, _client = installation
    main(arguments)
    output = capsys.readouterr()
    cert = x509.load_pem_x509_certificate(output.out.encode())
    assert cert.extensions.get_extension_for_class(x509.BasicConstraints).value.ca
    assert not output.err
    assert output.out == (config.home() / "mitm/ca.pem").read_text()
    assert "PRIVATE KEY" not in output.out
    assert server["private_key"] not in output.out


def test_public_export_does_not_read_existing_ca_key(installation, monkeypatch, capsys):
    ca_dir = config.home() / "mitm"
    ca = CA(ca_dir)
    pem = ca.pem
    # Even a certificate file with accidentally appended private data is
    # normalized to a certificate before any CLI/legacy export.
    (ca_dir / "ca.pem").write_bytes(pem + (ca_dir / "ca.key").read_bytes())
    original = Path.read_bytes

    def public_only(path):
        assert path.name != "ca.key", "public export attempted to read the CA key"
        return original(path)

    monkeypatch.setattr(Path, "read_bytes", public_only)
    for arguments in (["show-ca"], ["mitm", "ca"]):
        main(arguments)
        assert capsys.readouterr().out.encode() == pem
    assert export_credentials("ca")["content"].encode() == pem


def test_show_client_contains_both_sections_and_no_server_or_ca_key(installation, capsys):
    server, client = installation
    main(["show-client", "phone-1"])
    output = capsys.readouterr()
    ca_section, peer_section = output.out.split("\n=== Client peer: phone-1 (JSON; includes private key) ===\n")
    assert ca_section.startswith("=== Public CA (PEM) ===\n-----BEGIN CERTIFICATE-----")
    assert json.loads(peer_section) == client
    assert "peer private key" in output.err
    assert client["private_key"] not in output.err
    assert server["private_key"] not in output.out + output.err
    assert "PRIVATE KEY" not in output.out


def test_missing_peer_fails_without_partial_output_or_creating_ca(installation, capsys):
    with pytest.raises(SystemExit, match="is not registered"):
        main(["show-client", "missing"])
    assert not capsys.readouterr().out
    assert not (config.home() / "mitm").exists()


@pytest.mark.parametrize("name", ["", ".", "..", "../server", "../../escape", "/tmp/escape", "peers/a", r"..\server", "a\n", "a" * 65])
def test_peer_names_rejected_before_read_write_or_remove(installation, name):
    server_file = config.home() / "server.json"
    before = server_file.read_bytes()
    peer_file = config.peer_path("phone-1")
    peer_before = peer_file.read_bytes()
    for operation in (
        lambda: config.add_peer(name, "vpn.example.com:51821"),
        lambda: config.remove_peer(name),
        lambda: config.export_peer(name),
    ):
        with pytest.raises(ValueError, match="peer name"):
            operation()
        assert server_file.read_bytes() == before
        assert peer_file.read_bytes() == peer_before


@pytest.mark.parametrize("name", ["../server.json", "/tmp/server.json", r"..\server.json", "peers/a.json", "server.json\n"])
def test_config_load_rejects_paths(installation, name):
    with pytest.raises(ValueError, match="configuration name"):
        config.load(name)


@pytest.mark.parametrize("command", ["show-peer", "show-client", "export-peer", "remove-peer", "add-peer"])
def test_cli_traversal_fails_without_stdout_or_changes(installation, capsys, command):
    before = (config.home() / "server.json").read_bytes()
    arguments = [command, "../server"]
    if command == "add-peer":
        arguments.append("vpn.example.com:51821")
    with pytest.raises(SystemExit, match="peer name"):
        main(arguments)
    assert not capsys.readouterr().out
    assert (config.home() / "server.json").read_bytes() == before


@pytest.mark.parametrize("directory_link", [False, True])
def test_symlinks_cannot_export_or_modify_server_or_external_files(installation, tmp_path, directory_link):
    before = (config.home() / "server.json").read_bytes()
    if directory_link:
        original_dir = config.home() / "peers"
        original_dir.rename(config.home() / "saved-peers")
        external = tmp_path / "external"
        external.mkdir()
        original_dir.symlink_to(external, target_is_directory=True)
    else:
        path = config.peer_path("phone-1")
        path.unlink()
        path.symlink_to(config.home() / "server.json")
    for operation in (
        lambda: config.export_peer("phone-1"),
        lambda: export_credentials("peer", "phone-1"),
        lambda: config.remove_peer("phone-1"),
        lambda: config.add_peer("phone-1", "vpn.example.com:51821"),
    ):
        with pytest.raises(ValueError, match="symbolic links"):
            operation()
        assert (config.home() / "server.json").read_bytes() == before


def test_server_config_and_foreign_peer_cannot_be_exported(installation, capsys):
    server, client = installation
    path = config.peer_path("phone-1")
    for invalid in (server, {**client, "private_key": server["private_key"]},
                    {**client, "ca_private_key": "fake-private-material"}):
        config._write(path, invalid)
        with pytest.raises(SystemExit):
            main(["show-peer", "phone-1"])
        assert not capsys.readouterr().out


@pytest.mark.parametrize("command", ["connect", "browser-connect"])
def test_server_has_no_client_launch_commands(installation, command):
    with pytest.raises(SystemExit) as error:
        main([command, "peer.json"])
    assert error.value.code == 2


def test_client_profiles_are_validated_on_server_export(installation):
    with pytest.raises(ValueError, match="Invalid client configuration"):
        config.load_client(config.home() / "server.json")
    path = config.peer_path("phone-1")
    client = installation[1]
    config._write(path, {**client, "iface": "../escape"})
    with pytest.raises(ValueError, match="Invalid client configuration"):
        config.load_client(path)


def test_cli_subprocess_and_redirected_import_use_only_temporary_credentials(installation, tmp_path):
    result = subprocess.run([sys.executable, "-m", "vpn4hound.cli", "show-peer", "phone-1"],
                            capture_output=True, text=True, check=True, env=os.environ.copy())
    exported = tmp_path / "imported.json"
    exported.write_text(result.stdout)
    assert config.load_client(exported) == installation[1]
    assert "peer private key" in result.stderr


def test_config_write_cannot_follow_old_temporary_symlink(installation, tmp_path):
    outside = tmp_path / "outside.json"
    outside.write_text("keep unrelated data")
    old_tmp = config.home() / "peers/new.tmp"
    old_tmp.symlink_to(outside)
    config.add_peer("new", "vpn.example.com:51821")
    assert outside.read_text() == "keep unrelated data"
    assert old_tmp.is_symlink()
    assert config.peer_path("new").stat().st_mode & 0o777 == 0o600


@pytest.mark.parametrize("changes", [{"server": "0.0.0.0:51821"}, {"dns": {"key": "fake-secret"}}, {"dns": ["../escape"]}])
def test_malformed_imports_rejected_without_echoing_contents(installation, changes):
    with pytest.raises(ValueError, match="Invalid client configuration") as error:
        config.validate_client({**installation[1], **changes})
    assert "fake-secret" not in str(error.value)


def test_full_profile_export_preserves_keys_and_original_file(installation):
    client = installation[1]
    path = config.peer_path("phone-1")
    config._write(path, {**client, "full_tunnel": False})
    before = path.read_bytes()
    exported = json.loads(config.export_peer("phone-1"))
    assert exported["full_tunnel"] is True
    assert exported["private_key"] == client["private_key"]
    assert path.read_bytes() == before

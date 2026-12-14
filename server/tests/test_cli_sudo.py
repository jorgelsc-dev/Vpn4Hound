"""Sudo is simulated throughout: never authenticate or read real credentials."""
import errno
import os
import sys

import pytest

from vpn4hound import cli


class SudoInvoked(Exception):
    pass


@pytest.fixture
def simulated_sudo(tmp_path, monkeypatch):
    monkeypatch.setenv("VPN4HOUND_HOME", str(tmp_path / "private config"))
    monkeypatch.setattr(cli.os, "geteuid", lambda: 1000)
    calls = []

    def execvp(program, arguments):
        calls.append((program, arguments))
        raise SudoInvoked

    monkeypatch.setattr(cli.os, "execvp", execvp)
    return calls


def denied(*_args, **_kwargs):
    raise PermissionError(errno.EACCES, "simulated protected configuration")


@pytest.mark.parametrize("arguments,reader", [
    (["show-ca"], "_public_ca"),
    (["mitm", "ca"], "_public_ca"),
    (["show-peer", "phone"], "config.export_peer"),
    (["export-peer", "phone"], "config.export_peer"),
    (["show-client", "phone"], "config.export_peer"),
    (["list-peers"], "config.list_peers"),
    (["suggest-endpoint"], "config.load"),
    (["-v", "show-ca"], "_public_ca"),
])
def test_export_relaunches_same_python_and_arguments_only_on_permission_error(simulated_sudo, monkeypatch, capsys, arguments, reader):
    monkeypatch.setattr(f"vpn4hound.cli.{reader}", denied)
    with pytest.raises(SudoInvoked):
        cli.main(arguments)
    assert simulated_sudo == [("sudo", [
        "sudo", "--", "/usr/bin/env", f"VPN4HOUND_HOME={cli.config.home().absolute()}",
        os.path.abspath(sys.executable), "-I", "-m", "vpn4hound.cli", *arguments,
    ])]
    output = capsys.readouterr()
    assert output.out == ""
    assert "requires sudo" in output.err


def test_relative_home_is_preserved_as_absolute_path(simulated_sudo, tmp_path, monkeypatch):
    monkeypatch.chdir(tmp_path)
    monkeypatch.setenv("VPN4HOUND_HOME", "relative config")
    monkeypatch.setattr(cli, "_public_ca", denied)
    with pytest.raises(SudoInvoked):
        cli.main(["show-ca"])
    assert simulated_sudo[0][1][3] == f"VPN4HOUND_HOME={tmp_path / 'relative config'}"


def test_show_client_has_no_partial_stdout_if_ca_requires_elevation(simulated_sudo, monkeypatch, capsys):
    monkeypatch.setattr(cli.config, "export_peer", lambda _name: '{"private_key": "temporary-fake-key"}\n')
    monkeypatch.setattr(cli, "_public_ca", denied)
    with pytest.raises(SudoInvoked):
        cli.main(["show-client", "phone"])
    output = capsys.readouterr()
    assert not output.out
    assert "temporary-fake-key" not in output.err


def test_readable_export_needs_no_sudo(simulated_sudo, monkeypatch, capsys):
    monkeypatch.setattr(cli, "_public_ca", lambda: "temporary-public-pem\n")
    cli.main(["show-ca"])
    output = capsys.readouterr()
    assert output.out == "temporary-public-pem\n" and not output.err
    assert not simulated_sudo


def test_already_root_does_not_retry_permissions(simulated_sudo, monkeypatch, capsys):
    monkeypatch.setattr(cli.os, "geteuid", lambda: 0)
    monkeypatch.setattr(cli, "_public_ca", denied)
    with pytest.raises(SystemExit, match="simulated protected configuration"):
        cli.main(["show-ca"])
    assert not simulated_sudo
    assert not capsys.readouterr().out


@pytest.mark.parametrize("failure", [ValueError("invalid export"), FileNotFoundError("missing peer")])
def test_invalid_or_missing_export_never_requests_sudo(simulated_sudo, monkeypatch, failure):
    def fail():
        raise failure

    monkeypatch.setattr(cli, "_public_ca", fail)
    with pytest.raises(SystemExit):
        cli.main(["show-ca"])
    assert not simulated_sudo


def test_other_commands_do_not_gain_automatic_elevation(simulated_sudo, monkeypatch):
    monkeypatch.setattr(cli.config, "remove_peer", denied)
    with pytest.raises(SystemExit, match="simulated protected configuration"):
        cli.main(["remove-peer", "phone"])
    assert not simulated_sudo


def test_missing_sudo_is_a_clear_cli_error(simulated_sudo, monkeypatch, capsys):
    monkeypatch.setattr(cli, "_public_ca", denied)

    def missing(*_args):
        raise FileNotFoundError(errno.ENOENT, "No such file or directory")

    monkeypatch.setattr(cli.os, "execvp", missing)
    with pytest.raises(SystemExit, match="could not run sudo"):
        cli.main(["show-ca"])
    assert not capsys.readouterr().out


def test_sudo_denial_status_is_not_retried(simulated_sudo, monkeypatch):
    monkeypatch.setattr(cli, "_public_ca", denied)

    def rejected(program, arguments):
        simulated_sudo.append((program, arguments))
        raise SystemExit(1)

    monkeypatch.setattr(cli.os, "execvp", rejected)
    with pytest.raises(SystemExit) as error:
        cli.main(["show-ca"])
    assert error.value.code == 1
    assert len(simulated_sudo) == 1

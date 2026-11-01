import errno
import json
from types import SimpleNamespace

import pytest

from vpn4hound import cli, interactive
from vpn4hound.tunnel import config


@pytest.fixture(autouse=True)
def isolated_terminal(tmp_path, monkeypatch):
    monkeypatch.setenv("VPN4HOUND_HOME", str(tmp_path / "configuration"))

    def forbidden(*_args, **_kwargs):
        pytest.fail("test attempted sudo, a real subprocess, or a network service")

    monkeypatch.setattr(interactive.subprocess, "run", forbidden)
    monkeypatch.setattr(cli.os, "execvp", forbidden)
    monkeypatch.setattr(cli, "_cmd_up", forbidden)
    monkeypatch.setattr(cli, "_cmd_web", forbidden)
    monkeypatch.setattr(interactive, "endpoint_suggestion", lambda server: {
        "suggestedHost": "192.0.2.44", "suggestedPort": int(server["listen"].rsplit(":", 1)[1]), "addressSource": "lan",
    })


def conversation(monkeypatch, answers, arguments=None):
    remaining = iter(answers)
    prompts = []

    def answer(prompt):
        prompts.append(prompt)
        try:
            return next(remaining)
        except StopIteration:
            raise EOFError from None

    monkeypatch.setattr("builtins.input", answer)
    cli.main(["chat"] if arguments is None else arguments)
    return "\n".join(prompts)


def test_no_arguments_opens_web_control_panel(monkeypatch):
    calls = []
    monkeypatch.setattr(cli, "_cmd_web", lambda args: calls.append(args.cmd))
    cli.main([])
    assert calls == ["web"]
    assert not config.home().exists()


def test_server_launch_does_not_require_terminal_input(monkeypatch):
    monkeypatch.setattr(cli.sys.stdin, "isatty", lambda: False)
    monkeypatch.setattr(interactive, "chat", lambda: pytest.fail("pipeline entered interactive mode"))
    calls = []
    monkeypatch.setattr(cli, "_cmd_web", lambda args: calls.append(args.cmd))
    cli.main([])
    assert calls == ["web"]


@pytest.mark.parametrize("command", ["chat", "asistente"])
def test_explicit_chat_aliases(monkeypatch, capsys, command):
    conversation(monkeypatch, ["ayuda", "salir"], [command])
    assert "Vpn4HoundServer show-peer phone" in capsys.readouterr().out
    assert not config.home().exists()


def test_guided_creation_uses_full_tunnel(monkeypatch, capsys):
    config.init_server()
    prompts = conversation(monkeypatch, ["crear", "uno", "vpn.example.com", "", "y", "0"])
    client = config.load_client(config.peer_path("uno"))
    assert client["server"] == "vpn.example.com:51821"
    assert client["full_tunnel"] is True
    assert "[name] > " in prompts and "[server=" in prompts and "[port=" in prompts
    assert "[create y/N]" in prompts
    output = capsys.readouterr()
    assert "(full tunnel)" in output.out
    assert client["private_key"] not in output.out + output.err
    assert "peer private key" in output.err


def test_invalid_name_and_endpoint_are_explained_and_reprompted(monkeypatch, capsys):
    config.init_server()
    conversation(monkeypatch, ["3", "../escape", "uno", "http://bad", "51821", "vpn.example.com", "99999",
                               "vpn.example.com", "51821", "y", "0"])
    assert [p["name"] for p in config.list_peers()] == ["uno"]
    output = capsys.readouterr().out
    assert "Invalid name" in output
    assert "Invalid server/port" in output


def test_declining_create_does_not_write_keys_or_modify_server(monkeypatch):
    config.init_server()
    before = (config.home() / "server.json").read_bytes()
    conversation(monkeypatch, ["3", "uno", "vpn.example.com", "", "n", "0"])
    assert (config.home() / "server.json").read_bytes() == before
    assert not (config.home() / "peers").exists()


@pytest.mark.parametrize("tail", [["volver", "0"], []])
def test_cancel_or_eof_during_creation_has_no_side_effects(monkeypatch, tail):
    config.init_server()
    conversation(monkeypatch, ["3", *tail])
    assert config.list_peers() == []
    assert not (config.home() / "peers").exists()


@pytest.mark.parametrize("choice", ["5", "6", "7"])
def test_empty_peer_selection_explains_creation_without_requesting_placeholder(monkeypatch, capsys, choice):
    config.init_server()
    prompts = conversation(monkeypatch, [choice, "0"])
    assert "No peers. Choose 3" in capsys.readouterr().out
    assert "[peer]" not in prompts
    assert not (config.home() / "mitm").exists()


def test_select_existing_peer_by_number_with_retry(monkeypatch, capsys):
    config.init_server()
    client = config.add_peer("uno", "vpn.example.com:51821")
    conversation(monkeypatch, ["5", "NOMBRE", "1", "0"])
    output = capsys.readouterr()
    assert "Unknown peer" in output.out
    assert json.dumps(client, indent=2) in output.out
    assert "peer private key" in output.err


def test_list_peers_exposes_only_public_identifiers(monkeypatch, capsys):
    server = config.init_server()
    client = config.add_peer("uno", "vpn.example.com:51821")
    conversation(monkeypatch, ["2", "0"])
    output = capsys.readouterr().out
    assert "uno" in output and "10.77.0.2" in output
    assert server["private_key"] not in output and client["private_key"] not in output
    cli.main(["list-peers", "--json"])
    assert json.loads(capsys.readouterr().out) == [{"name": "uno", "ip": "10.77.0.2"}]


def test_remove_requires_confirmation(monkeypatch):
    config.init_server()
    config.add_peer("uno", "vpn.example.com:51821")
    conversation(monkeypatch, ["7", "uno", "n", "0"])
    assert config.list_peers()[0]["name"] == "uno"
    conversation(monkeypatch, ["7", "uno", "s", "0"])
    assert config.list_peers() == []


def test_initialize_validates_fields_and_never_overwrites_existing_server(monkeypatch, capsys):
    conversation(monkeypatch, ["1", "bad", "", "invalid", "10.77.0.1/32", "", "s", "0"])
    before = (config.home() / "server.json").read_bytes()
    conversation(monkeypatch, ["1", "", "", "s", "0"])
    assert (config.home() / "server.json").read_bytes() == before
    output = capsys.readouterr().out
    assert "address:port" in output and "already exists" in output


def test_missing_configuration_gives_next_step_and_keeps_menu(monkeypatch, capsys):
    conversation(monkeypatch, ["2", "0"])
    output = capsys.readouterr().out
    assert "Choose 1" in output and "Bye." in output


def test_interactive_sudo_returns_to_menu_and_preserves_home(monkeypatch, capsys):
    calls = []
    monkeypatch.setattr(interactive.os, "geteuid", lambda: 1000)

    def denied(*_args):
        raise PermissionError(errno.EACCES, "simulated configuration")

    def sudo(command, **kwargs):
        calls.append((command, kwargs))
        return SimpleNamespace(returncode=0)

    monkeypatch.setattr(cli, "_public_ca", denied)
    monkeypatch.setattr(interactive.subprocess, "run", sudo)
    conversation(monkeypatch, ["4", "ayuda", "0"])
    assert calls[0][0] == cli._sudo_command(["show-ca"])
    assert calls[0][1]["stdout"] is None
    assert "Start VPN" in capsys.readouterr().out


@pytest.mark.parametrize("status", [0, 1])
def test_protected_peer_list_uses_only_public_json_and_handles_sudo_denial(monkeypatch, capsys, status):
    monkeypatch.setattr(interactive.os, "geteuid", lambda: 1000)

    def denied():
        raise PermissionError(errno.EACCES, "simulated configuration")

    def sudo(command, **kwargs):
        assert command == cli._sudo_command(["list-peers", "--json"])
        assert kwargs["stdout"] == interactive.subprocess.PIPE
        return SimpleNamespace(returncode=status, stdout='[{"name":"uno","ip":"10.77.0.2"}]')

    monkeypatch.setattr(config, "list_peers", denied)
    monkeypatch.setattr(interactive.subprocess, "run", sudo)
    conversation(monkeypatch, ["2", "0"])
    output = capsys.readouterr().out
    assert ("uno  10.77.0.2" in output) is (status == 0)
    assert "Bye." in output


def test_keyboard_interrupt_exits_without_traceback(monkeypatch, capsys):
    def stop(_prompt):
        raise KeyboardInterrupt

    monkeypatch.setattr("builtins.input", stop)
    cli.main(["chat"])
    assert "Bye." in capsys.readouterr().out


@pytest.mark.parametrize("arguments", [["add-peer"], ["add-peer", "uno"]])
def test_incomplete_direct_command_explains_endpoint_with_concrete_example(capsys, arguments):
    with pytest.raises(SystemExit) as error:
        cli.main(arguments)
    assert error.value.code == 2
    output = capsys.readouterr().err
    assert "the following arguments are required" in output
    assert "192.168.1.50:51821" in output
    assert "without arguments" in output


def test_add_peer_accepts_detected_host_and_configured_port(monkeypatch):
    config.init_server(listen="0.0.0.0:12345")
    prompts = conversation(monkeypatch, ["add peer", "phone", "", "", "y", "0"])
    assert "[name] > " in prompts
    assert "[server=192.0.2.44] > " in prompts
    assert "[port=12345] > " in prompts
    assert config.load_client(config.peer_path("phone"))["server"] == "192.0.2.44:12345"


def test_question_mark_explains_current_field_without_changing_state(monkeypatch, capsys):
    config.init_server()
    prompts = conversation(monkeypatch, ["add peer", "?", "back", "0"])
    assert prompts.count("[name] > ") == 2
    assert "Device name" in capsys.readouterr().out
    assert not config.list_peers()


def test_offline_suggestion_requires_an_explicit_server_value(monkeypatch, capsys):
    config.init_server()
    monkeypatch.setattr(interactive, "endpoint_suggestion", lambda _server: {
        "suggestedHost": "", "suggestedPort": 51821, "addressSource": "lan",
    })
    prompts = conversation(monkeypatch, ["3", "phone", "?", "vpn.example.com", "", "y", "0"])
    assert "[server] > " in prompts
    output = capsys.readouterr().out
    assert "No local IP detected" in output and "ip -4 addr" in output
    assert config.load_client(config.peer_path("phone"))["server"] == "vpn.example.com:51821"


def test_protected_endpoint_hint_captures_public_metadata_only(monkeypatch):
    monkeypatch.setattr(interactive.os, "geteuid", lambda: 1000)

    def denied():
        raise PermissionError(errno.EACCES, "simulated configuration")

    def sudo(command, **kwargs):
        assert command == cli._sudo_command(["suggest-endpoint", "--json"])
        assert kwargs["stdout"] == interactive.subprocess.PIPE
        return SimpleNamespace(returncode=0, stdout='{"suggestedHost":"192.0.2.44","suggestedPort":12345,"addressSource":"listen"}')

    monkeypatch.setattr(config, "load", denied)
    monkeypatch.setattr(interactive.subprocess, "run", sudo)
    assert interactive._suggestion()["suggestedPort"] == 12345

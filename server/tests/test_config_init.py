import pytest

from vpn4hound.cli import main
from vpn4hound.tunnel import config

INVALID = [
    ("not-an-endpoint", "10.77.0.0/24"),   # sin puerto
    ("0.0.0.0:0", "10.77.0.0/24"),         # puerto inválido
    ("0.0.0.0:70000", "10.77.0.0/24"),
    ("0.0.0.0:51821", "fd00::/64"),        # IPv6
    ("0.0.0.0:51821", "10.77.0.1/24"),     # bits de host
    ("0.0.0.0:51821", "10.77.0.0/31"),     # demasiado pequeña
    ("0.0.0.0:51821", "0.0.0.0/0"),        # demasiado grande
]


def test_bracketed_ipv6_endpoints_are_valid_but_unspecified_is_listen_only():
    assert config.validate_endpoint("[2001:db8::10]:51821") == "[2001:db8::10]:51821"
    assert config.split_endpoint("[2001:db8::10]:51821") == ("2001:db8::10", 51821)
    assert config.init_server("[::]:51821", subnet6="fd00:77::/64")["listen"] == "[::]:51821"
    with pytest.raises(ValueError, match="unspecified"):
        config.validate_endpoint("[::]:51821")
    with pytest.raises(ValueError):
        config.validate_endpoint("2001:db8::10:51821")


@pytest.mark.parametrize("listen,subnet", INVALID)
def test_init_rejects_invalid_arguments_without_writing(listen, subnet, monkeypatch):
    monkeypatch.setattr(config.crypto, "generate_keypair", lambda: pytest.fail("keys generated before validation"))
    with pytest.raises(ValueError):
        config.init_server(listen, subnet)
    assert not (config.home() / "server.json").exists()


@pytest.mark.parametrize("listen,subnet", INVALID)
def test_cli_init_fails_cleanly_and_force_keeps_existing_config(listen, subnet):
    original = config.init_server()
    before = (config.home() / "server.json").read_bytes()
    with pytest.raises(SystemExit) as exc:
        main(["init", "--force", "--listen", listen, "--subnet", subnet])
    assert str(exc.value).startswith("error:")
    assert (config.home() / "server.json").read_bytes() == before and original["listen"] == "0.0.0.0:51821"


def _server_with_peer():
    config.init_server()
    config.add_peer("phone", "vpn.example.com:51821")
    return (config.home() / "server.json").read_bytes(), (config.home() / "peers" / "phone.json").read_bytes()


def test_force_with_existing_peers_needs_an_explicit_decision():
    server, profile = _server_with_peer()
    with pytest.raises(ValueError, match="--backup"):
        config.init_server(force=True)
    with pytest.raises(SystemExit):
        main(["init", "--force"])
    assert (config.home() / "server.json").read_bytes() == server
    assert (config.home() / "peers" / "phone.json").read_bytes() == profile


def test_force_backup_quarantines_old_identity_and_profiles():
    import stat
    server, profile = _server_with_peer()
    main(["init", "--force", "--backup"])
    [backup] = config.home().glob("backup-*")
    assert stat.S_IMODE(backup.stat().st_mode) == 0o700
    assert (backup / "server.json").read_bytes() == server and (backup / "peers" / "phone.json").read_bytes() == profile
    assert (config.home() / "server.json").read_bytes() != server and config.load()["peers"] == []
    assert not (config.home() / "peers").exists()  # no orphan secret left in the live directory


def test_force_discard_deletes_old_profiles_including_leftovers():
    server, _profile = _server_with_peer()
    (config.home() / "peers" / ".phone.json.crashed").write_text("{}")
    main(["init", "--force", "--discard-peers"])
    assert not (config.home() / "peers").exists() and not list(config.home().glob("backup-*"))
    assert (config.home() / "server.json").read_bytes() != server


def test_failed_backup_init_restores_peers_and_old_config(monkeypatch):
    server, profile = _server_with_peer()
    real = config._write
    monkeypatch.setattr(config, "_write", lambda path, data: (_ for _ in ()).throw(OSError("injected")) if path.name == "server.json" else real(path, data))
    with pytest.raises(OSError):
        config.init_server(force=True, old_peers="backup")
    assert (config.home() / "server.json").read_bytes() == server
    assert (config.home() / "peers" / "phone.json").read_bytes() == profile and not list(config.home().glob("backup-*"))


def test_init_without_force_still_refuses_existing_server():
    _server_with_peer()
    with pytest.raises(FileExistsError):
        config.init_server(old_peers="backup")

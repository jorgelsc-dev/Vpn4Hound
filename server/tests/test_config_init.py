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

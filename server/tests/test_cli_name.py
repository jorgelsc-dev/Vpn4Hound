from pathlib import Path
import tomllib

from vpn4hound import cli


def test_console_entrypoint_uses_exact_server_name(capsys):
    project = Path(__file__).resolve().parents[1] / "pyproject.toml"
    scripts = tomllib.loads(project.read_text())["project"]["scripts"]
    assert scripts == {"Vpn4HoundServer": "vpn4hound.cli:main"}
    parser = cli._build_parser()
    assert parser.prog == "Vpn4HoundServer"
    parser.print_help()
    output = capsys.readouterr().out
    assert "usage: Vpn4HoundServer" in output
    assert "usage: vpn4hound" not in output

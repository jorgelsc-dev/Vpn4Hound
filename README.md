# Vpn4Hound

Encrypted UDP VPN for Linux, in one repository with two independent packages:

| Folder | Package | Executable | What it is |
|---|---|---|---|
| [`server/`](server/README.md) | `vpn4hound` | `Vpn4HoundServer` | Isolated VPN server, traffic capture/inspection and web control panel |
| [`cli/`](cli/README.md) | `vpn4hound_cli` | `Vpn4HoundCli` | Full-tunnel Linux client |

Neither package imports the other. The wire protocol (`crypto.py`) is copied in both and kept compatible; `cli/tests/test_interop.py` checks it against `server/`.

## Development

```sh
cd server && python3 -m venv .venv && .venv/bin/pip install -e . pytest && .venv/bin/python -m pytest -q
cd cli    && python3 -m venv .venv && .venv/bin/pip install -e . pytest && .venv/bin/python -m pytest -q
```

CI: `.github/workflows/server.yml` and `.github/workflows/cli.yml`, each triggered only by changes to its own folder.

History of the former `Vpn4houndServer` and `Vpn4houndCli` repositories is preserved under `server/` and `cli/`.

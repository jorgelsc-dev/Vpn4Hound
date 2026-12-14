# Vpn4Hound

Encrypted UDP VPN for Linux, in one repository with two independent packages:

| Folder | Package | Executable | What it is |
|---|---|---|---|
| [`server/`](server/README.md) | `vpn4hound` | `Vpn4HoundServer` | Isolated VPN server, traffic capture/inspection and web control panel |
| [`cli/`](cli/README.md) | `vpn4hound_cli` | `Vpn4HoundCli` | Full-tunnel Linux client |

Neither package imports the other. The wire protocol (`crypto.py`) is copied in both and kept compatible; `cli/tests/test_interop.py` checks it against `server/`.

## Install

The server and the client are installed separately, usually on different machines. With apt (recommended; `apt upgrade` then brings every new release):

**Server** (the machine that runs the VPN and the control panel):

```sh
curl -fsSL https://jorgelsc-dev.github.io/Vpn4Hound/install.sh | sudo sh -s -- server
```

**Client** (each machine that connects to the VPN):

```sh
curl -fsSL https://jorgelsc-dev.github.io/Vpn4Hound/install.sh | sudo sh -s -- cli
```

Updates on either machine: `sudo apt update && sudo apt upgrade`. Logged in as root on a machine without `sudo` (common on Debian servers): drop `sudo`, e.g. `curl -fsSL https://jorgelsc-dev.github.io/Vpn4Hound/install.sh | sh -s -- server`.

The script adds `/etc/apt/keyrings/vpn4hound.gpg` (fingerprint `24D64BC3CFB1033052DD8C75FD0E569842C5AD6D`, checked when gpg is present) and `/etc/apt/sources.list.d/vpn4hound.sources`. Without an argument it only adds the repository (`sudo apt install vpn4hound-server` or `vpn4hound-cli` later). Without the apt repository: download the package for that machine from [Releases](https://github.com/jorgelsc-dev/Vpn4Hound/releases) and `sudo apt install ./vpn4hound-server_X.Y.Z_amd64.deb` (server) or `./vpn4hound-cli_X.Y.Z_amd64.deb` (client).

Targets: x86_64, Debian 13, Ubuntu 24.04+, Kali; CPython 3.12-3.14. Each package bundles its Python wheels and builds a private venv in `/opt/<package>` at install time, offline. Removing a package keeps `/etc/vpn4hound` and data.

## Updates

- **Server panel:** the toolbar shows the installed version; when a newer release exists an **Update to vX.Y.Z** button opens the notes and installs it (admin only): download, size + SHA-256 (release `SHA256SUMS`) + control-field check, stop the panel-owned VPN/MITM, `apt-get install`, re-exec on the same URL with the same token and sessions, and resume the services. Checked every 6 h (cached), `GET /api/manage/update?refresh=1` forces it.
- **Client:** `Vpn4HoundCli --check-update`, `sudo Vpn4HoundCli --update`; interactive starts print one line when a newer release exists (3 s timeout, before any route change; `--no-update-check` or `VPN4HOUND_NO_UPDATE_CHECK=1` disables it).
- Only `.deb` installations update themselves; source checkouts use `git pull`. Integrity relies on GitHub (HTTPS + the release checksums).

## Versioning and releases

Every push to `main` runs `.github/workflows/release.yml`: tests, next version, both `.deb`, an install test on Debian/Ubuntu/Kali, and a GitHub Release `vX.Y.Z` (one version for both packages). The version comes from [Conventional Commits](https://www.conventionalcommits.org/) since the last tag (`packaging/next_version.py`):

| Commit | Bump |
|---|---|
| `feat!:` / `BREAKING CHANGE:` footer | major |
| `feat:` | minor |
| `fix:` `perf:` `build:` `refactor:` `revert:` | patch |
| `docs:` `test:` `ci:` `chore:` `style:` | no release |

A `Release-As: 1.0.0` footer forces a version.

## Cryptography

VPN handshake (`crypto.py`, identical wire format in both packages): Noise_IK-style with **hybrid post-quantum key exchange**: ephemeral X25519 plus an ephemeral **ML-KEM-768** (FIPS 203) key per handshake; the transport keys depend on both, so traffic recorded today cannot be decrypted later by breaking X25519 alone. Data: ChaCha20-Poly1305 (256-bit keys). Requirements: `cryptography>=47` with OpenSSL 3.5+; both programs refuse to start otherwise.

- No downgrade: the classical v1 handshake is refused (`handshakesClassicRefused` in server status, warning in the log). Old clients and servers do not interoperate with this version.
- Handshake size: Msg1 1293 bytes, Msg2 1145 bytes (the reply is never larger than the request). The path to the server must carry 1321-byte IPv4 / 1341-byte IPv6 UDP datagrams; the client warns if it does not.
- Limits: peer **authentication** is still X25519 static keys (classical), and the client's identity in Msg1 is hidden only classically. A future quantum computer could not read recorded sessions, but an attacker with one at handshake time could impersonate a peer.
- TLS (dashboard over wsbuilder 2.1.0, MITM, profile downloads) negotiates hybrid `X25519MLKEM768` through OpenSSL 3.5+ when the other side supports it; certificates remain classical (ECDSA/RSA).

## Development

```sh
cd server && python3 -m venv .venv && .venv/bin/pip install -e . pytest && .venv/bin/python -m pytest -q
cd cli    && python3 -m venv .venv && .venv/bin/pip install -e . pytest && .venv/bin/python -m pytest -q
```

CI: `.github/workflows/server.yml` and `.github/workflows/cli.yml`, each triggered only by changes to its own folder.

History of the former `Vpn4houndServer` and `Vpn4houndCli` repositories is preserved under `server/` and `cli/`.

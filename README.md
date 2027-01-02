# Vpn4Hound

Encrypted UDP VPN for Linux, in one repository with two independent packages:

| Folder | Package | Command | What it is |
|---|---|---|---|
| [`server/`](server/README.md) | `vpn4hound-server` | `vpn4hound-server` | Isolated VPN server, traffic capture/inspection and web control panel |
| [`cli/`](cli/README.md) | `vpn4hound-cli` | `vpn4hound-cli` | Full-tunnel Linux client |

Everything is Rust, on the [wsbuilder](https://github.com/jorgelsc-dev/wsbuilder) library and `libc` (the browser side of the panel is Vue). [`common/`](common) holds the code both packages share: wire protocol, netlink and updates.

## Install

The server and the client are installed separately, usually on different machines. With apt (recommended; `apt upgrade` then brings every new release):

**Server** (the machine that runs the VPN and the control panel):

```sh
curl -fsSL https://jorgelsc-dev.github.io/vpn4hound/install-server.sh | sudo sh
```

**Client** (each machine that connects to the VPN):

```sh
curl -fsSL https://jorgelsc-dev.github.io/vpn4hound/install-cli.sh | sudo sh
```

Updates on either machine: `sudo apt update && sudo apt upgrade`. Logged in as root on a machine without `sudo` (common on Debian servers): drop `sudo`, e.g. `curl -fsSL https://jorgelsc-dev.github.io/vpn4hound/install-server.sh | sh`.

From a checkout: `sudo ./install-server.sh` or `sudo ./install-cli.sh`. The installer says so as soon as `sudo` accepts the password or fingerprint, and a broken apt source of another program does not stop it.

The scripts add `/etc/apt/keyrings/vpn4hound.gpg` (fingerprint `24D64BC3CFB1033052DD8C75FD0E569842C5AD6D`, checked when gpg is present) and `/etc/apt/sources.list.d/vpn4hound.sources`. To add only the repository, run `curl -fsSL https://jorgelsc-dev.github.io/vpn4hound/install.sh | sudo sh` (then `sudo apt install vpn4hound-server` or `vpn4hound-cli` later). Without the apt repository: download the package for that machine from [Releases](https://github.com/jorgelsc-dev/vpn4hound/releases) and `sudo apt install ./vpn4hound-server_X.Y.Z_ARCH.deb` (server) or `./vpn4hound-cli_X.Y.Z_ARCH.deb` (client).

Targets: x86_64 (`amd64`) and ARM64 (`arm64`); Debian 12+, Ubuntu 22.04+, Kali. Each package is a single executable. Removing a package keeps `/etc/vpn4hound` and data. On systems without apt but with glibc 2.34+ (Fedora, Arch), unpack the `.tar.gz` of the release into `/usr/local/bin`; the server also needs `iproute2`, `iptables` and `libsqlite3`. Alpine (musl) is not supported.

### Start at boot

Both packages have a systemd service, disabled until you ask for it:

```sh
sudo systemctl enable --now vpn4hound-server      # after vpn4hound-server init, or creating the server in the panel

sudo install -d -m 700 /etc/vpn4hound-cli         # client: one service per profile
sudo install -m 600 phone.json /etc/vpn4hound-cli/phone.json
sudo systemctl enable --now vpn4hound-cli@phone
```

Two optional extras: `sudo systemctl enable --now vpn4hound-mitm` also starts the HTTPS inspection with the server, and `/etc/vpn4hound-cli/phone.conf` holds options of the client, such as `OPTIONS=--lan --serve=5353/udp`.

They restart after a failure, for example when the network is not ready yet. Logs: `journalctl -u vpn4hound-server`. The panel shows a server or an inspection started this way and can stop and restart them.

## Updates

- **Server panel:** the toolbar shows the installed version; when a newer release exists an **Update to vX.Y.Z** button opens the notes and installs it (admin only): download, size + SHA-256 (release `SHA256SUMS`) + control-field check, stop the panel-owned VPN/MITM, `apt-get install`, re-exec on the same URL with the same token and sessions, and resume the services. Checked every 6 h (cached), `GET /api/manage/update?refresh=1` forces it.
- **Client:** `vpn4hound-cli --check-update`, `sudo vpn4hound-cli --update`; interactive starts print one line when a newer release exists (3 s timeout, before any route change; `--no-update-check` or `VPN4HOUND_NO_UPDATE_CHECK=1` disables it).
- Only `.deb` installations update themselves; source checkouts use `git pull`. Integrity relies on GitHub (HTTPS + the release checksums).

## Versioning and releases

Every push to `main` runs `.github/workflows/release.yml`: tests, next version, both packages for amd64 and arm64 (built in Debian 12 by `packaging/build_packages.sh`), an install test on Debian/Ubuntu/Kali, and a GitHub Release `vX.Y.Z` (one version for both packages). The version comes from [Conventional Commits](https://www.conventionalcommits.org/) since the last tag (`packaging/release`):

| Commit | Bump |
|---|---|
| `feat!:` / `BREAKING CHANGE:` footer | major |
| `feat:` | minor |
| `fix:` `perf:` `build:` `refactor:` `revert:` | patch |
| `docs:` `test:` `ci:` `chore:` `style:` | no release |

A `Release-As: 1.0.0` footer forces a version.

## Cryptography

VPN handshake (identical wire format in both packages): Noise_IK-style with **hybrid post-quantum key exchange**: ephemeral X25519 plus an ephemeral **ML-KEM-768** (FIPS 203) key per handshake; the transport keys depend on both, so traffic recorded today cannot be decrypted later by breaking X25519 alone. Data: ChaCha20-Poly1305 (256-bit keys). Both use wsbuilder's own implementations, which third parties have not audited.

- No downgrade: the classical v1 handshake is refused (`handshakesClassicRefused` in server status, warning in the log). Old clients and servers do not interoperate with this version.
- Handshake size: Msg1 1293 bytes, Msg2 1145 bytes (the reply is never larger than the request). The path to the server must carry 1321-byte IPv4 / 1341-byte IPv6 UDP datagrams; the client warns if it does not.
- Limits: peer **authentication** is still X25519 static keys (classical), and the client's identity in Msg1 is hidden only classically. A future quantum computer could not read recorded sessions, but an attacker with one at handshake time could impersonate a peer.
- TLS (HTTPS inspection, downloads) is TLS 1.3 by wsbuilder; certificates are classical (ECDSA/RSA). Servers and clients that only speak TLS 1.2 cannot be inspected and pass through encrypted.

## Development

```sh
cargo test --workspace
cli/scripts/run_integration.sh && server/scripts/run_integration.sh   # disposable namespaces, no root
cd server/viewer && npm ci && npm test && npm run build               # only for changes in the panel
```

wsbuilder is pinned to a git commit in `Cargo.toml` until its next release carries the query deadlines used here.

CI: `.github/workflows/server.yml` and `.github/workflows/cli.yml`, each triggered by changes to its own or shared code.

History of the former `Vpn4houndServer` and `Vpn4houndCli` repositories is preserved under `server/` and `cli/`.

#!/bin/sh
# Adds the Vpn4Hound APT repository (signed) and installs the package for this machine:
#   server machine:  curl -fsSL https://jorgelsc-dev.github.io/vpn4hound/install.sh | sudo sh -s -- server
#   client machine:  curl -fsSL https://jorgelsc-dev.github.io/vpn4hound/install.sh | sudo sh -s -- cli
#   repository only: curl -fsSL https://jorgelsc-dev.github.io/vpn4hound/install.sh | sudo sh
# Already root (e.g. a server without sudo): drop "sudo" and pipe to "sh -s -- server".
set -eu
BASE=${VPN4HOUND_APT_BASE:-https://jorgelsc-dev.github.io/vpn4hound}
FINGERPRINT=24D64BC3CFB1033052DD8C75FD0E569842C5AD6D
[ "$(id -u)" -eq 0 ] || { echo "Run as root: ... | sudo sh -s -- server|cli (or as root without sudo)" >&2; exit 1; }
SUDO=""
[ -n "${SUDO_USER:-}" ] && SUDO="sudo "  # hints match how this was run: no sudo when root ran it directly
ARCH=$(dpkg --print-architecture)
case "$ARCH" in amd64|arm64) ;; *) echo "Vpn4Hound packages are built for amd64 and arm64 only." >&2; exit 1 ;; esac
command -v curl >/dev/null || { apt-get update -qq && apt-get install -y -qq curl; }
install -d -m 0755 /etc/apt/keyrings
tmp=$(mktemp)
trap 'rm -f "$tmp"' EXIT
curl -fsSL "$BASE/vpn4hound-archive-keyring.gpg" -o "$tmp"
if command -v gpg >/dev/null; then
    gpg --show-keys --with-colons "$tmp" 2>/dev/null | grep -q "^fpr:::::::::$FINGERPRINT:" \
        || { echo "Signing key fingerprint mismatch: refusing to trust it." >&2; exit 1; }
fi
install -m 0644 "$tmp" /etc/apt/keyrings/vpn4hound.gpg
cat > /etc/apt/sources.list.d/vpn4hound.sources <<SRC
Types: deb
URIs: $BASE/apt
Suites: stable
Components: main
Architectures: $ARCH
Signed-By: /etc/apt/keyrings/vpn4hound.gpg
SRC
apt-get update -qq
packages=""
for name in "$@"; do
    case "$name" in server|cli) packages="$packages vpn4hound-$name" ;; *) echo "unknown package: $name (server, cli)" >&2; exit 1 ;; esac
done
if [ -n "$packages" ]; then
    DEBIAN_FRONTEND=noninteractive apt-get install -y $packages
else
    echo "Repository added. Install on the server: ${SUDO}apt install vpn4hound-server; on a client: ${SUDO}apt install vpn4hound-cli"
fi
echo "Updates: ${SUDO}apt update && ${SUDO}apt upgrade"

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
# First thing after sudo accepts the password or fingerprint, so the wait is never silent.
[ -n "${VPN4HOUND_ANNOUNCED:-}" ] || echo "==> Permission granted: setting up Vpn4Hound. This can take a minute..."
SUDO=""
[ -n "${SUDO_USER:-}" ] && SUDO="sudo "  # hints match how this was run: no sudo when root ran it directly
ARCH=$(dpkg --print-architecture)
case "$ARCH" in amd64|arm64) ;; *) echo "Vpn4Hound packages are built for amd64 and arm64 only." >&2; exit 1 ;; esac
packages=""
for name in "$@"; do
    case "$name" in server|cli) packages="$packages vpn4hound-$name" ;; *) echo "unknown package: $name (server, cli)" >&2; exit 1 ;; esac
done
export DEBIAN_FRONTEND=noninteractive

# Every source of this machine. One that is broken or gone is not ours to fix and must not stop the install.
refresh_all() {
    apt-get update -qq || echo "Warning: some apt sources of this machine fail (see above). They are not Vpn4Hound's; continuing." >&2
}

command -v curl >/dev/null || { refresh_all; apt-get install -y -qq curl ca-certificates; }
echo "==> [1/3] Adding the signed repository"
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
echo "==> [2/3] Reading the Vpn4Hound package list"
# Only our source: faster, and the other ones of this machine cannot make it fail.
apt-get update -qq -o Dir::Etc::sourcelist=/etc/apt/sources.list.d/vpn4hound.sources \
    -o Dir::Etc::sourceparts=/dev/null -o APT::Get::List-Cleanup=0
if [ -n "$packages" ]; then
    echo "==> [3/3] Downloading and installing$packages"
    # The dependencies come from the system's lists: refresh them only if they are missing or out of date.
    if ! apt-get install -s $packages >/dev/null 2>&1 || ! apt-get install -y $packages; then
        echo "==> Refreshing the system's package lists and trying again"
        refresh_all
        apt-get install -y $packages
    fi
    echo "==> Done: $(dpkg-query -W -f '${Package} ${Version}  ' $packages)"
else
    echo "Repository added. Install on the server: ${SUDO}apt install vpn4hound-server; on a client: ${SUDO}apt install vpn4hound-cli"
fi
echo "Updates: ${SUDO}apt update && ${SUDO}apt upgrade"

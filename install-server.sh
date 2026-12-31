#!/bin/sh
# Installs the Vpn4Hound server (VPN and control panel) through apt: adds the signed repository
# (/etc/apt/sources.list.d/vpn4hound.sources) and installs vpn4hound-server.
#   curl -fsSL https://jorgelsc-dev.github.io/vpn4hound/install-server.sh | sudo sh
#   or, from a checkout: sudo ./install-server.sh
# Afterwards: sudo apt update && sudo apt upgrade
# The repository set-up itself lives in install.sh (packaging/apt/install.sh).
set -eu
BASE=${VPN4HOUND_APT_BASE:-https://jorgelsc-dev.github.io/vpn4hound}
[ "$(id -u)" -eq 0 ] || { echo "Run as root: sudo ./install-server.sh, or curl ... | sudo sh" >&2; exit 1; }
command -v curl >/dev/null || { apt-get update -qq && apt-get install -y -qq curl ca-certificates; }
script=$(mktemp)
trap 'rm -f "$script"' EXIT
curl -fsSL "$BASE/install.sh" -o "$script"
sh "$script" server

#!/usr/bin/env bash
# Installs, upgrades in place, runs and removes both packages in throwaway containers.
# Usage: packaging/test_install.sh DIST_DIR [image ...]
set -euo pipefail
dist=$(cd "${1:?dist dir}" && pwd); shift
images=("${@:-debian:trixie ubuntu:24.04 kalilinux/kali-rolling}")
read -r -a images <<<"${images[*]}"
for image in "${images[@]}"; do
  echo "== $image"
  docker run --rm -v "$dist:/dist:ro" "$image" sh -euc '
    export DEBIAN_FRONTEND=noninteractive
    apt-get update -qq >/dev/null
    apt-get install -y -qq /dist/vpn4hound-cli_*.deb /dist/vpn4hound-server_*.deb >/dev/null
    python3 -V
    Vpn4HoundCli --version
    Vpn4HoundServer --version
    /opt/vpn4hound-cli/venv/bin/python -c "from vpn4hound_cli import crypto; crypto.require_pq(); print(\"cli ML-KEM ok\")"
    /opt/vpn4hound-server/venv/bin/python -c "from vpn4hound.tunnel import crypto; crypto.require_pq(); import wsbuilder; print(\"server ML-KEM ok, wsbuilder\", wsbuilder.__version__ if hasattr(wsbuilder, \"__version__\") else \"\")"
    test -f /usr/share/applications/vpn4hound-server.desktop -a -f /usr/share/icons/hicolor/scalable/apps/vpn4hound-server.svg
    dpkg-reconfigure vpn4hound-cli vpn4hound-server   # reinstall path: venv rebuilt, old one dropped
    test "$(ls -d /opt/vpn4hound-server/venv-* | wc -l)" = 1
    apt-get purge -y -qq vpn4hound-cli vpn4hound-server >/dev/null
    test ! -e /opt/vpn4hound-cli -a ! -e /opt/vpn4hound-server -a ! -e /usr/bin/Vpn4HoundCli
    echo "install/run/purge ok"
  '
done

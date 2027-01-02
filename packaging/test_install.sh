#!/usr/bin/env bash
# Installs, upgrades in place, runs and removes both packages in throwaway containers.
# Usage: packaging/test_install.sh DIST_DIR [image ...]
set -euo pipefail
dist=$(cd "${1:?dist dir}" && pwd); shift
images=("${@:-debian:bookworm debian:trixie ubuntu:22.04 ubuntu:24.04 kalilinux/kali-rolling}")
read -r -a images <<<"${images[*]}"
for image in "${images[@]}"; do
  echo "== $image"
  docker run --rm -v "$dist:/dist:ro" "$image" sh -euc '
    export DEBIAN_FRONTEND=noninteractive
    apt-get update -qq >/dev/null
    apt-get install -y -qq /dist/vpn4hound-cli_*_$(dpkg --print-architecture).deb /dist/vpn4hound-server_*_$(dpkg --print-architecture).deb >/dev/null
    vpn4hound-cli --version
    vpn4hound-server --version
    Vpn4HoundServer --version >/dev/null && Vpn4HoundCli --version >/dev/null   # the old names still work
    test -z "$(vpn4hound-server --version 2>&1 >/dev/null)"   # the loader has nothing to complain about
    ls /usr/lib/*/libsqlite3.so.0 >/dev/null                 # loaded at run time by the capture
    test -f /usr/lib/systemd/system/vpn4hound-server.service -a -f /usr/lib/systemd/system/vpn4hound-web.service -a -f /usr/lib/systemd/system/vpn4hound-mitm.service -a -f /usr/lib/systemd/system/vpn4hound-cli@.service
    vpn4hound-server list 2>&1 | grep -q "vpn4hound-server init"   # runs, and says what is missing
    vpn4hound-server init >/dev/null
    vpn4hound-server add phone 192.0.2.1:51821 >/dev/null 2>&1
    vpn4hound-server list | grep -q phone
    vpn4hound-server view phone 2>/dev/null | grep -q private_key
    vpn4hound-server del phone >/dev/null
    test ! -e /opt/vpn4hound-cli
    test -x /opt/vpn4hound-server/desktop-launch
    test -f /usr/share/applications/vpn4hound-server.desktop -a -f /usr/share/icons/hicolor/scalable/apps/vpn4hound-server.svg
    mkdir -p /opt/vpn4hound-server/venv-0.3.0 && ln -s venv-0.3.0 /opt/vpn4hound-server/venv   # left by the Python versions
    dpkg-reconfigure vpn4hound-server
    test "$(ls /opt/vpn4hound-server)" = desktop-launch
    apt-get purge -y -qq vpn4hound-cli vpn4hound-server >/dev/null
    test ! -e /opt/vpn4hound-cli -a ! -e /opt/vpn4hound-server -a ! -e /usr/bin/Vpn4HoundCli -a ! -e /usr/bin/Vpn4HoundServer -a ! -L /usr/bin/vpn4hound-server -a ! -L /usr/bin/vpn4hound-cli
    echo "install/run/purge ok"
  '
done

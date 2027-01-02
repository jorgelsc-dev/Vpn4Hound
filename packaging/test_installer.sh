#!/usr/bin/env bash
# Runs install-cli.sh and install-server.sh in throwaway containers against a local repository signed
# with a temporary key, on a machine that also has a broken apt source.
# Usage: packaging/test_installer.sh DIST_DIR [image ...]   (needs docker, gpg and apt-utils)
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
dist=$(cd "${1:?dist dir}" && pwd); shift
images=("$@")
[ $# -gt 0 ] || images=(debian:bookworm debian:trixie ubuntu:22.04 ubuntu:24.04 kalilinux/kali-rolling)
work=$(mktemp -d)
trap 'gpgconf --homedir "$work/gnupg" --kill all; rm -rf "$work"' EXIT
chmod 755 "$work"
install -d -m 700 "$work/gnupg"
export GNUPGHOME="$work/gnupg"
gpg --batch --quiet --passphrase '' --quick-generate-key "installer test" rsa3072 sign never
key=$(gpg --list-secret-keys --with-colons | awk -F: '/^fpr/{print $10; exit}')
"$here/build_apt_repo.sh" "$dist" "$work/site" "$key" >/dev/null
for image in "${images[@]}"; do
  echo "== $image"
  docker run --rm -v "$work/site:/site:ro" "$image" sh -euc '
    # No gpg in these images, so the temporary key passes the fingerprint check.
    if command -v gpg >/dev/null; then echo "gpg present"; exit 1; fi
    apt-get update -qq >/dev/null; apt-get install -y -qq curl ca-certificates >/dev/null 2>&1
    printf "Types: deb\nURIs: file:/nowhere/\nSuites: ./\nTrusted: yes\n" > /etc/apt/sources.list.d/broken.sources
    if apt-get update -qq >/dev/null 2>&1; then echo "the source is not broken"; exit 1; fi
    export VPN4HOUND_APT_BASE=file:///site
    sh < /site/install-cli.sh > /tmp/cli.log 2>&1 || { cat /tmp/cli.log; exit 1; }
    head -n 1 /tmp/cli.log | grep -q "^==> Permission granted"
    if grep -q nowhere /tmp/cli.log; then cat /tmp/cli.log; exit 1; fi   # the broken source is not even read
    vpn4hound-cli --version
    rm -rf /var/lib/apt/lists/*             # no lists: the full refresh fails in part and the install goes on
    sh < /site/install-server.sh > /tmp/server.log 2>&1 || { cat /tmp/server.log; exit 1; }
    grep -q "Warning: some apt sources" /tmp/server.log
    vpn4hound-server --version
    echo "installer ok"
  '
done

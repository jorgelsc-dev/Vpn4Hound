#!/usr/bin/env bash
# Builds both packages for the architecture of this computer inside Debian 12, whose older glibc lets them run on
# Ubuntu 22.04, Debian 12 and anything newer. Needs docker.
# Usage: packaging/build_packages.sh VERSION OUTDIR
set -euo pipefail
version=${1:?version} out=${2:?outdir}
root=$(git rev-parse --show-toplevel)
mkdir -p "$out"; out=$(cd "$out" && pwd)
docker run --rm -v "$root:/src" -v "$out:/out" -w /src -e OWNER="$(id -u):$(id -g)" rust:1-bookworm bash -euc '
  git config --global --add safe.directory /src
  trap "chown -R $OWNER /out /src/target" EXIT
  for component in server cli; do packaging/build_deb.sh "$component" "$0" /out; done
' "$version"

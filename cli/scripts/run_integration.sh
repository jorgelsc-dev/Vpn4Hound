#!/bin/sh
# Integration tests inside an ephemeral user+network+mount namespace (no root, no host changes).
set -eu
cd "$(dirname "$0")/.."
cargo test --quiet --test integration --no-run
VPN4HOUND_INTEGRATION=1 exec unshare --user --map-root-user --net --mount \
    cargo test --quiet --test integration --offline -- --ignored --test-threads=1 "$@"

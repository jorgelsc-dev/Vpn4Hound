#!/bin/sh
# Integration tests of the server with the real client, in disposable user, network and mount namespaces
# (no root, no changes to this computer).
set -eu
cd "$(dirname "$0")/../.."
cargo build --quiet --locked --workspace
cargo test --quiet --locked -p vpn4hound-server --test integration --no-run
VPN4HOUND_INTEGRATION=1 exec unshare --user --map-root-user --net --mount sh -euc '
    mount -t tmpfs tmpfs /run
    exec cargo test --quiet --locked --offline -p vpn4hound-server --test integration -- --ignored --test-threads=1 "$@"
' sh "$@"

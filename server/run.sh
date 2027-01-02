#!/usr/bin/env bash
# Builds and starts the server control panel (loopback) from a checkout; it asks for sudo.
# Usage: ./run.sh [vpn4hound-server arguments]   e.g. ./run.sh web --port 8765
set -euo pipefail
root=$(dirname "$(dirname "$(readlink -f "$0")")")
cargo build --quiet --locked --release --manifest-path "$root/Cargo.toml" -p vpn4hound-server
exec "$root/target/release/vpn4hound-server" "$@"

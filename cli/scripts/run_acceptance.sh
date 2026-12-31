#!/bin/sh
# Full client acceptance: unit tests, namespace integration (no root, no host changes) and benchmark.
set -eu
cd "$(dirname "$0")/.."
cargo test --quiet -p vpn4hound-common -p vpn4hound-cli
scripts/run_integration.sh
cargo run --quiet --release --example bench

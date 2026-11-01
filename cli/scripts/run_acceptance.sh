#!/bin/sh
# Full client acceptance: unit suite, namespace integration (no root, no host changes) and benchmark.
set -eu
cd "$(dirname "$0")/.."
PYTHON="${PYTHON:-.venv/bin/python}"
"$PYTHON" -m pytest -q
PYTHON="$PYTHON" scripts/run_integration.sh -q
"$PYTHON" scripts/bench_dataplane.py

#!/bin/sh
# Opt-in integration tests inside an ephemeral user+network namespace (no root, no host changes).
set -eu
cd "$(dirname "$0")/.."
VPN4HOUND_INTEGRATION=1 exec unshare --user --map-root-user --net "${PYTHON:-.venv/bin/python}" -m pytest -v tests/test_integration.py "$@"

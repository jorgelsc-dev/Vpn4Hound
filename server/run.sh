#!/usr/bin/env bash
# Starts the Vpn4hound server control panel (loopback). Creates .venv on first run.
# Usage: ./run.sh [Vpn4HoundServer arguments]   e.g. ./run.sh web --port 8765
set -euo pipefail
cd "$(dirname "$0")"
if [[ ! -x .venv/bin/Vpn4HoundServer ]]; then
  python3 -c 'import sys; sys.exit(sys.version_info < (3, 12))' || { echo "Python 3.12+ is required." >&2; exit 1; }
  python3 -m venv .venv
  .venv/bin/python -m pip install --upgrade pip
  .venv/bin/python -m pip install -e .
fi
exec .venv/bin/Vpn4HoundServer "$@"

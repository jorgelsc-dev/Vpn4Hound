#!/usr/bin/env bash
# Run by the desktop launcher inside a terminal: starts the control panel (asks for sudo),
# which prints its access URL, and keeps the window open after it stops.
cd "$(dirname "$(readlink -f "$0")")/.."
printf '\033]0;Vpn4HoundServer\007'
./run.sh "$@"
status=$?
echo
read -rp "Vpn4HoundServer stopped (exit $status). Press Enter to close this window. " _

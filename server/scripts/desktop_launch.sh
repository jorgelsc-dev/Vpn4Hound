#!/usr/bin/env bash
# Run by the desktop launcher inside a terminal: starts the control panel (asks for sudo),
# which prints its access URL, and keeps the window open after it stops.
cd "$(dirname "$(readlink -f "$0")")/.."
printf '\033]0;vpn4hound-server\007'
./run.sh "$@"
status=$?
echo
read -rp "vpn4hound-server stopped (exit $status). Press Enter to close this window. " _

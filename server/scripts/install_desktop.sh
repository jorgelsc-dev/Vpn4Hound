#!/usr/bin/env bash
# Adds (or removes) the Vpn4Hound Server launcher for the current user: app icon in the
# applications menu and, with --pin, in the GNOME dash. No root, nothing outside ~/.local.
# Usage: scripts/install_desktop.sh [--pin] | --uninstall
set -euo pipefail
ROOT="$(cd "$(dirname "$(readlink -f "$0")")/.." && pwd)"
APPS="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
ICONS="${XDG_DATA_HOME:-$HOME/.local/share}/icons/hicolor/scalable/apps"
ID=vpn4hound-server
DESKTOP="$APPS/$ID.desktop"

favorites() {  # GNOME dash; silently skipped on other desktops
  command -v gsettings >/dev/null && gsettings writable org.gnome.shell favorite-apps >/dev/null 2>&1 || return 0
  python3 - "$1" "$ID.desktop" <<'PY'
import ast, subprocess, sys
action, app = sys.argv[1:]
current = ast.literal_eval(subprocess.check_output(["gsettings", "get", "org.gnome.shell", "favorite-apps"], text=True).replace("@as ", ""))
new = [a for a in current if a != app] + ([app] if action == "pin" else [])
if new != current:
    subprocess.check_call(["gsettings", "set", "org.gnome.shell", "favorite-apps", str(new)])
PY
}

if [[ "${1:-}" == "--uninstall" ]]; then
  favorites unpin
  rm -f "$DESKTOP" "$ICONS/$ID.svg"
  command -v update-desktop-database >/dev/null && update-desktop-database "$APPS" || true
  echo "Removed the Vpn4Hound Server launcher."
  exit 0
fi

mkdir -p "$APPS" "$ICONS"
install -m 0644 "$ROOT/vpn4hound/web/assets/icon.svg" "$ICONS/$ID.svg"
chmod 0755 "$ROOT/scripts/desktop_launch.sh"
cat > "$DESKTOP" <<DESK
[Desktop Entry]
Type=Application
Name=Vpn4Hound Server
GenericName=VPN server control panel
Comment=Start the Vpn4Hound server control panel in a terminal; it asks for sudo and prints the access URL
Exec="$ROOT/scripts/desktop_launch.sh"
Icon=$ID
Terminal=true
Categories=Network;Security;
Keywords=vpn;server;panel;vpn4hound;
StartupNotify=false
DESK
chmod 0644 "$DESKTOP"
command -v update-desktop-database >/dev/null && update-desktop-database "$APPS" || true
command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -q -t "${ICONS%/scalable/apps}" || true
[[ "${1:-}" == "--pin" ]] && favorites pin
echo "Installed: $DESKTOP"

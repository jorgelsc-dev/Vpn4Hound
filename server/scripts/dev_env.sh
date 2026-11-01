#!/bin/bash
# Entorno de desarrollo sin sudo: servidor + peer + tráfico de prueba dentro de `unshare -rnm`.
# Uso: unshare -Urnm bash scripts/dev_env.sh
# Imprime su VPN4HOUND_RUN temporal para el dashboard.
set -euo pipefail
if [[ $(readlink /proc/self/ns/net) == $(readlink /proc/1/ns/net) || $(readlink /proc/self/ns/mnt) == $(readlink /proc/1/ns/mnt) ]]; then
  echo "Use unshare -Urnm; disposable network and mount namespaces are required." >&2
  exit 1
fi
mount -t tmpfs tmpfs /run
ip link set lo up
cd "$(dirname "$0")/.."
export VPN4HOUND_CLI="$PWD/.venv/bin/Vpn4HoundServer"
export VPN4HOUND_CLIENT="${VPN4HOUND_CLIENT:-$PWD/../Vpn4houndCli/.venv/bin/Vpn4HoundCli}"
D=$(mktemp -d -t v4h-dev-XXXXXX); mkdir -p $D/run $D/xdg; chmod 755 $D $D/run
export XDG_DATA_HOME=$D/xdg VPN4HOUND_HOME=$D/home VPN4HOUND_RUN=$D/run SUDO_UID=${SUDO_UID:-1000}
cleanup() { kill $(jobs -p) 2>/dev/null || true; ip netns del v4h-cli 2>/dev/null || true; ip netns del v4h-net 2>/dev/null || true; }
trap cleanup EXIT
ip netns add v4h-cli; ip netns add v4h-net
ip link add v4h-veth0 type veth peer name v4h-veth1; ip link set v4h-veth1 netns v4h-cli
ip addr add 192.168.77.1/24 dev v4h-veth0; ip link set v4h-veth0 up
ip netns exec v4h-cli sh -c 'ip addr add 192.168.77.2/24 dev v4h-veth1; ip link set v4h-veth1 up; ip link set lo up; ip route add default via 192.168.77.1'
ip link add v4h-wan0 type veth peer name v4h-wan1; ip link set v4h-wan1 netns v4h-net
ip addr add 198.51.100.1/24 dev v4h-wan0; ip link set v4h-wan0 up; ip route add default via 198.51.100.10
ip netns exec v4h-net sh -c 'ip addr add 198.51.100.10/24 dev v4h-wan1; ip link set v4h-wan1 up; ip link set lo up'
mkdir -p $D/www; echo "hola desde la internet de prueba" > $D/www/index.html
ip netns exec v4h-net python3 -m http.server 8000 --bind 198.51.100.10 --directory $D/www >/dev/null 2>&1 &
"$VPN4HOUND_CLI" init --listen 192.168.77.1:51821 >/dev/null
"$VPN4HOUND_CLI" add-peer dev 192.168.77.1:51821 >/dev/null
"$VPN4HOUND_CLI" up & sleep 3
ip netns exec v4h-cli "$VPN4HOUND_CLIENT" "$D/home/peers/dev.json" & sleep 3
echo "LISTO: servidor+peer arriba. Run dir: $D/run"
while true; do ip netns exec v4h-cli python3 -c "import urllib.request as u; u.urlopen('http://198.51.100.10:8000', timeout=3).read()" 2>/dev/null || true; sleep 2; done

#!/bin/bash
# E2E con namespaces: cliente --VPN--> servidor (host) --NAT--> "internet" (198.51.100.10).
# Uso: unshare -Urnm bash scripts/e2e_netns.sh (nunca sudo en la red real).
set -euo pipefail
if [[ $(readlink /proc/self/ns/net) == $(readlink /proc/1/ns/net) || $(readlink /proc/self/ns/mnt) == $(readlink /proc/1/ns/mnt) ]]; then
  echo "Use unshare -Urnm; disposable network and mount namespaces are required." >&2
  exit 1
fi
mount -t tmpfs tmpfs /run
cd "$(dirname "$0")/.."
export VPN4HOUND_CLI="$PWD/.venv/bin/Vpn4HoundServer"
export VPN4HOUND_CLIENT="${VPN4HOUND_CLIENT:-$PWD/../Vpn4houndCli/.venv/bin/Vpn4HoundCli}"
H=$(mktemp -d); export VPN4HOUND_HOME=$H VPN4HOUND_RUN=$H/run
export XDG_DATA_HOME=$H/xdg
unset SUDO_UID SUDO_GID SNIFF4HOUND_INVOKING_UID VPN4HOUND_UID
cleanup() { kill $(jobs -p) 2>/dev/null || true; ip netns del v4h-cli 2>/dev/null || true; ip netns del v4h-net 2>/dev/null || true
            ip link del v4h-veth0 2>/dev/null || true; ip link del v4h-wan0 2>/dev/null || true; rm -rf "$H"; }
trap cleanup EXIT
ip netns add v4h-cli; ip netns add v4h-net
# LAN cliente <-> servidor
ip link add v4h-veth0 type veth peer name v4h-veth1; ip link set v4h-veth1 netns v4h-cli
ip addr add 192.168.77.1/24 dev v4h-veth0; ip link set v4h-veth0 up
ip netns exec v4h-cli sh -c 'ip addr add 192.168.77.2/24 dev v4h-veth1; ip link set v4h-veth1 up; ip link set lo up; ip route add default via 192.168.77.1'
# WAN servidor <-> "internet"
ip link add v4h-wan0 type veth peer name v4h-wan1; ip link set v4h-wan1 netns v4h-net
ip addr add 198.51.100.1/24 dev v4h-wan0; ip link set v4h-wan0 up; ip route add default via 198.51.100.10
ip netns exec v4h-net sh -c 'ip addr add 198.51.100.10/24 dev v4h-wan1; ip link set v4h-wan1 up; ip link set lo up'
ip netns exec v4h-net python3 -m http.server 8000 --bind 198.51.100.10 >/dev/null 2>&1 &
FWD0=$(cat /proc/sys/net/ipv4/ip_forward)
"$VPN4HOUND_CLI" init --listen 192.168.77.1:51821 >/dev/null
"$VPN4HOUND_CLI" add-peer t 192.168.77.1:51821 >/dev/null
"$VPN4HOUND_CLI" up & SRV=$!; sleep 2
SERVER_NS=$(python3 -c 'import json,os; print(json.load(open(os.environ["VPN4HOUND_RUN"]+"/status.json"))["network_namespace"])')
ip netns exec v4h-cli "$VPN4HOUND_CLIENT" "$H/peers/t.json" & sleep 4
fail=0; chk() { if "$@"; then echo "  OK  $*"; else echo "  FAIL $*"; fail=1; fi; }
echo "== túnel";    chk ip netns exec v4h-cli ping -c 2 -W 2 10.77.0.1
echo "== NAT";      chk ip netns exec v4h-cli ping -c 2 -W 2 198.51.100.10
echo "== TCP/HTTP"; chk ip netns exec v4h-cli python3 -c "import urllib.request as u; assert b'Directory listing' in u.urlopen('http://198.51.100.10:8000', timeout=5).read()"
echo "== inspección: Sniffer de Sniff4Hound sobre el espejo"
mkdir -p $H/insp; PYTHONPATH=$PWD ip netns exec "$SERVER_NS" .venv/bin/python scripts/e2e_inspect.py $H/insp 12 10.77.0.2 & INSP=$!; sleep 3
ip netns exec v4h-cli ping -c 3 -W 2 198.51.100.10 >/dev/null || true
ip netns exec v4h-cli python3 -c "import urllib.request as u; u.urlopen('http://198.51.100.10:8000', timeout=5).read()" || true
chk wait $INSP
echo "== espejo (AF_PACKET en vpn4m0)"
ip netns exec "$SERVER_NS" python3 - <<'PY' &
import socket, time
s = socket.socket(socket.AF_PACKET, socket.SOCK_RAW, socket.ntohs(3)); s.bind(("vpn4m0", 0)); s.settimeout(1)
end, n = time.time() + 6, 0
while time.time() < end:
    try: f = s.recv(65535)
    except socket.timeout: continue
    if f[12:14] == b"\x08\x00" and f[26:30] == bytes([10, 77, 0, 2]): n += 1
print("frames espejados del peer:", n); raise SystemExit(0 if n else 1)
PY
SNIFF=$!; sleep 1
ip netns exec v4h-cli ping -c 3 -W 2 198.51.100.10 >/dev/null || true
chk wait $SNIFF
echo "== estado"; "$VPN4HOUND_CLI" status
echo "== MITM opt-in a través del túnel"
export VPN4HOUND_DATA=$H/data; mkdir -p "$VPN4HOUND_DATA"
python3 - <<PY
from vpn4hound.mitm.ca import CA
import json; ca = CA("$H/upca", "Fake Internet CA")
for h in ("test.local", "pass.local"): ca.server_context(h)
json.dump({"domains": ["test.local"], "port": 8443, "upstream_cafile": "$H/upca/ca.pem"}, open("$H/mitm.json", "w"))
PY
cat > $H/tls_srv.py <<'PY'
import socket, ssl, sys
from vpn4hound.mitm.ca import CA
host, ip = sys.argv[1], sys.argv[2]
ctx = CA(sys.argv[3]).server_context(host)
s = socket.socket(); s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1); s.bind((ip, 443)); s.listen(5)
while True:
    c, _ = s.accept()
    try:
        with ctx.wrap_socket(c, server_side=True) as t:
            t.recv(4096); t.sendall(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nSet-Cookie: s=1\r\n\r\nok")
    except OSError: pass
PY
ip netns exec v4h-net ip addr add 198.51.100.11/24 dev v4h-wan1
PYTHONPATH=$PWD ip netns exec v4h-net python3 $H/tls_srv.py test.local 198.51.100.10 $H/upca >/dev/null 2>&1 &
PYTHONPATH=$PWD ip netns exec v4h-net python3 $H/tls_srv.py pass.local 198.51.100.11 $H/upca >/dev/null 2>&1 &
"$VPN4HOUND_CLI" mitm run & MITM=$!; sleep 3
"$VPN4HOUND_CLI" mitm ca > $H/mitm_ca.pem
issuer() { ip netns exec v4h-cli timeout 15 python3 - "$@" <<'PY'
import socket, ssl, sys
ip, name, trust = sys.argv[1:4]
ctx = ssl.create_default_context(cafile=trust)
with ctx.wrap_socket(socket.create_connection((ip, 443), timeout=5), server_hostname=name) as s:
    s.sendall(b"GET /secret HTTP/1.1\r\nHost: x\r\nCookie: sid=SUPERSECRET\r\n\r\n")
    body = s.recv(4096)
    from cryptography import x509
    cert = x509.load_der_x509_certificate(s.getpeercert(True))
    print(cert.issuer.rfc4514_string() + "|" + body.split(b"\r\n\r\n")[-1].decode())
PY
}
chk test "$(issuer 198.51.100.10 test.local $H/mitm_ca.pem)" = "CN=Vpn4hound CA|ok"
chk test "$(issuer 198.51.100.11 pass.local $H/upca/ca.pem)" = "CN=Fake Internet CA|ok"   # no descifrado: llega el cert original
sleep 1
echo "-- fila registrada:"; "$VPN4HOUND_CLI" mitm log
chk sh -c "\"$VPN4HOUND_CLI\" mitm log | grep -q 'test.local GET /secret 200'"
chk sh -c "! \"$VPN4HOUND_CLI\" mitm log | grep -q 'pass.local'"
chk sh -c "! sqlite3 $VPN4HOUND_DATA/mitm.db 'select req_headers from mitm_http' | grep -q SUPERSECRET"
kill -TERM $MITM; wait $MITM 2>/dev/null || true
chk sh -c "! ip netns exec \"$SERVER_NS\" iptables -t nat -S | grep -q vpn4hound-mitm"
kill -TERM $SRV; wait $SRV 2>/dev/null || true
chk sh -c "! iptables -S | grep -q vpn4hound && ! iptables -t nat -S | grep -q vpn4hound"
chk test "$(cat /proc/sys/net/ipv4/ip_forward)" = "$FWD0"
[ $fail = 0 ] && echo "TODO OK" || { echo "HAY FALLOS"; exit 1; }

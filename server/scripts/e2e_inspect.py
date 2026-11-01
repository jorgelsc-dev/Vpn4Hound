"""Arranca el Sniffer de Sniff4Hound sobre el espejo y comprueba que registra el tráfico del peer.
Uso: e2e_inspect.py DIR SEGUNDOS IP_PEER  (necesita AF_PACKET: root o userns)."""
import os
import sys
import time

d, secs, peer_ip = sys.argv[1], float(sys.argv[2]), sys.argv[3]
os.environ.update(SNIFF4HOUND_DATA_DIR=d, SNIFF4HOUND_DB_PATH=f"{d}/t.db")
from vpn4hound.inspect.sniffer import Sniffer
from vpn4hound.inspect.store import SniffStore


class Hub:
    def broadcast(self, *a, **k):
        pass


store = SniffStore(os.environ["SNIFF4HOUND_DB_PATH"])
sn = Sniffer(store, Hub(), interfaces=("vpn4m0",))
sn.start()
time.sleep(secs)
snap = sn.snapshot()
packets = store.list_packets(limit=500)
flows = store.list_flows(limit=100)
sn.stop()
print(f"packets_seen={snap.get('packets_seen')} guardados={len(packets)} flows={len(flows)}")
for f in flows[:3]:
    print("  flow:", {k: f.get(k) for k in ("src_ip", "dst_ip", "proto", "dst_port") if k in f})
ok = any(peer_ip in (str(p.get("src_ip")), str(p.get("dst_ip"))) for p in packets + flows)
print("peer visible en la BD:", ok)
raise SystemExit(0 if ok else 1)

"""Disposable local-only web inspector fixture; no real CA, VPN or traffic."""
import http.client
from datetime import datetime, timedelta, timezone
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import os
from pathlib import Path
import sys
import sqlite3
import tempfile
import threading
import time

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from vpn4hound.mitm.ca import CA
from vpn4hound.web.service import create_servers


class Origin(BaseHTTPRequestHandler):
    def do_GET(self):
        body = b'{"result":"local preview fixture"}\n<script>window.fakeAttack=true</script>'
        self.send_response(200)
        self.send_header("Content-Type", "text/plain")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *_args):
        pass


def main():
    with tempfile.TemporaryDirectory(prefix="v4h-web-preview-") as directory:
        os.environ["VPN4HOUND_HOME"] = directory
        os.environ["VPN4HOUND_RUN"] = str(Path(directory) / "run")
        os.environ["VPN4HOUND_DATA"] = str(Path(directory) / "data")
        origin = ThreadingHTTPServer(("127.0.0.1", 0), Origin)
        # Synthetic packet history makes UI filtering/pagination reproducible
        # without touching capture, routes, real traffic or user datastores.
        packet_path = Path(directory) / "preview-packets.db"
        with sqlite3.connect(packet_path) as database:
            database.execute("CREATE TABLE packets (id INTEGER PRIMARY KEY,created_at TEXT,src_ip TEXT,dst_ip TEXT,src_port INTEGER,dst_port INTEGER,proto TEXT,length INTEGER,summary TEXT,payload_text TEXT,payload_hex TEXT,interface TEXT,direction TEXT,ttl INTEGER,tcp_flags TEXT)")
            now = datetime.now(timezone.utc)
            for index in range(1, 361):
                protocol = ["dns", "tls", "tcp", "icmp"][index % 4]
                peer, remote = "10.77.0.2", "198.51.100.20"
                incoming = index % 2 == 0
                port = {"dns": 53, "tls": 443, "tcp": 8080, "icmp": 0}[protocol]
                text = '<script>window.fakeAttack=true</script>' if index == 359 else ''
                summary = "historical-only packet" if index == 1 else "DNS query api.example.test A" if protocol == "dns" else protocol.upper() + " fixture exchange"
                database.execute("INSERT INTO packets VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)", (index, (now - timedelta(seconds=(360-index)*10)).isoformat(), remote if incoming else peer, peer if incoming else remote,
                                 port if incoming else 51000, 51000 if incoming else port, protocol, 60 + index % 12 * 120, summary, text, text.encode().hex(' '), "vpn4m0", "incoming" if incoming else "outgoing", 64, "ACK"))
        inspector, proxy = create_servers(port=0, proxy_port=0, ca=CA(Path(directory) / "ca"),
                                          all_domains=True, packets_db=packet_path)
        class SimulatedProcess:
            pid = 424242
            code = None

            def poll(self):
                return self.code

            def terminate(self):
                self.code = 0

            def wait(self, timeout=None):
                return self.code

        inspector.manager.spawn = lambda *_args, **_kwargs: SimulatedProcess()
        def simulated_status():
            child = inspector.manager.children.get("vpn")
            if child is not None and child.poll() is None:
                return {"pid": child.pid, "updated": time.time(), "role": "server", "network_namespace": "v4hs-deadbeef", "peers": []}
            return None
        inspector.manager._external_status = simulated_status
        servers = [origin, proxy, inspector]
        workers = [threading.Thread(target=server.serve_forever, daemon=True) for server in servers]
        for worker in workers:
            worker.start()
        try:
            connection = http.client.HTTPConnection(*proxy.server_address, timeout=5)
            try:
                connection.request("GET", f"http://127.0.0.1:{origin.server_port}/fixture")
                connection.getresponse().read()
            finally:
                connection.close()
            print(f"PREVIEW http://127.0.0.1:{inspector.server_port}/?token={inspector.token}", flush=True)
            print(f"FIXTURE http://127.0.0.1:{origin.server_port}/fixture", flush=True)
            input("Enter to stop and remove the temporary fixture: ")
        finally:
            inspector.manager.close()
            for server in servers:
                server.shutdown()
                server.server_close()
            for worker in workers:
                worker.join(timeout=3)


if __name__ == "__main__":
    main()

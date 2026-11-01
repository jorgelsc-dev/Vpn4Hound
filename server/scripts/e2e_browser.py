"""Real local-server browser tunnel test; run in disposable user/network namespaces.

unshare -rnm .venv/bin/python scripts/e2e_browser.py
Never touches the operator's network namespace or production server/configuration.

--electron is a historical monolithic-client check, not part of server tests/.
Its optional fixture lives in the sibling Vpn4hound/desktop (override with
VPN4HOUND_ELECTRON_DIR); a client that only imports peer/CA is not covered by it.
"""
import http.server
import json
import os
from pathlib import Path
import selectors
import socket
import struct
import subprocess
import sys
import tempfile
import threading
import time

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from vpn4hound.tunnel import config, tun
from vpn4hound.web.proxy import read_exact


def wait_for(check, message, timeout=12):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        if check():
            return
        time.sleep(0.05)
    raise AssertionError(message)


def status_record(child):
    selector = selectors.DefaultSelector()
    selector.register(child.stdout, selectors.EVENT_READ)
    deadline = time.monotonic() + 15
    while time.monotonic() < deadline:
        if child.poll() is not None:
            raise AssertionError("client exited: " + child.stderr.read().decode())
        if selector.select(0.2):
            line = child.stdout.readline().decode()
            if line.startswith("VPN4HOUND_CLIENT_STATE "):
                record = json.loads(line.split(" ", 1)[1])
                if record["status"] == "connected":
                    return record
    raise AssertionError("no real VPN handshake received")


def stop(child):
    if child is None:
        return
    if child.poll() is None:
        child.stdin.close()
        try:
            child.wait(8)
        except subprocess.TimeoutExpired:
            child.terminate()
            child.wait(5)


def main():
    electron_dir = Path(os.environ.get("VPN4HOUND_ELECTRON_DIR", str(
        Path(__file__).resolve().parents[2] / "Vpn4hound" / "desktop"
    )))
    if "--electron" in sys.argv:
        for relative in ("node_modules/.bin/electron", "tests/browser-tunnel.cjs"):
            if not (electron_dir / relative).is_file():
                raise SystemExit("La prueba histórica --electron necesita el cliente monolítico en "
                                 f"{electron_dir}. Ejecuta sin --electron para probar solo el servidor/túnel.")
    assert os.geteuid() == 0, "Run using unshare -rnm, not in the real desktop network"
    assert os.readlink("/proc/self/ns/net") != os.readlink("/proc/1/ns/net"), "A disposable network namespace is required"
    assert os.readlink("/proc/self/ns/mnt") != os.readlink("/proc/1/ns/mnt"), "A disposable mount namespace is required"
    subprocess.run(["mount", "-t", "tmpfs", "tmpfs", "/run"], check=True)
    tun.sh("ip", "link", "set", "lo", "up")
    tun.sh("ip", "link", "add", "browsertest0", "type", "dummy")
    tun.sh("ip", "addr", "add", "198.18.0.1/24", "dev", "browsertest0")
    tun.sh("ip", "link", "set", "browsertest0", "up")
    tun.sh("ip", "route", "add", "default", "dev", "browsertest0")

    class Handler(http.server.BaseHTTPRequestHandler):
        def do_GET(self):
            data = b"<title>Real VPN page</title>browser traffic crossed the real VPN"
            self.send_response(200)
            self.send_header("Content-Length", str(len(data)))
            self.end_headers()
            self.wfile.write(data)
        def log_message(self, *_args):
            pass

    httpd = http.server.ThreadingHTTPServer(("198.18.0.1", 0), Handler)
    threading.Thread(target=httpd.serve_forever, daemon=True).start()
    dns = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    dns.bind(("198.18.0.1", 53))

    def dns_fixture():
        while True:
            try:
                query, addr = dns.recvfrom(4096)
                answer = query[:2] + b"\x81\x80\x00\x01\x00\x01\x00\x00\x00\x00" + query[12:]
                answer += b"\xc0\x0c\x00\x01\x00\x01\x00\x00\x00\x3c\x00\x04" + socket.inet_aton("198.18.0.1")
                dns.sendto(answer, addr)
            except OSError:
                return
    threading.Thread(target=dns_fixture, daemon=True).start()
    server = client = None
    with tempfile.TemporaryDirectory(prefix="vpn4hound-browser-e2e-") as directory:
        os.environ["VPN4HOUND_HOME"] = directory
        os.environ["VPN4HOUND_RUN"] = str(Path(directory) / "run")
        with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as probe:
            probe.bind(("127.0.0.1", 0))
            port = probe.getsockname()[1]
        config.init_server(listen=f"127.0.0.1:{port}")
        peer = config.add_peer("browser", f"127.0.0.1:{port}")
        peer["dns"] = ["198.18.0.1"]
        peer_file = Path(directory) / "browser.json"
        config._write(peer_file, peer)
        env = {key: value for key, value in os.environ.items() if key not in ("SNIFF4HOUND_INVOKING_UID", "SNIFF4HOUND_INVOKING_GID", "SUDO_UID", "VPN4HOUND_UID")}
        env["SNIFF4HOUND_DESKTOP"] = "1"
        def launch(args):
            return subprocess.Popen([str(Path(sys.executable).with_name("Vpn4HoundServer")), *args], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=env)
        client_binary = os.environ.get("VPN4HOUND_CLIENT", str(Path(__file__).resolve().parents[2] / "Vpn4houndCli/.venv/bin/Vpn4HoundCli"))
        def launch_client():
            return subprocess.Popen([client_binary, str(peer_file), "--socks"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=env)
        try:
            server = launch(["up"])
            status_file = Path(env["VPN4HOUND_RUN"]) / "status.json"
            wait_for(status_file.exists, "test VPN server did not become ready")
            before = tun.sh("ip", "-4", "route", "show")
            client = launch_client()
            record = status_record(client)
            assert record["isolated"]
            assert tun.sh("ip", "-4", "route", "show") == before, "browser client changed host routes"
            with socket.create_connection(("127.0.0.1", record["proxyPort"]), timeout=10) as request:
                request.settimeout(10)
                request.sendall(b"\x05\x01\x00")
                assert read_exact(request, 2) == b"\x05\x00"
                host = b"browser.test"
                request.sendall(b"\x05\x01\x00\x03" + bytes([len(host)]) + host + struct.pack("!H", httpd.server_port))
                assert read_exact(request, 10)[1] == 0, "SOCKS connection through VPN failed"
                request.sendall(b"GET / HTTP/1.1\r\nHost: browser.test\r\nConnection: close\r\n\r\n")
                response = b""
                while chunk := request.recv(4096):
                    response += chunk
                assert b"browser traffic crossed the real VPN" in response
            print("PASS same-PC endpoint: real handshake + SOCKS5 + DNS + HTTP through encrypted TUN")
            config.add_peer("hot-added", f"127.0.0.1:{port}")
            wait_for(lambda: len(json.loads(status_file.read_text())["peers"]) == 2, "running server did not hot-reload the new peer")
            print("PASS running server hot-loaded a new peer without disconnecting the browser")
            if "--electron" in sys.argv:
                from vpn4hound.mitm.ca import CA
                ca = CA(Path(directory) / "ca")
                tls_server = http.server.ThreadingHTTPServer(("198.18.0.1", 0), Handler)
                tls_server.socket = ca.server_context("browser.test").wrap_socket(tls_server.socket, server_side=True)
                threading.Thread(target=tls_server.serve_forever, daemon=True).start()
                try:
                    subprocess.run([str(electron_dir / "node_modules/.bin/electron"), str(electron_dir / "tests/browser-tunnel.cjs"),
                                    str(record["proxyPort"]), f"http://browser.test:{httpd.server_port}/", f"https://browser.test:{tls_server.server_port}/",
                                    str(Path(directory) / "ca/ca.pem"), str(Path(directory) / "electron-profile"), "--no-sandbox", "--ozone-platform=x11"],
                                   env={k: v for k, v in os.environ.items() if k != "ELECTRON_RUN_AS_NODE"}, check=True, timeout=30)
                finally:
                    tls_server.shutdown()
                    tls_server.server_close()
            wait_for(lambda: json.loads(status_file.read_text())["peers"][0]["rx"] > 0, "server did not see decrypted browser traffic")
            assert tun.sh("ip", "-4", "route", "show") == before
            stop(client)
            assert tun.sh("ip", "-4", "route", "show") == before
            with socket.socket() as probe:
                probe.settimeout(1)
                assert probe.connect_ex(("127.0.0.1", record["proxyPort"])) != 0, "proxy listener leaked after disconnect"
            print("PASS host routes unchanged; closing lifetime pipe removes proxy and isolated namespace")
            stop(server)
            status_file.unlink(missing_ok=True)
            server = launch(["up"])
            wait_for(status_file.exists, "restarted fixture server did not become ready")
            client = launch_client()
            assert status_record(client)["isolated"]
            print("PASS fixture server restarted by its owner; independent client reconnected")
        finally:
            stop(client)
            stop(server)
            httpd.shutdown()
            httpd.server_close()
            dns.close()


if __name__ == "__main__":
    main()

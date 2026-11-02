"""Disposable, offline server/client separation test.

Run: unshare -Urnm .venv/bin/python scripts/e2e_server_isolation.py
Same host: unshare -Urnm .venv/bin/python scripts/e2e_server_isolation.py --same-host
Client first: add --same-host --client-first to exercise listener restarts.
Refuses the real host network/mount namespace. No production configuration,
services, routes, trust store or physical interface is used.
"""
import argparse
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
import os
from pathlib import Path
import selectors
import socket
import ssl
import sqlite3
import subprocess
import sys
import tempfile
import threading
import time

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))
from vpn4hound.mitm.ca import CA
from vpn4hound.tunnel import config
from vpn4hound.tunnel.network import namespace
from vpn4hound.web import keylog
from vpn4hound.web.capture import MitmFlows


def sh(*args):
    return subprocess.check_output(args, text=True, stderr=subprocess.STDOUT).strip()


def wait(check, message):
    deadline = time.monotonic() + 12
    while time.monotonic() < deadline:
        if check():
            return
        time.sleep(0.05)
    raise AssertionError(message)


def stop(process):
    if process is None or process.poll() is not None:
        return
    process.terminate()
    try:
        process.wait(15)
    except subprocess.TimeoutExpired:
        process.kill()  # Only this disposable test's child, never an existing PID.
        process.wait(3)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--same-host", action="store_true", help="run the full client beside the server in the disposable parent namespace")
    parser.add_argument("--client-first", action="store_true", help="start the same-host CLI before the server, reproducing a server restart with client routes still active")
    parser.add_argument("--mixed-clients", action="store_true", help="also connect a remote client while the same-host client routes are active")
    options = parser.parse_args()
    if options.client_first and not options.same_host:
        parser.error("--client-first requires --same-host")
    if options.mixed_clients and not options.same_host:
        parser.error("--mixed-clients requires --same-host")
    assert os.geteuid() == 0, "Use unshare -Urnm; do not use sudo on the host."
    for kind in ("net", "mnt", "user"):
        assert os.readlink(f"/proc/self/ns/{kind}") != os.readlink(f"/proc/1/ns/{kind}"), "Disposable user/network/mount namespaces are required."
    # Hide real named-network-namespace handles from every test child.
    sh("mount", "-t", "tmpfs", "tmpfs", "/run")
    sh("ip", "link", "set", "lo", "up")
    # The server must install working scoped rules, even on a firewall that
    # otherwise drops forwarding. This remains inside the disposable netns.
    sh("iptables", "-P", "FORWARD", "DROP")
    sh("ip", "netns", "add", "v4h-e2e-client")
    sh("ip", "netns", "add", "v4hs-eeee0001")
    sh("ip", "link", "add", "test-cli0", "type", "veth", "peer", "name", "test-cli1")
    sh("ip", "link", "set", "test-cli1", "netns", "v4h-e2e-client")
    sh("ip", "addr", "add", "192.0.2.1/30", "dev", "test-cli0")
    sh("ip", "link", "set", "test-cli0", "up")
    for args in (("link", "set", "lo", "up"), ("addr", "add", "192.0.2.2/30", "dev", "test-cli1"),
                 ("link", "set", "test-cli1", "up"), ("route", "add", "default", "via", "192.0.2.1")):
        sh("ip", "-n", "v4h-e2e-client", *args)
    sh("ip", "link", "add", "test-wan0", "type", "veth", "peer", "name", "test-wan1")
    sh("ip", "link", "set", "test-wan1", "netns", "v4hs-eeee0001")
    sh("ip", "addr", "add", "198.18.0.1/30", "dev", "test-wan0")
    sh("ip", "link", "set", "test-wan0", "up")
    sh("ip", "route", "add", "default", "via", "198.18.0.2")
    for args in (("link", "set", "lo", "up"), ("addr", "add", "198.18.0.2/30", "dev", "test-wan1"),
                 ("link", "set", "test-wan1", "up"), ("route", "add", "default", "via", "198.18.0.1")):
        sh("ip", "-n", "v4hs-eeee0001", *args)
    with tempfile.TemporaryDirectory(prefix="v4h-server-isolation-") as folder:
        directory = Path(folder)
        os.environ.update(VPN4HOUND_HOME=str(directory / "config"), VPN4HOUND_RUN=str(directory / "run"), VPN4HOUND_DATA=str(directory / "data"))
        # Only binaries used by server/client networking are on the child's
        # PATH. A host resolvectl/D-Bus service is intentionally unavailable.
        import shutil
        binaries = directory / "bin"
        binaries.mkdir()
        for name in ("ip", "iptables"):
            (binaries / name).symlink_to(shutil.which(name))
        env = {**os.environ, "PATH": str(binaries), "PYTHONUNBUFFERED": "1", "SNIFF4HOUND_DESKTOP": "0", "XDG_DATA_HOME": str(directory / "data"), "HOME": str(directory)}
        for key in ("SUDO_UID", "SUDO_GID", "SNIFF4HOUND_INVOKING_UID", "VPN4HOUND_UID"):
            env.pop(key, None)
        config.init_server(listen="192.0.2.1:51821")
        config.add_peer("fixture", "192.0.2.1:51821")
        # Server DNS: private zone answered locally, everything else forwarded to the disposable origin resolver.
        config._write(config.home() / "dns.json", {"enabled": True, "upstreams": ["198.18.0.2"], "timeout": 2})
        peer = config.peer_path("fixture")
        if options.mixed_clients:
            config.add_peer("remote", "192.0.2.1:51821")
        proxy_ca, origin_ca = CA(directory / "config/mitm"), CA(directory / "origin-ca", "Temporary origin CA")
        config._write(directory / "config/mitm.json", {"domains": [], "all_domains": True, "all_tcp": True, "bypass_domains": ["bypass.test"],
                                                       "port": 8443, "upstream_cafile": str(directory / "origin-ca/ca.pem")})
        class Origin(BaseHTTPRequestHandler):
            def do_GET(self):
                payload = bytes(range(256)) * 4096 if self.path == "/bulk" else b"disposable origin reached"
                self.send_response(200)
                self.send_header("Content-Length", str(len(payload)))
                self.end_headers()
                self.wfile.write(payload)
            def log_message(self, *_args):
                pass
        # Bound sockets retain the origin namespace after this thread returns
        # to the disposable parent, just like the server's isolated TUN FD.
        with namespace("v4hs-eeee0001"):
            httpd = ThreadingHTTPServer(("198.18.0.2", 0), Origin)
            tlsd = ThreadingHTTPServer(("198.18.0.2", 0), Origin)
            tlsd.socket = origin_ca.server_context("fixture.test").wrap_socket(tlsd.socket, server_side=True)
            dns = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
            dns.bind(("198.18.0.2", 53))
            udp_echo = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
            udp_echo.bind(("198.18.0.2", 0))
            quic = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)  # records every UDP/443 datagram that reaches the "Internet"
            quic.bind(("198.18.0.2", 443))
        def reply_dns():
            while True:
                try:
                    packet, address = dns.recvfrom(512)
                    # Synthetic DNS response; no external resolver or domain.
                    dns.sendto(packet[:2] + b"\x81\x80" + packet[4:], address)
                except OSError:
                    return
        threading.Thread(target=reply_dns, daemon=True).start()
        def echo_udp():
            while True:
                try:
                    packet, address = udp_echo.recvfrom(65535)
                    udp_echo.sendto(packet, address)
                except OSError:
                    return
        threading.Thread(target=echo_udp, daemon=True).start()
        quic_seen = []
        def record_quic():
            while True:
                try:
                    quic_seen.append(quic.recvfrom(512)[0])
                except OSError:
                    return
        threading.Thread(target=record_quic, daemon=True).start()
        for origin in (httpd, tlsd):
            threading.Thread(target=origin.serve_forever, daemon=True).start()
        listener = client = mitm = remote_client = None
        client_binary = Path(os.environ.get("VPN4HOUND_CLIENT", str(ROOT.parent / "Vpn4houndCli/.venv/bin/Vpn4HoundCli")))
        client_prefix = [] if options.same_host else ["ip", "netns", "exec", "v4h-e2e-client"]
        def launch_client():
            with (directory / "client.log").open("wb") as log:
                return subprocess.Popen([*client_prefix, str(client_binary), str(peer)], env=env,
                                        stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=log)
        status_path = directory / "run/status.json"
        default_before = sh("ip", "-j", "-4", "route", "show", "default")
        rules_before = sh("ip", "-j", "-4", "rule", "show")
        forwarding_before = Path("/proc/sys/net/ipv4/ip_forward").read_text()
        def status():
            try:
                return json.loads(status_path.read_text())
            except (OSError, ValueError):
                return {}
        try:
            if options.client_first:
                client = launch_client()
                wait(lambda: '51820' in sh("ip", "-j", "-4", "rule", "show") or client.poll() is not None, "CLI did not install routes")
                assert client.poll() is None
                assert "dev vpn4h1" in sh("ip", "-4", "route", "get", "1.1.1.1")
                rules_before = sh("ip", "-j", "-4", "rule", "show")
                print("SETUP client policy tunnel exists before the server; local route lookup points to vpn4h1", flush=True)
            with (directory / "server.log").open("wb") as log:
                listener = subprocess.Popen([sys.executable, "-m", "vpn4hound.cli", "up"], env=env, stdout=log, stderr=log)
            wait(lambda: status().get("network_namespace") or listener.poll() is not None, "listener did not become ready")
            if listener.poll() is not None:
                raise AssertionError("Fixture server failed: " + (directory / "server.log").read_text())
            server_ns = status()["network_namespace"]
            assert status()["network"]["wan"] == "test-wan0", "Server NAT must use main-table uplink, never client TUN"
            assert sh("ip", "-j", "-4", "route", "show", "default") == default_before
            assert sh("ip", "-j", "-4", "rule", "show") == rules_before
            assert not any(row["ifname"] == "vpn4h0" for row in json.loads(sh("ip", "-j", "link", "show")))
            assert "vpn4h0" in sh("ip", "-n", server_ns, "-j", "link", "show")
            print("PASS server listens on parent UDP; TUN is private; parent default route/rules unchanged", flush=True)
            if client is None:
                client = launch_client()
            selector = selectors.DefaultSelector()
            selector.register(client.stdout, selectors.EVENT_READ)
            connected = False
            deadline = time.monotonic() + 12
            while time.monotonic() < deadline and client.poll() is None:
                if selector.select(0.1):
                    line = client.stdout.readline().decode()
                    if line.startswith("VPN4HOUND_CLIENT_STATE ") and json.loads(line.split(" ", 1)[1])["status"] == "connected":
                        connected = True
                        break
            selector.close()
            if not connected:
                raise AssertionError("Fixture client failed: " + (directory / "client.log").read_text())
            capture_status = directory / "run/capture-status.json"
            def capture_ready():
                try:
                    return json.loads(capture_status.read_text()).get("running", False)
                except (OSError, ValueError):
                    return False
            # Packet sockets cannot replay bytes sent before capture startup.
            # Wait for real readiness, rather than relying on mirror IPv6
            # background noise to make an empty capture test appear to pass.
            wait(capture_ready, "Capture did not become ready")
            if options.mixed_clients:
                with (directory / "remote-client.log").open("wb") as output:
                    remote_client = subprocess.Popen(["ip", "netns", "exec", "v4h-e2e-client", str(client_binary), str(config.peer_path("remote"))],
                                                     env=env, stdin=subprocess.PIPE, stdout=output, stderr=output)
                wait(lambda: any(p.get("name") == "remote" and p.get("last_handshake") for p in status().get("peers", [])), "Remote peer handshake did not reach the server")
                remote_query = "import http.client; c=http.client.HTTPConnection('198.18.0.2'," + str(httpd.server_port) + ",timeout=5); c.request('GET','/'); assert c.getresponse().read()==b'disposable origin reached'"
                subprocess.run(["ip", "netns", "exec", "v4h-e2e-client", sys.executable, "-c", remote_query], env=env, check=True, timeout=10)
                print("PASS remote peer transport works while another CLI is connected on the server host", flush=True)
            client_rules = json.loads(sh(*client_prefix, "ip", "-j", "-4", "rule", "show"))
            assert any(str(rule.get("table")) == "51820" and rule.get("iif") == "lo" for rule in client_rules)
            ipv6_rules = json.loads(sh(*client_prefix, "ip", "-j", "-6", "rule", "show"))
            assert any(rule.get("action") == "prohibit" and rule.get("iif") == "lo" for rule in ipv6_rules)
            # Route selection must send local applications into the client
            # even for directly connected LAN destinations, but the server's
            # forwarded egress must still use the original WAN.
            local_route = sh(*client_prefix, "ip", "-4", "route", "get", "198.18.0.2")
            assert "dev vpn4h1" in local_route and "table 51820" in local_route
            if options.same_host:
                suffix = server_ns.removeprefix("v4hs-")
                host_veth, peer_veth = "v4hh" + suffix, "v4hp" + suffix
                addresses = json.loads(sh("ip", "-n", server_ns, "-j", "-4", "addr", "show", "dev", peer_veth))
                transit_ip = addresses[0]["addr_info"][0]["local"]
                forwarded = sh("ip", "-4", "route", "get", "198.18.0.2", "from", transit_ip, "iif", host_veth)
                assert "dev test-wan0" in forwarded and "51820" not in forwarded
            query = "import http.client; c=http.client.HTTPConnection('198.18.0.2'," + str(httpd.server_port) + ",timeout=5); c.request('GET','/'); assert c.getresponse().read()==b'disposable origin reached'"
            subprocess.run([*client_prefix, sys.executable, "-c", query], env=env, check=True, timeout=10)
            dns_query = ("import socket; s=socket.socket(socket.AF_INET,socket.SOCK_DGRAM); s.settimeout(5); "
                         "q=b'\\x12\\x34\\x01\\x00'+bytes(8); s.sendto(q,('198.18.0.2',53)); "
                         "assert s.recv(512)==q[:2]+b'\\x81\\x80'+q[4:]; s.close()")
            subprocess.run([*client_prefix, sys.executable, "-c", dns_query], env=env, check=True, timeout=10)
            wait(lambda: status().get("peers", [{}])[0].get("tx", 0) > 0, "server did not forward client traffic")
            wait(lambda: status().get("traffic", {}).get("dnsReplies", 0) > 0, "server did not count the DNS return path")
            assert status()["traffic"]["dnsQueries"] >= 1 and status()["traffic"]["tcpSynAck"] >= 1
            print("PASS DNS query/reply and TCP SYN/SYN-ACK cross the tunnel; NAT uses the physical test uplink", flush=True)
            server_dns = ("import socket,struct; s=socket.socket(socket.AF_INET,socket.SOCK_DGRAM); s.settimeout(5)\n"
                          "def ask(name):\n"
                          "    q=b'\\x55\\x66\\x01\\x00\\x00\\x01'+bytes(6)+b''.join(bytes([len(l)])+l.encode() for l in name.split('.'))+b'\\x00\\x00\\x01\\x00\\x01'\n"
                          "    s.sendto(q,('" + config.load()["server_ip"] + "',53)); return s.recv(512)\n"
                          "r=ask('fixture.vpn4hound.internal'); assert r[:2]==b'\\x55\\x66' and r[3]&15==0 and socket.inet_aton('" + config.load()["peers"][0]["ip"] + "') in r, r\n"
                          "r=ask('ghost.vpn4hound.internal'); assert r[3]&15==3, r\n"
                          "r=ask('fixture.test'); assert r[:2]==b'\\x55\\x66' and r[3]&15==0, r\n")
            subprocess.run([*client_prefix, sys.executable, "-c", server_dns], env=env, check=True, timeout=15)
            wait(lambda: status().get("dns", {}).get("upstream", 0) >= 1, "server DNS did not forward to its upstream")
            assert status()["dns"]["local"] >= 1 and status()["dns"]["nxdomain"] >= 1
            print("PASS server DNS answers the private zone in its namespace and forwards other names upstream", flush=True)
            udp_query = ("import socket; s=socket.socket(socket.AF_INET,socket.SOCK_DGRAM); s.settimeout(5); "
                         "s.connect(('198.18.0.2'," + str(udp_echo.getsockname()[1]) + ")); "
                         "payload=bytes(range(256))*192; s.send(payload); assert s.recv(65535)==payload; s.close()")
            subprocess.run([*client_prefix, sys.executable, "-c", udp_query], env=env, check=True, timeout=10)
            # Raw ICMP does not depend on the host's ping_group_range policy.
            icmp_query = ("import socket,struct; s=socket.socket(socket.AF_INET,socket.SOCK_RAW,socket.IPPROTO_ICMP); s.settimeout(5); "
                          "payload=b'vpn-isolated-icmp'*64; p=b'\\x08\\x00'+bytes(6)+payload; "
                          "n=sum(struct.unpack('!'+str(len(p)//2)+'H',p)); n=(n&65535)+(n>>16); n=(n&65535)+(n>>16); "
                          "p=p[:2]+((~n)&65535).to_bytes(2,'big')+p[4:]; s.sendto(p,('198.18.0.2',0)); "
                          "r=s.recv(4096); reply=r[(r[0]&15)*4:]; assert reply[0]==0 and reply[8:]==payload; s.close()")
            subprocess.run([*client_prefix, sys.executable, "-c", icmp_query], env=env, check=True, timeout=10)
            print("PASS arbitrary UDP port with 48-KiB fragmented payload and ICMP cross the full tunnel in both directions", flush=True)
            def captured():
                try:
                    row = json.loads(capture_status.read_text())
                    if not row.get("running") or row.get("packetsSeen", 0) < 1:
                        return False
                    assert row["pipeline"]["persist_mode"] == "all"
                    with sqlite3.connect(Path(row["database"]).resolve().as_uri() + "?mode=ro", uri=True) as db:
                        return db.execute("SELECT COUNT(*) FROM packets").fetchone()[0] > 0
                except (OSError, ValueError, sqlite3.Error):
                    return False
            wait(captured, "Capture did not auto-start/persist ordinary VPN packets: " + (directory / "server.log").read_text()[-2500:])
            assert status()["traffic"]["mirrorWritten"] > 0
            print("PASS capture auto-starts without legacy frontend or sudo UID; mirror packets reach SQLite", flush=True)
            if not options.same_host:
                assert sh("ip", "-j", "-4", "rule", "show") == rules_before
            print("PASS " + ("same-host" if options.same_host else "remote") + " CLI installs local-only full-tunnel rules; authenticated traffic crosses isolated server and both NAT gateways", flush=True)
            with (directory / "mitm.log").open("wb") as log:
                mitm = subprocess.Popen([sys.executable, "-m", "vpn4hound.cli", "mitm", "run"], env=env, stdout=log, stderr=log)
            wait(lambda: "vpn4hound-mitm" in sh("ip", "netns", "exec", server_ns, "iptables", "-t", "nat", "-S") or mitm.poll() is not None,
                 "MITM did not become ready")
            if mitm.poll() is not None:
                raise AssertionError("Fixture MITM failed: " + (directory / "mitm.log").read_text())
            assert "vpn4hound-mitm" not in sh("iptables", "-t", "nat", "-S")
            tls_query = ("import socket,ssl; ctx=ssl.create_default_context(cafile=" + repr(str(directory / "config/mitm/ca.pem")) + "); "
                         "s=ctx.wrap_socket(socket.create_connection(('198.18.0.2'," + str(tlsd.server_port) + "),timeout=5),server_hostname='fixture.test'); "
                         "s.sendall(b'GET / HTTP/1.1\\r\\nHost: fixture.test\\r\\nConnection: close\\r\\n\\r\\n'); "
                         "response=s.makefile('rb').read(); assert b'disposable origin reached' in response; s.close()")
            subprocess.run([*client_prefix, sys.executable, "-c", tls_query], env=env, check=True, timeout=10)
            # The IP is used for socket routing, while upstream verification
            # must use the fixture's DNS SAN, so use the raw TLS helper below.
            bulk_query = ("import socket,ssl,http.client; ctx=ssl.create_default_context(cafile=" + repr(str(directory / "config/mitm/ca.pem")) + "); "
                          "s=ctx.wrap_socket(socket.create_connection(('198.18.0.2'," + str(tlsd.server_port) + "),timeout=8),server_hostname='fixture.test'); "
                          "s.sendall(b'GET /bulk HTTP/1.1\\r\\nHost: fixture.test\\r\\nConnection: close\\r\\n\\r\\n'); "
                          "r=http.client.HTTPResponse(s); r.begin(); assert r.status==200; assert r.read()==bytes(range(256))*4096; s.close()")
            subprocess.run([*client_prefix, sys.executable, "-c", bulk_query], env=env, check=True, timeout=15)
            print("PASS 1-MiB HTTPS response survives the VPN and verified transparent TLS inspection byte-for-byte", flush=True)
            # all_domains is on, yet a never-decrypt name is relayed untouched: its chain validates against the ORIGIN CA, not the proxy CA.
            never = ("import socket,ssl; ctx=ssl.create_default_context(cafile=" + repr(str(directory / "origin-ca/ca.pem")) + "); ctx.check_hostname=False; "
                     "s=ctx.wrap_socket(socket.create_connection(('198.18.0.2'," + str(tlsd.server_port) + "),timeout=5),server_hostname='bypass.test'); "
                     "s.sendall(b'GET / HTTP/1.1\\r\\nHost: bypass.test\\r\\nConnection: close\\r\\n\\r\\n'); "
                     "assert b'disposable origin reached' in s.makefile('rb').read(); s.close()")
            subprocess.run([*client_prefix, sys.executable, "-c", never], env=env, check=True, timeout=10)
            skipped = MitmFlows(directory / "data/mitm.db")
            wait(lambda: any(row.get("sni") == "bypass.test" for row in skipped.read()["rows"]), "The never-decrypt connection was not recorded")
            assert next(row for row in skipped.read()["rows"] if row.get("sni") == "bypass.test")["mode"] == "TLS encrypted passthrough (never-decrypt list)"
            print("PASS never-decrypt names stay encrypted passthrough even with all domains in scope", flush=True)
            # --- Opening encrypted traffic -------------------------------------------------------------------
            probe = ("import socket; s=socket.socket(socket.AF_INET, socket.SOCK_DGRAM); s.settimeout(4); s.connect(('198.18.0.2', 443)); s.send(b'quic-probe')\n"
                     "try:\n    s.recv(16)\nexcept ConnectionRefusedError:\n    raise SystemExit(7)\nexcept TimeoutError:\n    pass")
            run_probe = lambda: subprocess.run([*client_prefix, sys.executable, "-c", probe], env=env, timeout=10).returncode
            assert run_probe() == 0
            wait(lambda: len(quic_seen) == 1, "UDP/443 should reach the destination while block_quic is off")
            stop(mitm)
            assert "vpn4hound-mitm" not in sh("ip", "netns", "exec", server_ns, "iptables", "-S") + sh("ip", "netns", "exec", server_ns, "iptables", "-t", "nat", "-S")
            # Domains outside the scope stay encrypted passthrough; their bytes are retained for a key log, and QUIC/DoT are rejected.
            config._write(directory / "config/mitm.json", {"domains": ["other.test"], "all_domains": False, "all_tcp": True, "port": 8443, "retain_bodies": True,
                                                           "body_limit": 262144, "block_quic": True, "upstream_cafile": str(directory / "origin-ca/ca.pem")})
            with (directory / "mitm.log").open("wb") as log:
                mitm = subprocess.Popen([sys.executable, "-m", "vpn4hound.cli", "mitm", "run"], env=env, stdout=log, stderr=log)
            wait(lambda: "--dport 853" in sh("ip", "netns", "exec", server_ns, "iptables", "-S", "FORWARD") or mitm.poll() is not None, "MITM with block_quic did not become ready")
            if mitm.poll() is not None:
                raise AssertionError("Fixture MITM failed: " + (directory / "mitm.log").read_text())
            forward = sh("ip", "netns", "exec", server_ns, "iptables", "-S", "FORWARD")
            assert "-p udp" in forward and "--dport 443" in forward and "REJECT" in forward and "vpn4hound-mitm" in forward
            assert "vpn4hound-mitm" not in sh("iptables", "-S")
            assert run_probe() == 7 and len(quic_seen) == 1, "UDP/443 must be rejected inside the server namespace"
            print("PASS block_quic rejects UDP/443 and DoT only inside the server namespace; it is off by default", flush=True)
            keys = directory / "client-keys.log"
            pinned = ("import socket,ssl; ctx=ssl.create_default_context(cafile=" + repr(str(directory / "origin-ca/ca.pem")) + "); ctx.keylog_filename=" + repr(str(keys)) + "; "
                      "s=ctx.wrap_socket(socket.create_connection(('198.18.0.2'," + str(tlsd.server_port) + "),timeout=5),server_hostname='fixture.test'); "
                      "s.sendall(b'GET /secret HTTP/1.1\\r\\nHost: fixture.test\\r\\nConnection: close\\r\\n\\r\\n'); "
                      "response=s.makefile('rb').read(); assert b'disposable origin reached' in response; s.close()")
            subprocess.run([*client_prefix, sys.executable, "-c", pinned], env=env, check=True, timeout=10)  # validates the REAL origin certificate
            flows = MitmFlows(directory / "data/mitm.db")
            def passthrough():
                return next((row["id"] for row in flows.read()["rows"] if "passthrough" in row.get("mode", "") and row["url"].endswith(f":{tlsd.server_port}")), None)
            wait(lambda: passthrough() is not None, "The relay did not record the passthrough flow")
            opened = keylog.decrypt_flow(flows.read(passthrough()), keylog.parse(keys.read_text()))
            assert opened.get("exchanges") and opened["exchanges"][0]["status"] == 200 and opened["exchanges"][0]["url"].endswith("/secret"), opened
            assert "disposable origin reached" in opened["exchanges"][0]["responseBody"]["text"]
            assert "disposable origin reached" not in flows.read(passthrough())["responseBody"]["text"]  # what the relay stored is ciphertext
            assert flows.read(passthrough())["sni"] == "fixture.test"  # encrypted rows still say who they are for
            print("PASS a pinned-style client's passthrough flow is retained as ciphertext and opened offline with its own key log", flush=True)
            # Once the same-host CLI exits, host applications must immediately
            # reach the original TLS origin while MITM remains running.
            if options.same_host:
                stop(client)
                if options.client_first:
                    rules_before = sh("ip", "-j", "-4", "rule", "show")
                    assert "51820" not in rules_before
                else:
                    assert sh("ip", "-j", "-4", "rule", "show") == rules_before
            with ssl.create_default_context(cadata=origin_ca.pem.decode()).wrap_socket(socket.create_connection(("198.18.0.2", tlsd.server_port), timeout=5), server_hostname="fixture.test") as direct:
                direct.sendall(b"GET / HTTP/1.1\r\nHost: fixture.test\r\nConnection: close\r\n\r\n")
                assert b"disposable origin reached" in direct.makefile("rb").read()
            print("PASS MITM touches peer traffic only; direct parent TLS still validates the origin certificate", flush=True)
            stop(mitm)
            assert "vpn4hound-mitm" not in sh("ip", "netns", "exec", server_ns, "iptables", "-S") + sh("ip", "netns", "exec", server_ns, "iptables", "-t", "nat", "-S")
            stop(remote_client)
            stop(client)
            stop(listener)
            assert sh("ip", "-j", "-4", "route", "show", "default") == default_before
            assert sh("ip", "-j", "-4", "rule", "show") == rules_before
            assert Path("/proc/sys/net/ipv4/ip_forward").read_text() == forwarding_before
            assert not Path("/run/netns", server_ns).exists()
            assert "vpn4hound" not in sh("iptables", "-S") + sh("iptables", "-t", "nat", "-S")
            print("PASS isolated backend and owned rules removed; parent routing/forwarding restored", flush=True)
        finally:
            dns.close()
            udp_echo.close()
            quic.close()
            for process in (mitm, remote_client, client, listener):
                stop(process)
            for origin in (httpd, tlsd):
                origin.shutdown()
                origin.server_close()


if __name__ == "__main__":
    main()

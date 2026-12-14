"""Validated web management. Only processes launched by this panel are stopped."""
import ipaddress
import json
import os
from pathlib import Path
import re
import sqlite3
import ssl
import subprocess
import sys
import threading
import time

from ..tunnel import config
from ..mitm.proxy import DEFAULT_BYPASS
from ..tunnel.endpoint import endpoint_suggestion
from .proxy import Connector
from ..diagnostics import emit
from .. import updates


class Manager:
    def __init__(self, inspector, spawn=None):
        self.inspector = inspector
        self.spawn = spawn or subprocess.Popen
        self.children = {}
        self.lock = threading.RLock()
        self.update_lock = threading.Lock()
        self.update_cache = None  # (checked_at, result)
        self.update_job = {"state": "idle"}

    def _server(self):
        try:
            return config.load()
        except FileNotFoundError:
            return None

    def _mitm(self):
        path = config.home() / "mitm.json"
        return json.loads(path.read_text()) if path.exists() else {"domains": [], "port": 8443, "all_domains": False}

    def _external_status(self):
        try:
            status = json.loads((Path(os.environ.get("VPN4HOUND_RUN", "/run/vpn4hound")) / "status.json").read_text())
            return status if time.time() - status["updated"] < 15 else None
        except (OSError, ValueError, KeyError, TypeError):
            return None

    def services(self):
        result = {}
        for name in ("vpn", "mitm"):
            child = self.children.get(name)
            alive = child is not None and child.poll() is None
            result[name] = {"running": alive, "owned": child is not None, "pid": child.pid if alive else None,
                            "exitCode": child.poll() if child else None}
        external = self._external_status()
        previous = self.children.get("vpn")
        if external and previous and external.get("pid") == previous.pid and not result["vpn"]["running"]:
            external = None
        result["vpn"]["external"] = bool(external and not result["vpn"]["running"])
        rows = external.get("peers", []) if external else []
        result["vpn"]["role"] = "server"
        result["vpn"]["networkNamespace"] = external.get("network_namespace") if external else None
        result["vpn"]["hostRouting"] = "default route, policy rules and DNS unchanged; private gateway link only"
        result["vpn"]["peers"] = [{key: peer.get(key) for key in ("name", "ip", "endpoint", "last_handshake", "rx", "tx", "online")}
                                   for peer in rows if isinstance(peer, dict)] if isinstance(rows, list) else []
        return result

    def peers(self):
        server = self._server()
        if server is None:
            return []
        result = []
        for peer in server["peers"]:
            name = config.validate_peer_name(peer["name"])
            client = config.load_client(config.peer_path(name))
            result.append({"name": name, "ip": peer["ip"], "endpoint": client["server"],
                           "dns": client.get("dns", server.get("client_dns", [])), "full_tunnel": True})
        return result

    def snapshot(self):
        with self.lock:
            server = self._server()
            public = {key: server[key] for key in ("listen", "subnet", "server_ip", "iface", "mirror", "mtu", "public_key") if server and key in server}
            public["client_dns"] = server.get("client_dns", []) if server else []
            mitm = self._mitm()
            web_path = config.home() / "web.json"
            saved = json.loads(web_path.read_text()) if web_path.exists() else {}
            return {"initialized": server is not None, "server": public, "peers": self.peers(), "services": self.services(),
                    "endpointHint": endpoint_suggestion(server or {}),
                    "mitm": {key: mitm.get(key, default) for key, default in (("domains", []), ("port", 8443), ("all_domains", False), ("upstream_cafile", ""), ("all_tcp", True), ("retain_bodies", False), ("body_limit", 65536), ("record_limit", 200), ("db_quota_mb", 1024), ("block_quic", False), ("bypass_domains", list(DEFAULT_BYPASS)))},
                    "web": {**self.inspector.state, "packetsDb": str(self.inspector.packets.path),
                            "nextPort": saved.get("port", self.inspector.server_port),
                            "nextProxyPort": saved.get("proxy_port", self.inspector.proxy.server_port)},
                    "capabilities": {"ipv4FullTunnel": True, "ipv6Transport": True, "clientRepository": "Vpn4houndCli",
                                     "postQuantumHandshake": "X25519+ML-KEM-768"}}

    def initialize(self, data):
        if data.keys() - {"listen", "subnet", "subnet6"}:
            raise ValueError("Only listen, subnet and subnet6 are accepted during initialization.")
        with self.lock:
            config.init_server(data.get("listen", "0.0.0.0:51821"), data.get("subnet", "10.77.0.0/24"), subnet6=data.get("subnet6") or None)
        return {"ok": True}

    def inspection(self):
        """Small traffic-view state; no peer exports, route commands or bodies."""
        from ..diagnostics import session_coverage
        saved = self._mitm()
        proxy = self.inspector.proxy
        return {"transparent": {"allDomains": bool(saved.get("all_domains")), "domainCount": len(saved.get("domains", [])),
                    "retainBodies": bool(saved.get("retain_bodies")), "bodyLimit": saved.get("body_limit", 65536),
                    "managedRunning": self.services()["mitm"]["running"]},
                "proxy": {"allDomains": proxy.all_domains, "domainCount": len(proxy.domains), "retainBodies": True,
                          "bodyLimit": proxy.body_limit},
                "coverage": session_coverage(self.inspector.mitm_flows)}

    def rotate_ca(self, data):
        if data.keys() - {"step", "confirm"} or data.get("confirm") != "rotate":
            raise ValueError('Confirm CA rotation with {"step": "prepare|activate|retire", "confirm": "rotate"}.')
        from ..mitm.ca import rotate
        with self.lock:
            inventory = rotate(self.inspector.ca.dir, data.get("step", ""))
        return {"ok": True, "inventory": inventory, "message": "Restart MITM and this panel to use the change."}

    def add_peer(self, data):
        if data.keys() - {"name", "endpoint"}:
            raise ValueError("Only name and endpoint are accepted. Client profiles always use full tunnel.")
        with self.lock:
            config.add_peer(data.get("name", ""), config.validate_endpoint(data.get("endpoint", "")))
        return {"ok": True}

    def edit_peer(self, name, data):
        if data.keys() - {"endpoint", "dns"}:
            raise ValueError("Only endpoint and dns may be changed; keys are preserved.")
        with self.lock:
            client = json.loads(config.export_peer(name))
            if "endpoint" in data:
                client["server"] = config.validate_endpoint(data["endpoint"])
            if "dns" in data:
                client["dns"] = self._dns(data["dns"])
            client["full_tunnel"] = True
            config._write(config.peer_path(name), client)
        return {"ok": True}

    def remove_peer(self, name, data):
        if data.get("confirm") != name:
            raise ValueError("Confirm deletion with the exact peer name.")
        with self.lock:
            config.export_peer(name)
            config.remove_peer(name)
        return {"ok": True}

    @staticmethod
    def _dns(value):
        if not isinstance(value, list) or len(value) > 4:
            raise ValueError("DNS must be a list of up to four IPv4 addresses.")
        addresses = [str(ipaddress.IPv4Address(item)) for item in value]
        if any(ipaddress.IPv4Address(item).is_loopback or ipaddress.IPv4Address(item).is_unspecified for item in addresses):
            raise ValueError("DNS addresses must be reachable through the tunnel.")
        return addresses

    def server_settings(self, data):
        allowed = {"listen", "subnet", "iface", "mirror", "mtu", "client_dns"}
        if data.keys() - allowed:
            raise ValueError("Unsupported server setting; private keys cannot be set or exported.")
        with self.lock:
            server = config.load()
            if self.services()["vpn"]["running"] or self.services()["vpn"]["external"]:
                raise ValueError("Stop the VPN before changing server settings.")
            updated = {**server, **data}
            config.validate_endpoint(updated["listen"], allow_unspecified=True)
            network = ipaddress.IPv4Network(updated["subnet"])
            if network.num_addresses < 4:
                raise ValueError("Subnet is too small.")
            if str(network) != server["subnet"] and server["peers"]:
                raise ValueError("Remove existing peers before changing the subnet.")
            for field in ("iface", "mirror"):
                if not isinstance(updated[field], str) or not re.fullmatch(r"[a-zA-Z0-9_-][a-zA-Z0-9_.-]{0,14}", updated[field]):
                    raise ValueError("Invalid interface name.")
            if updated["iface"] == updated["mirror"]:
                raise ValueError("Tunnel and mirror interfaces must differ.")
            if type(updated["mtu"]) is not int or not 576 <= updated["mtu"] <= 9000:
                raise ValueError("MTU must be an integer between 576 and 9000.")
            updated["client_dns"] = self._dns(updated.get("client_dns", []))
            updated["server_ip"] = str(network[1])
            config._write(config.home() / "server.json", updated)
        return {"ok": True, "message": "Server settings saved. MTU and DNS defaults apply to new peers. Edit existing peer DNS under Endpoints & peers."}

    def mitm_settings(self, data):
        if data.keys() - {"domains", "port", "all_domains", "upstream_cafile", "all_tcp", "retain_bodies", "body_limit", "record_limit", "block_quic", "bypass_domains", "db_quota_mb"}:
            raise ValueError("Unsupported MITM setting.")
        with self.lock:
            settings = {**self._mitm(), **data}
            if not isinstance(settings["domains"], list) or len(settings["domains"]) > 500:
                raise ValueError("Domains must be a list, up to 500 entries.")
            domains = []
            for domain in settings["domains"]:
                if not isinstance(domain, str) or not re.fullmatch(r"[a-zA-Z0-9](?:[a-zA-Z0-9.-]{0,251}[a-zA-Z0-9])?", domain):
                    raise ValueError("Use domain names without schemes, ports or wildcards.")
                domains.append(domain.lower())
            settings.setdefault("bypass_domains", list(DEFAULT_BYPASS))
            if not isinstance(settings["bypass_domains"], list) or len(settings["bypass_domains"]) > 200:
                raise ValueError("Never-decrypt domains must be a list, up to 200 entries.")
            bypass = []
            for domain in settings["bypass_domains"]:
                if not isinstance(domain, str) or not re.fullmatch(r"[a-zA-Z0-9](?:[a-zA-Z0-9.-]{0,251}[a-zA-Z0-9])?", domain):
                    raise ValueError("Use domain names without schemes, ports or wildcards.")
                bypass.append(domain.lower())
            if type(settings["port"]) is not int or not 1024 <= settings["port"] <= 65535:
                raise ValueError("MITM port must be between 1024 and 65535.")
            if type(settings["all_domains"]) is not bool or not isinstance(settings.get("upstream_cafile", ""), str):
                raise ValueError("Invalid MITM settings.")
            for key, default in (("all_tcp", True), ("retain_bodies", False), ("block_quic", False)):
                settings.setdefault(key, default)
                if type(settings[key]) is not bool:
                    raise ValueError("TCP scope, body retention and QUIC blocking must be booleans.")
            settings.setdefault("record_limit", 200)
            if type(settings["record_limit"]) is not int or not 200 <= settings["record_limit"] <= 5000:
                raise ValueError("Retained MITM records must be between 200 and 5000.")
            settings.setdefault("db_quota_mb", 1024)
            if type(settings["db_quota_mb"]) is not int or not 16 <= settings["db_quota_mb"] <= 102400:
                raise ValueError("MITM database quota must be between 16 and 102400 MiB.")
            settings.setdefault("body_limit", 65536)
            if type(settings["body_limit"]) is not int or not 1024 <= settings["body_limit"] <= 262144:
                raise ValueError("MITM body limit must be 1–256 KiB.")
            upstream = ssl.create_default_context(cafile=settings.get("upstream_cafile") or None)
            upstream.load_verify_locations(cadata=self.inspector.public_ca.decode("ascii"))
            upstream.set_alpn_protocols(["http/1.1"])
            settings["domains"], settings["bypass_domains"] = sorted(set(domains)), sorted(set(bypass))
            config._write(config.home() / "mitm.json", settings)
            self.inspector.proxy.domains = set(settings["domains"])
            self.inspector.proxy.all_domains = settings["all_domains"]
            self.inspector.proxy.upstream_ctx = upstream
            self.inspector.proxy.bypass = set(settings["bypass_domains"])
            self.inspector.mitm_requests.limit = self.inspector.mitm_flows.limit = settings["record_limit"]
            self.inspector.state.update(domains=settings["domains"], allDomains=settings["all_domains"])
        return {"ok": True, "message": "Proxy scope updated. Restart a running transparent MITM to apply these settings."}

    def web_settings(self, data):
        from .service import socks_address
        allowed = {"socks", "request_limit", "body_limit", "packets_db", "port", "proxy_port"}
        if data.keys() - allowed:
            raise ValueError("Unsupported inspector setting.")
        with self.lock:
            path = config.home() / "web.json"
            current = json.loads(path.read_text()) if path.exists() else {}
            updated = {"request_limit": self.inspector.state["requestLimit"], "body_limit": self.inspector.state["bodyLimit"],
                       "socks": self.inspector.state["socks"] or "", "packets_db": str(self.inspector.packets.path),
                       "port": self.inspector.server_port, "proxy_port": self.inspector.proxy.server_port, **current, **data}
            limit, body = updated["request_limit"], updated["body_limit"]
            if type(limit) is not int or not 10 <= limit <= 500 or type(body) is not int or not 1024 <= body <= 262144 or limit * body > 16777216:
                raise ValueError("Capture limits exceed the 16 MiB request/body capacity budget (10–500 requests, 1–256 KiB per body).")
            if not isinstance(updated["socks"], str) or not isinstance(updated["packets_db"], str):
                raise ValueError("SOCKS and datastore paths must be strings.")
            if not updated["packets_db"].strip():
                raise ValueError("Provide a packet SQLite file path.")
            address = socks_address(updated["socks"]) if updated["socks"] else None
            for key in ("port", "proxy_port"):
                if type(updated[key]) is not int or not 1024 <= updated[key] <= 65535:
                    raise ValueError("Web ports must be between 1024 and 65535.")
            if updated["port"] == updated["proxy_port"]:
                raise ValueError("Web and proxy ports must differ.")
            packet_path = Path(updated["packets_db"]).expanduser().absolute()
            updated["packets_db"] = str(packet_path)
            config._write(path, updated)
            self.inspector.captures.resize(limit)
            self.inspector.proxy.body_limit = body
            self.inspector.proxy.connector = Connector(socks=address)
            self.inspector.packets.path = packet_path
            self.inspector.state.update(bodyLimit=body, requestLimit=limit, socks=updated["socks"] or None,
                                        transport="external SOCKS" if address else "host network (routing unverified)")
        return {"ok": True, "message": "Capture, transport and datastore updated. Port changes apply on next launch."}

    def keylog(self, data):
        from . import keylog
        if data.keys() - {"text", "clear"}:
            raise ValueError("Unsupported key log action.")
        with self.lock:
            if data.get("clear"):
                keylog.clear()
                return {"ok": True, "message": "Key log removed from the server."}
            status = keylog.store(data.get("text"))
        return {"ok": True, "message": f"Key log stored: {status['secrets']} secrets for {status['connections']} connections.", **status}

    def service(self, name, action):
        if name not in {"vpn", "mitm"} or action not in {"start", "stop", "restart"}:
            raise ValueError("Unknown service action.")
        with self.lock:
            emit("web", "service.action", state=name, action=action)
            if action in {"stop", "restart"}:
                child = self.children.get(name)
                owned_running = child is not None and child.poll() is None
                if name == "vpn" and not owned_running:
                    if action == "stop":
                        return {"ok": True, "message": "No panel-owned server listener to stop. External processes are left untouched."}
                    if self.services()["vpn"]["external"]:
                        raise ValueError("This server listener is unmanaged. Restart it from its own terminal.")
                if name == "vpn":
                    # The inspector belongs to this server namespace. Stop
                    # only our own MITM before disposing/replacing its backend.
                    self.service("mitm", "stop")
                if child is not None and child.poll() is None:
                    child.terminate()
                    try:
                        child.wait(timeout=15)
                    except subprocess.TimeoutExpired:
                        raise ValueError("Service is still stopping; wait and retry. No unrelated process was stopped.") from None
                elif action == "stop":
                    return {"ok": True, "message": "No panel-owned service to stop. External processes are left untouched."}
            if action in {"start", "restart"}:
                child = self.children.get(name)
                if child is not None and child.poll() is None:
                    return {"ok": True, "message": "Already running."}
                config.load()
                status = self._external_status()
                if name == "mitm" and not (self.services()["vpn"]["running"] or self.services()["vpn"]["external"]):
                    raise ValueError("Start the server listener first. MITM runs only in its isolated network.")
                if name == "vpn" and status and (child is None or status.get("pid") != child.pid):
                    raise ValueError("A server listener appears active outside this panel. Stop it from its own terminal first.")
                command = [sys.executable, "-I", "-u", "-m", "vpn4hound.cli", "up" if name == "vpn" else "mitm"]  # -I: never import from the cwd as root
                if name == "mitm":
                    command.append("run")
                log_path = config.home() / "logs" / f"{name}.log"
                log_path.parent.mkdir(parents=True, exist_ok=True, mode=0o700)
                fd = os.open(log_path, os.O_WRONLY | os.O_APPEND | os.O_CREAT | os.O_NOFOLLOW, 0o600)
                with os.fdopen(fd, "ab") as output:
                    self.children[name] = self.spawn(command, stdin=subprocess.DEVNULL, stdout=output, stderr=subprocess.STDOUT,
                                                     env={**os.environ, "VPN4HOUND_HOME": str(config.home()), "SNIFF4HOUND_DESKTOP": "0", "PYTHONUNBUFFERED": "1"})
            message = "Service action applied."
            if name == "vpn" and action in {"start", "restart"}:
                message = "Server listener restarted. Start MITM again when the isolated backend is ready." if action == "restart" else "Server listener started; connect from Vpn4HoundCli."
            elif name == "mitm" and action in {"start", "restart"}:
                scope = self._mitm()
                if not (scope.get("all_domains") or scope.get("domains")):
                    message = "MITM started with empty TLS scope: HTTPS stays encrypted. Choose domains or enable compatible TLS inspection in Settings, then restart MITM."
                else:
                    message = "MITM started with the saved TLS scope. Clients must trust the public CA; check Diagnostics for routing and DNS health."
            return {"ok": True, "services": self.services(), "message": message}

    def logs(self, name):
        if name not in {"vpn", "mitm"}:
            raise ValueError("Unknown service.")
        path = config.home() / "logs" / f"{name}.log"
        try:
            with path.open("rb") as stream:
                stream.seek(0, 2)
                stream.seek(max(0, stream.tell() - 16384))
                return {"text": stream.read().decode("utf-8", errors="replace")}
        except FileNotFoundError:
            return {"text": "No service log yet."}

    def datastore(self):
        path = self.inspector.packets.path
        result = {"packetsDb": str(path), "exists": path.is_file(), "bytes": path.stat().st_size if path.is_file() else 0,
                  "httpRequests": len(self.inspector.captures.rows()), "httpPersistence": "memory only", "tables": {}}
        mitm = self.inspector.mitm_requests.path
        result["transparentMitm"] = {"path": str(mitm), "exists": mitm.is_file(), "bodiesRetained": self._mitm().get("retain_bodies", False), "connectionRetention": 200, "httpDetailRetention": 200}
        if mitm.is_file():
            try:
                with sqlite3.connect(mitm.resolve().as_uri() + "?mode=ro", uri=True, timeout=2) as database:
                    result["transparentMitm"]["requests"] = database.execute("SELECT COUNT(*) FROM mitm_http").fetchone()[0]
                    if database.execute("SELECT 1 FROM sqlite_master WHERE name='mitm_flows'").fetchone():
                        result["transparentMitm"]["connections"] = database.execute("SELECT COUNT(*) FROM mitm_flows").fetchone()[0]
            except sqlite3.Error:
                result["transparentMitm"]["error"] = "Transparent MITM datastore unavailable or incompatible."
        if path.is_file():
            try:
                with sqlite3.connect(path.resolve().as_uri() + "?mode=ro", uri=True, timeout=2) as database:
                    existing = {row[0] for row in database.execute("SELECT name FROM sqlite_master WHERE type='table'")}
                    for table in ("packets", "flows", "domains", "payloads", "sessions", "tags"):
                        if table in existing:
                            result["tables"][table] = database.execute(f'SELECT COUNT(*) FROM "{table}"').fetchone()[0]
            except sqlite3.Error:
                result["error"] = "Datastore unavailable or incompatible."
        return result

    # --- self-update from GitHub Releases (.deb installs only)
    UPDATE_TTL = 6 * 3600
    PACKAGE = "vpn4hound-server"

    def update_status(self, refresh=False):
        cached = self.update_cache
        if refresh or cached is None or time.time() - cached[0] > self.UPDATE_TTL:
            result = updates.check(updates.current("vpn4hound"), self.PACKAGE)
            cached = self.update_cache = (time.time(), result)
        return {**cached[1], "checked": cached[0], "job": dict(self.update_job)}

    def update_start(self, data):
        if data.keys() - {"confirm", "version"} or data.get("confirm") != "install":
            raise ValueError('Send {"confirm": "install", "version": "X.Y.Z"}.')
        with self.update_lock:
            if self.update_job["state"] not in ("idle", "failed"):
                raise ValueError("An update is already in progress.")
            status = self.update_status(refresh=True)
            if not status["installable"] or status["latest"] != data.get("version"):
                raise ValueError(status.get("error") or status["reason"] or f"Version {data.get('version')} is not the installable latest release.")
            self.update_job = {"state": "downloading", "version": status["latest"], "from": status["current"], "started": time.time()}
        threading.Thread(target=self._run_update, args=(status["latest"],), name="vpn4hound-update", daemon=True).start()
        return {"ok": True, "job": dict(self.update_job),
                "message": f"Updating to {status['latest']}: the panel restarts and resumes the VPN/MITM services that are running now."}

    def _run_update(self, version):
        path = None
        try:
            path = updates.download(self.PACKAGE, version)
            services = self.services()
            running = [name for name in ("vpn", "mitm") if services[name]["running"]]
            self.update_job["state"] = "stopping"
            for name in ("mitm", "vpn"):  # their code is replaced next; external processes are left alone
                if name in running:
                    self.service(name, "stop")
            self.update_job["state"] = "installing"
            try:
                updates.install(path)
            except updates.UpdateError:
                self.resume(running)  # the previous version is still installed
                raise
            emit("web", "update.installed", version=version)
            self.update_job["state"] = "restarting"
            self.inspector.restart = {"services": running}
            threading.Thread(target=self.inspector.shutdown, daemon=True).start()
        except Exception as exc:  # reported to the UI; the running version keeps serving
            self.update_job.update(state="failed", error=str(exc)[:600])
            emit("web", "update.failed", "ERROR", version=version, errorType=type(exc).__name__)
        finally:
            if path is not None:
                import shutil
                shutil.rmtree(path.parent, ignore_errors=True)

    def resume(self, names, wait=30.0):
        """Start the services that were running before an update; MITM waits for the isolated backend."""
        for name in ("vpn", "mitm"):
            if name not in names:
                continue
            if name == "mitm":
                deadline = time.monotonic() + wait
                while time.monotonic() < deadline and not self._fresh_vpn_status():
                    time.sleep(0.5)
            try:
                self.service(name, "start")
            except (ValueError, OSError) as exc:
                emit("web", "update.resume_failed", "ERROR", state=name, errorType=type(exc).__name__)

    def _fresh_vpn_status(self):
        status, child = self._external_status(), self.children.get("vpn")
        return bool(status and (child is None or status.get("pid") == child.pid))

    def close(self):
        for name in ("mitm", "vpn"):
            self.service(name, "stop")

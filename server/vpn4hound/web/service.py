"""Loopback-only web inspector and explicit browsing proxy lifecycle."""
import http.client
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import ipaddress
import json
import os
from pathlib import Path
import signal
import sys
import secrets
import ssl
import threading
from urllib.parse import parse_qs, urlsplit

from cryptography.hazmat.primitives import serialization

from ..mitm.ca import CA, ca_info, public_pem
from ..mitm.proxy import DEFAULT_BYPASS, record_limit
from ..tunnel import config, dns_service
from .. import changes, evidence, policy, snapshots
from ..paths import packet_db as default_packet_db
from ..diagnostics import diagnose, events, emit, session_coverage
from . import keylog
from .access import AUDITED, ROLES, Access, permission
from .capture import Captures, Packets, MitmRequests, MitmFlows
from .proxy import Connector, ProxyServer, target

ASSETS = Path(__file__).parent / "assets"
CONTENT_TYPES = {"/": ("index.html", "text/html; charset=utf-8"),
                 "/viewer/viewer.js": ("viewer/viewer.js", "text/javascript; charset=utf-8"),
                 "/viewer/viewer.css": ("viewer/viewer.css", "text/css; charset=utf-8"),
                 "/icon.svg": ("icon.svg", "image/svg+xml")}
PUBLIC_PATHS = {"/favicon.ico", "/icon.svg"}  # served before the session check: no data, just the app icon


def loopback(value):
    address = ipaddress.IPv4Address(value)
    if not address.is_loopback:
        raise ValueError("Web inspector and proxy must bind to IPv4 loopback (127.0.0.1).")
    return str(address)


def socks_address(value):
    try:
        host, raw_port = value.rsplit(":", 1)
        host, port = loopback(host), int(raw_port)
        if not 1 <= port <= 65535:
            raise ValueError
        return host, port
    except (ValueError, TypeError):
        raise ValueError("Use a loopback SOCKS address, e.g. 127.0.0.1:49152.") from None


class InspectorServer(ThreadingHTTPServer):
    daemon_threads = True
    block_on_close = False


class InspectorHandler(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    timeout = 10

    def log_message(self, *_args):
        pass

    def _allowed(self):
        expected = f"{self.server.server_address[0]}:{self.server.server_port}"
        if self.headers.get("Host", "") != expected:
            self._reply(403, {"error": "Use the printed loopback URL."})
            return False
        origin = self.headers.get("Origin")
        if origin and origin != "http://" + expected:
            self._reply(403, {"error": "Cross-origin access denied."})
            return False
        parsed = urlsplit(self.path)
        if parsed.path in PUBLIC_PATHS:
            return True
        access, cookie_name = self.server.access, f"vpn4hound_{self.server.server_port}"  # cookies ignore ports
        if self.command == "POST" and parsed.path == "/api/auth/redeem":
            # The bootstrap token and optional OTP stay in the JSON body, never in a URL or cookie.
            self.session = None
            return True
        # Bootstrap/invite: the token in the URL becomes a fresh HttpOnly session cookie and leaves the URL.
        token = parse_qs(parsed.query).get("token", [""])[0]
        if self.command == "GET" and parsed.path == "/" and token:
            sid = access.redeem(token)
            if sid:
                self._reply(303, b"", "text/plain", {"Location": "/", "Set-Cookie": f"{cookie_name}={sid}; HttpOnly; SameSite=Strict; Path=/"})
                return False
        found = access.authenticate(self.headers, cookie_name)
        if not found:
            presented = token or "Authorization" in self.headers or cookie_name + "=" in self.headers.get("Cookie", "")
            throttled = access.failed() if presented else False
            if presented:
                access.audit(None, f"{self.command} {parsed.path}", "", 429 if throttled else 401, "throttled" if throttled else "invalid credentials")
            if throttled:
                self._reply(429, {"error": "Too many invalid credentials. Wait a minute."})
            else:
                self._reply(401, {"error": "Authentication required: open the URL printed by Vpn4HoundServer (it includes the access token)."})
            return False
        self.session, via = found
        if self.command == "POST" and via == "cookie" and origin != "http://" + expected:
            self._reply(403, {"error": "Browser actions must come from the panel page (Origin required)."})
            return False
        needed = permission(self.command, parsed.path)
        if needed in AUDITED or parsed.path in ("/api/manage/export",) or parsed.path.startswith(("/api/keylog/", "/api/manage/evidence/")):
            self.audited = f"{self.command} {parsed.path}"
        if needed not in ROLES[self.session["role"]]:
            self._reply(403, {"error": f"Role {self.session['role']} may not perform this action ({needed})."})
            access.audit(self.session, f"{self.command} {parsed.path}", parsed.path.rsplit("/", 2)[-2] if parsed.path.count("/") > 3 else "", 403, "forbidden")
            return False
        return True

    def _reply(self, status, payload, content_type="application/json; charset=utf-8", extra=None):
        action, self.audited = getattr(self, "audited", None), None
        if action:
            parts = action.split(" ", 1)[1].split("/")
            self.server.access.audit(self.session, action, parts[4] if len(parts) > 5 else "", status,
                                     payload.get("error", "") if isinstance(payload, dict) and status >= 400 else "")
        if status >= 400:
            emit("web", "request.failed", "ERROR" if status >= 500 else "WARNING", status=status, method=self.command)
        data = json.dumps(payload).encode() if not isinstance(payload, bytes) else payload
        nonce = secrets.token_urlsafe(24)
        if content_type.startswith("text/html"):
            data = data.replace(b"__CSP_NONCE__", nonce.encode("ascii"))
        self.send_response(status)
        for name, value in {
            "Content-Type": content_type, "Content-Length": str(len(data)), "Cache-Control": "no-store",
            "X-Content-Type-Options": "nosniff", "X-Frame-Options": "DENY", "Referrer-Policy": "no-referrer",
            "Content-Security-Policy": f"default-src 'self'; script-src 'self'; style-src 'self' 'nonce-{nonce}'; connect-src 'self'; frame-src 'none'; object-src 'none'; base-uri 'none'; form-action 'self'",
            "Connection": "close", **(extra or {}),
        }.items():
            self.send_header(name, value)
        self.end_headers()
        self.wfile.write(data)
        self.close_connection = True

    def do_GET(self):
        if not self._allowed():
            return
        parsed = urlsplit(self.path)
        path = parsed.path
        if path == "/favicon.ico":
            return self._reply(204, b"", "image/x-icon")
        if path in CONTENT_TYPES:
            filename, content_type = CONTENT_TYPES[path]
            return self._reply(200, (ASSETS / filename).read_bytes(), content_type)
        if path == "/ca.pem":
            return self._reply(200, self.server.public_ca, "application/x-pem-file")
        if path == "/ca-next.pem":
            try:
                return self._reply(200, public_pem(self.server.ca.dir / "next"), "application/x-pem-file")
            except (OSError, ValueError):
                return self._reply(404, {"error": "No staged CA. Prepare a rotation first."})
        if path == "/api/status":
            return self._reply(200, self.server.state)
        if path == "/api/inspection":
            try:
                return self._reply(200, self.server.manager.inspection())
            except (OSError, ValueError):
                return self._reply(503, {"error": "Inspection settings are unavailable. Check server configuration access."})
        if path.startswith("/api/manage/"):
            try:
                manager = self.server.manager
                if path == "/api/manage/state":
                    return self._reply(200, manager.snapshot())
                if path == "/api/manage/audit":
                    return self._reply(200, self.server.access.read_audit(int(parse_qs(parsed.query).get("limit", ["100"])[0])))
                if path == "/api/manage/sessions":
                    return self._reply(200, self.server.access.list(self.session["id"]))
                if path == "/api/manage/snapshots":
                    return self._reply(200, {"snapshots": snapshots.list_snapshots()})
                if path == "/api/manage/evidence":
                    return self._reply(200, {"evidence": evidence.list_evidence()})
                if path == "/api/manage/changes":
                    return self._reply(200, {"staged": changes.list_staged(), "window": changes.read_window(), "history": changes.history(50)})
                if path == "/api/manage/dns":
                    document = dns_service.read_document(config.home() / "dns.json")
                    status_path = Path(os.environ.get("VPN4HOUND_RUN", "/run/vpn4hound")) / "status.json"
                    running = json.loads(status_path.read_text()).get("dns") if status_path.exists() else None
                    return self._reply(200, {"document": document, "active": running})
                if path == "/api/manage/policy":
                    saved = config.home() / "policy.json"
                    document = json.loads(saved.read_text()) if saved.exists() else {"default": "allow", "rules": []}
                    status_path = Path(os.environ.get("VPN4HOUND_RUN", "/run/vpn4hound")) / "status.json"
                    running = json.loads(status_path.read_text()).get("policy") if status_path.exists() else None
                    return self._reply(200, {"document": document, "version": policy.compile_policy(document).version, "active": running})
                if path.startswith("/api/manage/evidence/") and path.endswith((".pcap", ".pcapng")):
                    ident = path[len("/api/manage/evidence/"):].rsplit(".", 1)[0]
                    manifest, capture = evidence.verify(ident)
                    if not path.endswith("." + manifest.get("format", "pcap")):
                        raise ValueError("Evidence format does not match its manifest.")
                    return self._reply(200, capture, "application/vnd.tcpdump.pcap")
                if path == "/api/manage/diagnostics":
                    return self._reply(200, diagnose(self.server))
                if path == "/api/manage/events":
                    query = parse_qs(parsed.query)
                    return self._reply(200, events(query.get("component", ["all"])[0], int(query.get("limit", ["100"])[0]), query.get("level", ["INFO"])[0]))
                if path == "/api/manage/datastore":
                    return self._reply(200, manager.datastore())
                if path == "/api/manage/keylog":
                    return self._reply(200, keylog.status())
                if path == "/api/manage/update":
                    return self._reply(200, manager.update_status(refresh=parse_qs(parsed.query).get("refresh") == ["1"]))
                if path == "/api/manage/ca":
                    return self._reply(200, {"inventory": ca_info(self.server.ca.dir), "issuance": dict(self.server.ca.stats)})
                if path == "/api/manage/export":
                    return self._reply(200, {"rows": self.server.captures.export()})
                if path.startswith("/api/manage/logs/"):
                    return self._reply(200, manager.logs(path.rsplit("/", 1)[1]))
                prefix = "/api/manage/peers/"
                if path.startswith(prefix) and path.endswith("/download"):
                    name = path[len(prefix):-len("/download")]
                    return self._reply(200, config.export_peer(name).encode(), "application/json")
            except FileNotFoundError:
                return self._reply(404, {"error": "Initialize the server first or choose an existing peer."})
            except PermissionError:
                return self._reply(403, {"error": "Configuration access denied. Run Vpn4HoundServer with sudo."})
            except (ValueError, OSError) as exc:
                return self._reply(400, {"error": str(exc)})
            return self._reply(404, {"error": "Unknown management endpoint."})
        if path.startswith("/api/keylog/flow/"):
            try:
                identifier = int(path.rsplit("/", 1)[1])
            except ValueError:
                return self._reply(400, {"error": "Invalid ID."})
            return self._reply(200, keylog.decrypt_flow(self.server.mitm_flows.read(identifier), keylog.load()))
        if path == "/api/requests":
            query = parse_qs(parsed.query).get("search", [""])[0][:256]
            return self._reply(200, {"rows": self.server.captures.rows(query)})
        if path == "/api/packets":
            try:
                query = parse_qs(parsed.query)
                if any(len(values) != 1 for values in query.values()):
                    raise ValueError("Duplicate packet filter.")
                return self._reply(200, self.server.packets.query({key: values[0] for key, values in query.items()}) if query else self.server.packets.read())
            except ValueError as exc:
                return self._reply(400, {"error": str(exc)})
        if path == "/api/mitm-requests":
            return self._reply(200, self.server.mitm_requests.read())
        if path == "/api/flows":
            return self._reply(200, self.server.mitm_flows.read())
        if path == "/api/coverage":
            return self._reply(200, session_coverage(self.server.mitm_flows))
        for prefix, reader in (("/api/requests/", self.server.captures.detail), ("/api/packets/", self.server.packets.read),
                               ("/api/mitm-requests/", self.server.mitm_requests.read), ("/api/flows/", self.server.mitm_flows.read)):
            if path.startswith(prefix):
                try:
                    identifier = int(path[len(prefix):])
                    result = reader(identifier)
                except ValueError:
                    return self._reply(400, {"error": "Invalid ID."})
                return self._reply(200 if result else 404, result or {"error": "Not found or evicted."})
        self._reply(404, {"error": "Not found."})

    def do_POST(self):
        if not self._allowed():
            return
        if self.headers.get("Content-Type", "").split(";", 1)[0] != "application/json":
            return self._reply(415, {"error": "Use application/json."})
        try:
            length = int(self.headers.get("Content-Length", "0"))
            # Key logs are the only large upload (5 MiB of text plus JSON escaping).
            if not 0 < length <= (6 * 1024 * 1024 if self.path == "/api/manage/keylog" else 32768):
                raise ValueError
            data = json.loads(self.rfile.read(length))
            if not isinstance(data, dict):
                raise ValueError
        except (ValueError, TypeError):
            return self._reply(400, {"error": "Invalid JSON."})
        if self.path == "/api/auth/redeem":
            if data.keys() - {"token", "otp"} or not isinstance(data.get("token"), str):
                return self._reply(400, {"error": "Send token and optional otp."})
            sid = self.server.access.redeem(data["token"], data.get("otp"))
            if not sid:
                throttled = self.server.access.failed()
                return self._reply(429 if throttled else 401, {"error": "Invalid credentials."})
            cookie_name = f"vpn4hound_{self.server.server_port}"
            return self._reply(200, {"ok": True}, extra={"Set-Cookie": f"{cookie_name}={sid}; HttpOnly; SameSite=Strict; Path=/"})
        if self.path.startswith("/api/manage/"):
            try:
                if permission("POST", self.path) in ("config", "destructive"):
                    # Every administrative change is preceded by a verifiable snapshot; no snapshot, no change.
                    snapshots.take(f"before POST {self.path}", self.session["id"])
                if self.path in ("/api/manage/policy", "/api/manage/policy/simulate"):
                    if data.keys() - {"document"}:
                        raise ValueError('Send {"document": {...policy...}}.')
                    if self.path.endswith("/simulate"):
                        peers = {p["ip"]: p["name"] for p in config.list_peers()}
                        return self._reply(200, policy.simulate(data.get("document"), self.server.packets.read().get("rows", []), peers))
                    compiled = policy.compile_policy(data.get("document"))  # invalid policies never reach disk
                    config._write(config.home() / "policy.json", data["document"])
                    return self._reply(200, {"ok": True, "version": compiled.version, "message": "Saved; the running server applies it within 3 s to new flows."})
                if self.path == "/api/manage/changes":
                    if data.keys() - {"file", "document", "reason"}:
                        raise ValueError('Send {"file": "policy.json"|"dns.json", "document": {...}, "reason": "..."}.')
                    staged = changes.prepare(data.get("file"), data.get("document"), self.session["id"], data.get("reason", ""))
                    if data.get("file") == "policy.json":
                        peers = {p["ip"]: p["name"] for p in config.list_peers()}
                        staged["simulation"] = policy.simulate(data["document"], self.server.packets.read().get("rows", []), peers)
                    return self._reply(200, staged)
                if self.path == "/api/manage/changes/activate":
                    if data.keys() - {"id", "confirm"}:
                        raise ValueError('Send {"id": ..., "confirm": "activate"}.')
                    return self._reply(200, changes.activate(data.get("id"), self.session["id"], data.get("confirm"), panel_port=self.server.server_port))
                if self.path == "/api/manage/dns":
                    if data.keys() - {"document"}:
                        raise ValueError('Send {"document": {...dns...}}.')
                    _manager, options = dns_service.load_document(data.get("document"))  # invalid documents never reach disk
                    config._write(config.home() / "dns.json", data["document"])
                    return self._reply(200, {"ok": True, "enabled": options["enabled"],
                                             "message": "Saved; the running server applies it within 3 s. Point client_dns at the server address so peers use it."})
                if self.path == "/api/manage/evidence/delete":
                    if data.keys() - {"id", "confirm"} or data.get("confirm") != "delete":
                        raise ValueError('Confirm with {"id": "<evidence id>", "confirm": "delete"}.')
                    return self._reply(200, evidence.delete(data.get("id")))
                if self.path == "/api/manage/evidence":
                    if data.keys() - {"reason", "peer", "flow", "redaction", "format", "alert_id"}:
                        raise ValueError("Unknown evidence option.")
                    return self._reply(200, evidence.request(data.get("reason", ""), self.session["id"], self.session["role"],
                                      peer=data.get("peer"), flow=data.get("flow"), redaction=data.get("redaction", "none"),
                                      format=data.get("format", "pcap"), alert_id=data.get("alert_id")))
                if self.path == "/api/manage/snapshots/restore":
                    if data.keys() - {"id", "confirm"} or data.get("confirm") != "restore":
                        raise ValueError('Confirm with {"id": "<snapshot id>", "confirm": "restore"}.')
                    return self._reply(200, snapshots.restore(data.get("id"), self.session["id"]))
                manager = self.server.manager
                actions = {"/api/manage/init": manager.initialize, "/api/manage/peers": manager.add_peer,
                           "/api/manage/server": manager.server_settings, "/api/manage/mitm": manager.mitm_settings,
                           "/api/manage/web": manager.web_settings, "/api/manage/keylog": manager.keylog,
                           "/api/manage/ca": manager.rotate_ca, "/api/manage/sessions": self.server.access.invite,
                           "/api/manage/update": manager.update_start}
                if self.path == "/api/manage/sessions/revoke":
                    return self._reply(200, self.server.access.revoke(data, self.session["id"]))
                if self.path in actions:
                    return self._reply(200, actions[self.path](data))
                parts = self.path.split("/")
                if len(parts) == 6 and parts[:4] == ["", "api", "manage", "services"]:
                    return self._reply(200, manager.service(parts[4], parts[5]))
                if len(parts) == 6 and parts[:4] == ["", "api", "manage", "peers"]:
                    if parts[5] == "edit":
                        return self._reply(200, manager.edit_peer(parts[4], data))
                    if parts[5] == "remove":
                        return self._reply(200, manager.remove_peer(parts[4], data))
                return self._reply(404, {"error": "Unknown management action."})
            except FileExistsError:
                return self._reply(409, {"error": "Configuration or peer already exists. Existing keys were preserved."})
            except FileNotFoundError:
                return self._reply(404, {"error": "Initialize the server first or select an existing peer."})
            except PermissionError:
                return self._reply(403, {"error": "Run Vpn4HoundServer with sudo to manage configuration and services."})
            except (OSError, ValueError, TypeError, KeyError) as exc:
                return self._reply(400, {"error": str(exc)})
        if self.path == "/api/clear":
            if data.keys() - {"confirm"} or data.get("confirm") != "clear":
                return self._reply(400, {"error": 'Confirm with {"confirm": "clear"}.'})
            self.server.captures.clear()
            return self._reply(200, {"ok": True})
        if self.path != "/api/fetch":
            return self._reply(404, {"error": "Not found."})
        try:
            url = data.get("url", "")
            parsed, host, port = target(url)
            proxy_host, proxy_port = self.server.proxy.server_address
            context = ssl.create_default_context()
            context.load_verify_locations(cadata=self.server.public_ca.decode("ascii"))
            if parsed.scheme == "https":
                connection = http.client.HTTPSConnection(proxy_host, proxy_port, context=context, timeout=30)
                connection.set_tunnel(host, port)
                request_path = (parsed.path or "/") + ("?" + parsed.query if parsed.query else "")
            else:
                connection = http.client.HTTPConnection(proxy_host, proxy_port, timeout=30)
                request_path = url
            try:
                connection.request("GET", request_path, headers={"Connection": "close"})
                response = connection.getresponse()
                consumed = 0
                while chunk := response.read(min(65536, 1048577 - consumed)):
                    consumed += len(chunk)
                    if consumed > 1048576:
                        break
                result = {"status": response.status, "sampleLimit": 1048576, "sampleTruncated": consumed > 1048576}
            finally:
                connection.close()
        except (OSError, ValueError, TypeError, AttributeError, http.client.HTTPException):
            return self._reply(502, {"error": "Fetch failed. Check URL, CA trust and proxy transport."})
        self._reply(200, result)


HANDOFF_FD = "VPN4HOUND_PANEL_HANDOFF_FD"


def _read_handoff() -> dict:
    """State a panel passes to its upgraded successor through an inherited pipe (never argv or environ values)."""
    fd = os.environ.pop(HANDOFF_FD, None)
    if not fd:
        return {}
    try:
        with os.fdopen(int(fd), "rb") as stream:
            data = json.loads(stream.read(65536))
        return data if isinstance(data, dict) else {}
    except (OSError, ValueError):
        return {}


def _restart_upgraded(inspector) -> None:
    """Replace this process with the upgraded executable: same URL, token and browser sessions."""
    handoff = {"token": inspector.token, "host": inspector.server_address[0], "port": inspector.server_port,
               "sessions": dict(list(inspector.access.sessions.items())[-200:]), "services": inspector.restart["services"]}
    payload = json.dumps(handoff).encode()
    read_end, write_end = os.pipe()
    os.write(write_end, payload)  # < 64 KiB: fits the pipe buffer, so this never blocks
    os.close(write_end)
    os.set_inheritable(read_end, True)
    print("Update installed: restarting the control panel with the new version…", flush=True)
    os.execve("/usr/bin/Vpn4HoundServer", ["Vpn4HoundServer", *sys.argv[1:]], {**os.environ, HANDOFF_FD: str(read_end)})


def create_servers(host="127.0.0.1", port=None, proxy_port=None, socks=None, all_domains=None, packets_db=None,
                   ca=None, upstream_ctx=None, handoff=None):
    handoff = handoff or {}
    host, port = handoff.get("host", host), handoff.get("port", port)
    host = loopback(host)
    saved_path = config.home() / "web.json"
    saved = json.loads(saved_path.read_text()) if saved_path.exists() else {}
    port = saved.get("port", 8765) if port is None else port
    proxy_port = saved.get("proxy_port", 8080) if proxy_port is None else proxy_port
    if socks is None and saved.get("socks"):
        socks = socks_address(saved["socks"])
    if not (0 <= port <= 65535 and 0 <= proxy_port <= 65535):
        raise ValueError("Ports must be between 0 and 65535.")
    conf = config.home() / "mitm.json"
    mitm = json.loads(conf.read_text()) if conf.exists() else {"domains": []}
    if all_domains is None:
        all_domains = mitm.get("all_domains", False)
    request_limit, body_limit = saved.get("request_limit", 200), saved.get("body_limit", 65536)
    if type(request_limit) is not int or not 10 <= request_limit <= 500 or type(body_limit) is not int or not 1024 <= body_limit <= 262144 or request_limit * body_limit > 16777216:
        raise ValueError("Invalid saved capture limits.")
    captures = Captures(limit=request_limit)
    ca = ca or CA(config.home() / "mitm")
    if upstream_ctx is None and mitm.get("upstream_cafile"):
        upstream_ctx = ssl.create_default_context(cafile=mitm["upstream_cafile"])
    proxy = ProxyServer((host, proxy_port), ca, captures, Connector(socks=socks), mitm.get("domains", []), all_domains, upstream_ctx)
    proxy.body_limit = body_limit
    proxy.bypass = {d.lower().strip('.') for d in mitm.get("bypass_domains", DEFAULT_BYPASS)}
    try:
        inspector = InspectorServer((host, port), InspectorHandler)
    except Exception:
        proxy.server_close()
        raise
    inspector.proxy, inspector.captures = proxy, captures
    # Per-process admin credential, never persisted or logged; an upgraded panel inherits it (and the sessions).
    inspector.token = handoff.get("token") if isinstance(handoff.get("token"), str) else secrets.token_urlsafe(32)
    inspector.access = Access(inspector.token, config.home() / "logs" / "audit.ndjson", os.environ.get("VPN4HOUND_MFA_SECRET"))
    if isinstance(handoff.get("sessions"), dict):
        inspector.access.sessions.update({sid: value for sid, value in handoff["sessions"].items()
                                          if isinstance(value, dict) and value.get("role") in ROLES})
    inspector.restart = None
    inspector.ca, inspector.public_ca = ca, ca.cert.public_bytes(serialization.Encoding.PEM)
    inspector.packets = Packets(packets_db or saved.get("packets_db") or default_packet_db())
    inspector.mitm_requests = MitmRequests(Path(os.environ.get("VPN4HOUND_DATA", "/var/lib/vpn4hound")) / "mitm.db")
    inspector.mitm_flows = MitmFlows(inspector.mitm_requests.path)
    inspector.mitm_requests.limit = inspector.mitm_flows.limit = record_limit(mitm.get("record_limit", 200))
    inspector.state = {"proxyHost": host, "proxyPort": proxy.server_port, "inspectorPort": inspector.server_port,
                       "transport": "external SOCKS" if socks else "host network (routing unverified)",
                       "vpnVerified": False, "socks": f"{socks[0]}:{socks[1]}" if socks else None,
                       "allDomains": all_domains, "domains": sorted(proxy.domains), "bodyLimit": body_limit, "requestLimit": request_limit,
                       "limits": "HTTP/1, HTTP/2 and WebSocket inspection; bounded captures. QUIC/HTTP3, DTLS, STARTTLS, pinning, mTLS and inner encryption need separate support or credentials. No universal decryption."}
    from .management import Manager
    inspector.manager = Manager(inspector)
    return inspector, proxy


def run(**options):
    handoff = _read_handoff()
    inspector, proxy = create_servers(**options, handoff=handoff)
    emit("web", "service.started", port=inspector.server_port)
    thread = threading.Thread(target=proxy.serve_forever, daemon=True)
    thread.start()
    print(f"Vpn4HoundServer: http://{inspector.server_address[0]}:{inspector.server_port}/?token={inspector.token}", flush=True)
    print("Open that exact URL (it holds this run's access token). Over SSH, forward the same local port number.", flush=True)
    print(f"Browser HTTP/HTTPS proxy: {proxy.server_address[0]}:{proxy.server_port}", flush=True)
    print(f"Transport: {inspector.state['transport']}. SOCKS availability does not verify a VPN.", flush=True)
    print("Trust the public CA in your test browser to inspect HTTPS. Ctrl+C stops this service.", flush=True)
    if handoff:
        from .. import updates
        print(f"Running the updated version {updates.current('vpn4hound')}; same URL and sessions as before.", flush=True)
        resume = [name for name in handoff.get("services", []) if name in ("vpn", "mitm")]
        if resume:
            threading.Thread(target=inspector.manager.resume, args=(resume,), daemon=True).start()
    def stop(*_args):
        raise KeyboardInterrupt
    previous_term = signal.signal(signal.SIGTERM, stop)
    try:
        inspector.serve_forever()
    except KeyboardInterrupt:
        pass
    finally:
        emit("web", "service.stopping")
        signal.signal(signal.SIGTERM, previous_term)
        try:
            inspector.manager.close()
        except ValueError as exc:
            print(f"Service cleanup: {exc}", flush=True)
        proxy.shutdown()
        proxy.server_close()
        inspector.server_close()
        thread.join(timeout=5)
    if inspector.restart is not None:
        _restart_upgraded(inspector)

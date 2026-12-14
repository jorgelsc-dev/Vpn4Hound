"""CLI de Vpn4hound."""
import argparse
import json
from pathlib import Path
import logging
import os
import sys
import time

from .tunnel import config
from .tunnel.server import run_dir


def _version() -> str:
    from importlib.metadata import PackageNotFoundError, version
    try:
        return version("vpn4hound")
    except PackageNotFoundError:
        return "dev"


class _Parser(argparse.ArgumentParser):
    def error(self, message):
        self.print_help(sys.stderr)
        self.exit(2, f"\nerror: {message}\n")


def _cmd_chat(a):
    from .interactive import chat
    return chat()


def _cmd_suggest_endpoint(a):
    from .tunnel.endpoint import endpoint_suggestion
    result = endpoint_suggestion(config.load())
    if a.json:
        print(json.dumps(result))
    else:
        host = result["suggestedHost"]
        print(f"Local server: {host}:{result['suggestedPort']}" if host else "No local IP detected. Use ip -4 addr to find the server's LAN address.")
        print("Remote clients: use your public IP/domain; a LAN address is not a public-IP check.")


def _cmd_list_peers(a):
    peers = config.list_peers()
    if a.json:
        print(json.dumps(peers))
    elif not peers:
        print("No peers. Run Vpn4HoundServer and choose Add peer.")
    else:
        print("Peers (name / VPN IP):")
        for peer in peers:
            print(f"  {peer['name']:<20} {peer['ip']}")
        print("Export: Vpn4HoundServer show-peer " + peers[0]["name"])


def _cmd_init(a):
    cfg = config.init_server(a.listen, a.subnet, a.force, "backup" if a.backup else "discard" if a.discard_peers else None,
                             subnet6=a.subnet6)
    print(f"Server created: {config.home()}\nPublic key: {cfg['public_key']}")


def _cmd_add_peer(a):
    client = config.add_peer(a.name, a.endpoint)
    print(f"Peer '{a.name}' created ({client['address']}): {config.home() / 'peers' / (a.name + '.json')}")
    _warn_peer()


def _cmd_remove_peer(a):
    config.remove_peer(a.name)


def _cmd_revoke_peer(a):
    config.revoke_peer(a.name, a.reason)


def _cmd_rotate_peer(a):
    config.rotate_peer(a.name, a.grace)
    print(f"Peer '{a.name}' rotated: {config.home() / 'peers' / (a.name + '.json')}")
    _warn_peer()


def _cmd_snapshots(a):
    from . import snapshots
    if a.action == "list":
        for m in snapshots.list_snapshots():
            print(f"{m['id']}  {time.strftime('%Y-%m-%d %H:%M:%S', time.localtime(m['created']))}  {m['author']:<16}  {m['reason']}")
    elif a.action == "take":
        made = snapshots.take("manual", "cli")
        print(made["id"] if made else "Unchanged since the newest snapshot.")
    elif not a.id:
        sys.exit(f"error: snapshots {a.action} requires a snapshot id; see snapshots list")
    elif a.action == "verify":
        print(f"{snapshots.verify(a.id)['id']}: intact")
    else:
        print(snapshots.restore(a.id, "cli")["message"])


def _cmd_changes(a):
    from . import changes
    if a.action == "list":
        for item in changes.list_staged():
            print(f"{item['id']}  {item['file']}  {item['author']:<16}  {item['reason']}")
        print(json.dumps({"window": changes.read_window()}, indent=2))
    elif a.action == "history":
        for item in changes.history():
            print(json.dumps(item))
    elif a.action == "prepare":
        if not a.id or not a.file:
            sys.exit("error: changes prepare TARGET --file document.json (TARGET: policy.json or dns.json)")
        print(json.dumps(changes.prepare(a.id, json.loads(Path(a.file).read_text()), "cli", a.reason or ""), indent=2))
    elif not a.id:
        sys.exit("error: changes activate requires a staged id; see changes list")
    else:
        print(changes.activate(a.id, "cli", "activate")["message"])


def _cmd_watchdog(_a):
    from . import changes
    print(json.dumps(changes.run_window()))


def _cmd_update_verify(a):
    from . import changes
    try:
        result = changes.verify_update(Path(a.artifact), Path(a.signature), Path(a.key) if a.key else None)
    except ValueError as exc:
        sys.exit(f"error: {exc}")
    print(f"{result['sha256']}  {result['bytes']} bytes\n{result['message']}")


def _cmd_evidence(a):
    from . import evidence
    if a.action == "list":
        for m in evidence.list_evidence():
            print(f"{m['id']}  packets={m['packets']}  bytes={m['bytes']}  truncated={m['truncated']}  sha256={m['sha256']}  {m['reason']}")
    elif not a.id:
        sys.exit(f"error: evidence {a.action} requires an id; see evidence list")
    elif a.action == "verify":
        print(f"{evidence.verify(a.id)[0]['sha256']}: intact")
    elif a.action == "delete":
        print(evidence.delete(a.id)["deleted"], "deleted")
    else:
        for row in evidence.replay(a.id):
            print(json.dumps(row))


def _cmd_export_peer(a):
    content = config.export_peer(a.name)
    _warn_peer()
    print(content, end="")


def _warn_peer():
    print("WARNING: JSON contains the peer private key. Share securely.", file=sys.stderr)


def _public_ca():
    from .mitm.ca import public_pem
    return public_pem(config.home() / "mitm").decode("ascii")


def _cmd_show_ca(a):
    print(_public_ca(), end="")


def _cmd_show_client(a):
    # Read both before printing so a missing/invalid peer cannot leave a
    # partially successful combined export on stdout.
    peer = config.export_peer(a.name)
    ca = _public_ca()
    _warn_peer()
    print("=== Public CA (PEM) ===")
    print(ca, end="")
    print(f"\n=== Client peer: {a.name} (JSON; includes private key) ===")
    print(peer, end="")


def _sudo_command(argv):
    return ["sudo", "--", "/usr/bin/env", f"VPN4HOUND_HOME={config.home().absolute()}",
            os.path.abspath(sys.executable), "-I", "-m", "vpn4hound.cli", *argv]


def _retry_export_with_sudo(argv):
    """Let sudo authenticate on its terminal, preserving the export streams."""
    print("Configuration access requires sudo…", file=sys.stderr, flush=True)
    try:
        os.execvp("sudo", _sudo_command(argv))
    except OSError as exc:
        sys.exit(f"error: could not run sudo: {exc.strerror}")


def _cmd_desktop_export(a):
    import os
    from .desktop_export import export_credentials
    if a.home:
        os.environ["VPN4HOUND_HOME"] = a.home
    try:
        result = export_credentials(a.kind, a.name, a.endpoint, a.create_if_missing)
    except (OSError, ValueError) as exc:
        result = {"ok": False, "message": str(exc)}
    print(json.dumps(result), flush=True)


def _cmd_up(a):
    from .tunnel.server import serve
    # Preserve first-run CLI convenience without involving a desktop launcher.
    server_config = config.home() / "server.json"
    if not server_config.exists():
        logging.getLogger(__name__).info("creating configuration: %s", server_config)
        config.init_server()
    serve(config.load())


def _cmd_status(a):
    try:
        st = json.load(open(f"{run_dir()}/status.json"))
    except FileNotFoundError:
        sys.exit("Server is not running. Start it with sudo Vpn4HoundServer up.")
    age = time.time() - st["updated"]
    print(f"updated {age:.0f}s ago{'  (stale)' if age > 15 else ''}")
    for p in st["peers"]:
        state = "online " if p["online"] else "offline"
        print(f"{state} {p['name']:<16} {p['ip']:<15} {p['endpoint'] or '-':<16} rx={p['rx']} tx={p['tx']}")


def _cmd_diagnostics(a):
    from .diagnostics import diagnose
    report = diagnose()
    if a.json:
        print(json.dumps(report, indent=2))
    else:
        for check in report["checks"]:
            print(f"[{check['level'].upper()}] {check['message']}")
        print("Capture:", json.dumps(report["capture"]))
        print("Datastore:", json.dumps(report["packetDatabase"]))
        print("Recent events: Vpn4HoundServer logs --follow")


def _cmd_logs(a):
    from .diagnostics import events
    previous = set()
    try:
        while True:
            rows = events(a.component, a.limit, a.level)["rows"]
            for row in rows:
                key = json.dumps(row, sort_keys=True)
                if key not in previous:
                    print(json.dumps(row) if a.json else f"{row.get('time')} {row.get('level')} {row.get('component')} {row.get('event')} " +
                          json.dumps({k: v for k, v in row.items() if k not in {'time', 'level', 'component', 'event'}}), flush=True)
            previous = {json.dumps(row, sort_keys=True) for row in rows}
            if not a.follow:
                break
            time.sleep(1)
    except KeyboardInterrupt:
        pass


def _mitm_paths():
    import os
    data = os.environ.get("VPN4HOUND_DATA", "/var/lib/vpn4hound")
    return config.home() / "mitm", config.home() / "mitm.json", f"{data}/mitm.db"


def _cmd_mitm(a):
    import os
    if a.action == "ca":
        if a.domain == "next":
            from .mitm.ca import public_pem
            return print(public_pem(config.home() / "mitm" / "next").decode("ascii"), end="")
        return _cmd_show_ca(a)
    if a.action in ("ca-info", "ca-rotate"):
        from .mitm.ca import ca_info, rotate
        info = ca_info(config.home() / "mitm") if a.action == "ca-info" else rotate(config.home() / "mitm", a.domain or "")
        if a.action == "ca-rotate":
            print("Restart MITM and the panel to use the change.", file=sys.stderr)
        return print(json.dumps(info, indent=2))
    ca_dir, conf, db = _mitm_paths()
    cfg = json.loads(conf.read_text()) if conf.exists() else {"domains": [], "port": 8443}
    if a.action in ("add", "remove"):
        d = a.domain.lower().strip(".")
        cfg["domains"] = sorted(set(cfg["domains"]) | {d}) if a.action == "add" else [x for x in cfg["domains"] if x != d]
        config._write(conf, cfg)
    elif a.action == "list":
        print("\n".join(cfg["domains"]) or "(no domains: no TLS interception)")
    elif a.action == "log":
        import sqlite3
        for r in sqlite3.connect(db).execute("SELECT ts,client,host,method,path,status,up_bytes,down_bytes FROM mitm_http ORDER BY id DESC LIMIT 30"):
            print(time.strftime("%H:%M:%S", time.localtime(r[0])), *r[1:])
    elif a.action == "run":
        if os.geteuid():
            sys.exit("error: 'mitm run' requires root (iptables)")
        from .mitm.ca import CA
        from .mitm.proxy import DEFAULT_BYPASS, Log, Proxy, quic_rules, rules
        from .tunnel.tun import sh
        from .tunnel.network import active_namespace, namespace
        isolated_network = active_namespace(run_dir())
        os.makedirs(os.path.dirname(db), exist_ok=True)
        import ssl
        up = ssl.create_default_context(cafile=cfg["upstream_cafile"]) if cfg.get("upstream_cafile") else None
        proxy = Proxy(CA(ca_dir), Log(db, cfg.get("record_limit", 200), cfg.get("db_quota_mb", 1024)), cfg["domains"], upstream_ctx=up, all_domains=a.all_domains or cfg.get("all_domains", False),
                      retain_bodies=cfg.get("retain_bodies", False), body_limit=cfg.get("body_limit", 65536),
                      bypass=cfg.get("bypass_domains", DEFAULT_BYPASS))
        ports = None if cfg.get("all_tcp", True) else (80, 443)
        on = rules("on", config.load()["subnet"], cfg["port"], ports)
        if cfg.get("block_quic"):
            on += quic_rules("on", config.load()["subnet"])
        applied = []
        import signal
        signal.signal(signal.SIGTERM, lambda *_: sys.exit(0))  # que el finally limpie iptables también con SIGTERM
        with namespace(isolated_network):
            try:
                for r in on:
                    sh(*r)
                    applied.append(r)
                from .diagnostics import emit
                emit("mitm", "service.started", namespace=isolated_network, allDomains=proxy.all_domains,
                     domainCount=len(cfg["domains"]), port=cfg["port"])
                proxy.serve("0.0.0.0", cfg["port"])
            except KeyboardInterrupt:
                pass
            finally:
                from .diagnostics import emit
                emit("mitm", "service.stopping")
                for r in reversed(applied):
                    sh(*(item if item != "-I" else "-D" for item in r), check=False)


def _cmd_dashboard(a):
    """Unprivileged dashboard; capture comes from `sudo Vpn4HoundServer up`."""
    from .inspect import desktop_runtime
    desktop_runtime._defaults()
    from .inspect.manage import main_web
    sys.exit(main_web())


def _cmd_web(a):
    from .web.service import run, socks_address
    if os.geteuid() != 0:
        raise PermissionError("The server control panel requires sudo to manage VPN/MITM services.")
    run(host=a.host, port=a.port, proxy_port=a.proxy_port, socks=socks_address(a.socks) if a.socks else None,
        all_domains=a.all_domains, packets_db=a.packets_db)


def _build_parser():
    ap = _Parser(prog="Vpn4HoundServer", description="Run without arguments to start the server control panel and print its URL. Client: Vpn4HoundCli (separate repository).")
    ap.add_argument("-v", "--verbose", action="store_true")
    ap.add_argument("--version", action="version", version=f"%(prog)s {_version()}")
    sub = ap.add_subparsers(dest="cmd")
    sub.add_parser("chat", aliases=["asistente"], help="interactive setup").set_defaults(fn=_cmd_chat)
    p = sub.add_parser("list-peers", help="list peer names and VPN IPs")
    p.add_argument("--json", action="store_true", help="public names/IPs as JSON")
    p.set_defaults(fn=_cmd_list_peers)
    p = sub.add_parser("suggest-endpoint", help="suggest this server's local address and configured UDP port")
    p.add_argument("--json", action="store_true", help="public address/port hints as JSON")
    p.set_defaults(fn=_cmd_suggest_endpoint)
    p = sub.add_parser("init", help="create server configuration")
    p.add_argument("--listen", default="0.0.0.0:51821")
    p.add_argument("--subnet", default="10.77.0.0/24")
    p.add_argument("--subnet6", default=None, help="optional IPv6 VPN prefix, e.g. fd00:77::/64")
    p.add_argument("--force", action="store_true")
    old = p.add_mutually_exclusive_group()
    old.add_argument("--backup", action="store_true", help="with existing peer profiles: move them and the old server.json to backup-<time>/")
    old.add_argument("--discard-peers", action="store_true", help="with existing peer profiles: delete them")
    p.set_defaults(fn=_cmd_init)
    p = sub.add_parser("add-peer", help="create a device profile",
                       description="Choose a device name and the server's reachable address:UDP-port.",
                       epilog="Example: Vpn4HoundServer add-peer phone 192.168.1.50:51821. Profiles use full tunnel. Run Vpn4HoundServer without arguments for the web control panel.")
    p.add_argument("name", metavar="NAME", help="device name, e.g. phone")
    p.add_argument("endpoint", metavar="ADDRESS:PORT", help="server IP/domain and UDP port; suggest-endpoint can help")
    p.set_defaults(fn=_cmd_add_peer)
    p = sub.add_parser("remove-peer")
    p.add_argument("name", metavar="NAME", help="existing peer name; see list-peers")
    p.set_defaults(fn=_cmd_remove_peer)
    p = sub.add_parser("revoke-peer", help="revoke a device credential without deleting its record")
    p.add_argument("name", metavar="NAME", help="existing peer name; see list-peers")
    p.add_argument("--reason", default="operator", help="short audit reason")
    p.set_defaults(fn=_cmd_revoke_peer)
    p = sub.add_parser("rotate-peer", help="rotate a device credential with a temporary dual-key window")
    p.add_argument("name", metavar="NAME", help="existing peer name; see list-peers")
    p.add_argument("--grace", type=int, default=300, help="seconds to retain the previous key (60–86400)")
    p.set_defaults(fn=_cmd_rotate_peer)
    sub.add_parser("show-ca", help="export public CA as PEM").set_defaults(fn=_cmd_show_ca)
    p = sub.add_parser("show-peer", aliases=["export-peer"], help="export client JSON; private-key warning on stderr")
    p.add_argument("name", metavar="NAME", help="existing peer name; see list-peers")
    p.set_defaults(fn=_cmd_export_peer)
    p = sub.add_parser("show-client", help="show public CA and client peer in sections")
    p.add_argument("name", metavar="NAME", help="existing peer name")
    p.set_defaults(fn=_cmd_show_client)
    p = sub.add_parser("desktop-export", help="legacy credential export protocol")
    p.add_argument("kind", choices=["ca", "peer"])
    p.add_argument("--home", default="")
    p.add_argument("--name", default="")
    p.add_argument("--endpoint", default="")
    p.add_argument("--create-if-missing", action="store_true")
    p.set_defaults(fn=_cmd_desktop_export)
    sub.add_parser("up", help="start VPN server (root)").set_defaults(fn=_cmd_up)
    p = sub.add_parser("mitm", help="opt-in TLS interception by domain")
    p.add_argument("action", choices=["add", "remove", "list", "ca", "ca-info", "ca-rotate", "log", "run"],
                   help="ca [next]: public CA PEM; ca-info: fingerprints; ca-rotate prepare|activate|retire")
    p.add_argument("domain", nargs="?")
    p.add_argument("--all-domains", action="store_true", help="with run: explicitly intercept all compatible TLS/SNI domains")
    p.set_defaults(fn=_cmd_mitm)
    p = sub.add_parser("snapshots", help="configuration snapshots and rollback (works without the panel)")
    p.add_argument("action", choices=["list", "take", "verify", "restore"])
    p.add_argument("id", nargs="?")
    p.set_defaults(fn=_cmd_snapshots)
    p = sub.add_parser("changes", help="staged policy/DNS changes: prepare, manual activate, 30 s watchdog with rollback")
    p.add_argument("action", choices=["list", "history", "prepare", "activate"])
    p.add_argument("id", nargs="?", help="prepare: target file; activate: staged id")
    p.add_argument("--file", help="with prepare: JSON document to stage")
    p.add_argument("--reason")
    p.set_defaults(fn=_cmd_changes)
    sub.add_parser("watchdog", help="run the open change window's health checks; rolls back on failure").set_defaults(fn=_cmd_watchdog)
    p = sub.add_parser("update-verify", help="verify an Ed25519-signed release artifact (never installs)")
    p.add_argument("artifact")
    p.add_argument("signature")
    p.add_argument("--key", help="PEM public key (default: update-signing.pub in the configuration home)")
    p.set_defaults(fn=_cmd_update_verify)
    p = sub.add_parser("evidence", help="sealed PCAP evidence: list, verify hash, offline replay (no network output)")
    p.add_argument("action", choices=["list", "verify", "replay", "delete"])
    p.add_argument("id", nargs="?")
    p.set_defaults(fn=_cmd_evidence)
    p = sub.add_parser("dashboard", help="web dashboard (normal user)")
    p.set_defaults(fn=_cmd_dashboard)
    p = sub.add_parser("web", help="local browsing proxy and web traffic inspector; no Electron")
    p.add_argument("--host", default="127.0.0.1", help="IPv4 loopback only")
    p.add_argument("--port", type=int, default=None, help="web inspector port (default 8765 or saved setting)")
    p.add_argument("--proxy-port", type=int, default=None, help="browser proxy port (default 8080 or saved setting)")
    p.add_argument("--socks", default="", help="optional external SOCKS transport, e.g. 127.0.0.1:49152")
    p.add_argument("--all-domains", action="store_true", default=None, help="explicitly inspect all compatible HTTPS domains; browser CA trust required")
    p.add_argument("--packets-db", default=None, help="optional existing VPN packet SQLite database (read-only)")
    p.set_defaults(fn=_cmd_web)
    sub.add_parser("status", help="peer status and traffic").set_defaults(fn=_cmd_status)
    p = sub.add_parser("diagnostics", help="read-only diagnosis of VPN, capture, datastore and MITM")
    p.add_argument("--json", action="store_true", help="print a structured report")
    p.set_defaults(fn=_cmd_diagnostics)
    p = sub.add_parser("logs", help="read bounded diagnostic events (no traffic payloads or credentials)")
    p.add_argument("--component", choices=("all", "web", "vpn", "capture", "mitm"), default="all")
    p.add_argument("--level", choices=("INFO", "WARNING", "ERROR"), default="INFO")
    p.add_argument("--limit", type=int, default=100)
    p.add_argument("--follow", action="store_true")
    p.add_argument("--json", action="store_true", help="print NDJSON")
    p.set_defaults(fn=_cmd_logs)
    return ap


def main(argv=None):
    argv = list(sys.argv[1:] if argv is None else argv)
    ap = _build_parser()
    a = ap.parse_args(argv)
    if a.cmd is None:
        a = ap.parse_args([*(["-v"] if a.verbose else []), "web"])
    if a.cmd == "mitm" and a.action in {"add", "remove"} and not a.domain:
        ap.error("mitm add/remove requires a domain, e.g. mitm add example.com")
    if a.cmd == "mitm" and a.all_domains and a.action != "run":
        ap.error("--all-domains is only valid with mitm run")
    logging.basicConfig(level=logging.DEBUG if a.verbose else logging.INFO, format="%(asctime)s %(levelname)s %(message)s")
    try:
        a.fn(a)
    except PermissionError as exc:
        export_command = a.cmd in {"show-ca", "show-peer", "export-peer", "show-client", "list-peers", "suggest-endpoint", "web", "diagnostics", "logs", "status", "snapshots", "evidence"} or (a.cmd == "mitm" and a.action in {"ca", "ca-info", "ca-rotate"})
        if export_command and os.geteuid() != 0:
            _retry_export_with_sudo(argv)
        sys.exit(f"error: {exc}")
    except (OSError, ValueError, RuntimeError) as exc:
        if a.cmd in {"up", "web"} or a.cmd == "mitm" and a.action == "run":
            from .diagnostics import emit
            emit("vpn" if a.cmd == "up" else "mitm" if a.cmd == "mitm" else "web", "service.failed", "ERROR", errorType=type(exc).__name__)
        sys.exit(f"error: {exc}")


if __name__ == "__main__":
    main()

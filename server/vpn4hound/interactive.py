"""Compact local terminal assistant."""
import ipaddress
import json
import os
import subprocess

from .tunnel import config
from .tunnel.endpoint import endpoint_suggestion


class _Cancelled(Exception):
    pass


def _say(message):
    print(message)


def _ask(field, default="", help_text=""):
    while True:
        label = f"{field}={default}" if default else field
        answer = input(f"[{label}] > ").strip()
        if answer.casefold() in {"back", "cancel", "volver", "cancelar"}:
            raise _Cancelled
        if answer == "?":
            _say(help_text or "Enter a value, or back to cancel.")
            continue
        return answer or default


def _confirm(field, help_text=""):
    while True:
        answer = _ask(field + " y/N", help_text=help_text or "y = yes, n or Enter = no.").casefold()
        if answer in {"y", "yes", "s", "si", "sí"}:
            return True
        if answer in {"", "n", "no"}:
            return False
        _say("Use y or n.")


def _sudo(arguments, capture=False):
    from .cli import _sudo_command
    _say("Requesting sudo…")
    # Capture only public metadata from list-peers / suggest-endpoint.
    result = subprocess.run(_sudo_command(arguments), stdout=subprocess.PIPE if capture else None, text=True)
    if result.returncode:
        _say("Operation failed or access denied.")
    return result


def _perform(arguments):
    from .cli import _build_parser
    parsed = _build_parser().parse_args(arguments)
    try:
        parsed.fn(parsed)
    except PermissionError:
        if os.geteuid() == 0:
            raise
        return _sudo(arguments).returncode == 0
    return True


def _public_data(command, reader):
    try:
        return reader()
    except PermissionError:
        if os.geteuid() == 0:
            raise
        result = _sudo([command, "--json"], capture=True)
        return json.loads(result.stdout) if result.returncode == 0 else None


def _peers():
    return _public_data("list-peers", config.list_peers)


def _suggestion():
    return _public_data("suggest-endpoint", lambda: endpoint_suggestion(config.load()))


def _show_peers(peers):
    for index, peer in enumerate(peers, 1):
        print(f"  {index}. {peer['name']}  {peer['ip']}")


def _select_peer():
    peers = _peers()
    if peers is None:
        return None
    if not peers:
        _say("No peers. Choose 3 to add one.")
        return None
    _show_peers(peers)
    while True:
        answer = _ask("peer", help_text="Choose a name or number from the list.")
        for index, peer in enumerate(peers, 1):
            if answer in {str(index), peer["name"]}:
                return peer["name"]
        _say("Unknown peer. Choose a name or number above.")


def _create_peer():
    while True:
        name = _ask("name", help_text="Device name, e.g. phone. Letters, numbers, - and _; up to 64 characters.")
        try:
            config.validate_peer_name(name)
            break
        except ValueError:
            _say("Invalid name. Use 1–64 letters, numbers, - or _.")
    suggestion = _suggestion()
    if suggestion is None:
        return
    host_default = suggestion["suggestedHost"]
    port_default = str(suggestion["suggestedPort"])
    if host_default:
        _say("Suggested local address. For remote clients, use your public IP/domain.")
    else:
        _say("No local IP detected. Enter the server IP/domain, or ? for help.")
    while True:
        host = _ask("server", host_default,
                    "Same network: use this server's LAN IP (ip -4 addr). Remote: use its public IP/domain. No http:// or port. Enter accepts the suggestion.")
        port = _ask("port", port_default, "Server UDP port from its listen setting. Usually 51821.")
        endpoint = f"{host}:{port}"
        try:
            config.validate_endpoint(endpoint)
            break
        except ValueError:
            _say("Invalid server/port. Use an IP or domain and UDP port 1–65535.")
    _say(f"{name} -> {endpoint} (full tunnel)")
    if not _confirm("create"):
        _say("Cancelled.")
        return
    if _perform(["add-peer", name, endpoint]):
        _say(f"Export: Vpn4HoundServer show-peer {name} > {name}.json (umask 077)")


def _initialize():
    while True:
        listen = _ask("listen", "0.0.0.0:51821", "UDP bind address:port. 0.0.0.0 listens on all interfaces.")
        try:
            config.validate_endpoint(listen, allow_unspecified=True)
            break
        except ValueError:
            _say("Use address:port, e.g. 0.0.0.0:51821.")
    while True:
        subnet = _ask("subnet", "10.77.0.0/24", "Private IPv4 subnet for the VPN.")
        try:
            network = ipaddress.IPv4Network(subnet)
            if network.num_addresses < 4:
                raise ValueError
            break
        except ValueError:
            _say("Use an IPv4 subnet with room for server and clients, e.g. 10.77.0.0/24.")
    if _confirm("initialize"):
        _perform(["init", "--listen", listen, "--subnet", subnet])


def _help():
    print("""Fields: ? for help; Enter accepts defaults; back cancels.
name: device label. server: this server's reachable IP/domain. port: UDP port.
Profiles use full tunnel. create: y saves the profile.
Local address: Vpn4HoundServer suggest-endpoint
Start VPN: sudo Vpn4HoundServer up
Web inspector: Vpn4HoundServer web --all-domains (open the URL it prints; it includes the access token)
Full IPv4 client (separate repository): Vpn4HoundCli phone.json
Start MITM: sudo Vpn4HoundServer mitm add example.com; sudo Vpn4HoundServer mitm run
Export: (umask 077; Vpn4HoundServer show-peer phone > phone.json)
Peer JSON contains its private key. Run Vpn4HoundServer without arguments for web management.""")


def _web():
    socks = _ask("socks", help_text="Optional: 127.0.0.1:proxyPort from Vpn4HoundCli peer.json --socks. Enter uses direct Internet, without a VPN.")
    if socks:
        from .web.service import socks_address
        socks_address(socks)
    all_domains = _confirm("all HTTPS domains", "y: inspect all compatible HTTPS domains. Your test browser must trust the public CA. Pinning/QUIC are not decrypted.")
    if _confirm("start web inspector"):
        _perform(["web", *(["--socks", socks] if socks else []), *(["--all-domains"] if all_domains else [])])


def chat():
    print("Vpn4HoundServer | Enter: default | ?: help | back: cancel")
    aliases = {"exit": "0", "quit": "0", "salir": "0", "init": "1", "inicializar": "1",
               "peers": "2", "list-peers": "2", "listar": "2", "add peer": "3", "add-peer": "3", "add": "3",
               "crear": "3", "crear peer": "3", "ca": "4", "show-ca": "4", "peer": "5", "show-peer": "5",
               "client": "6", "show-client": "6", "cliente": "6", "ambos": "6", "remove": "7", "remove-peer": "7",
               "eliminar": "7", "ayuda": "8", "help": "8", "web": "9", "browse": "9"}
    while True:
        try:
            print("\n1 Init | 2 Peers | 3 Add peer | 4 CA\n5 Peer | 6 CA + peer | 7 Remove peer | 8 Help | 9 Web | 0 Exit")
            choice = _ask("option", help_text="Choose 0–9 or type add peer, peers, ca, peer, client, remove, web, help or exit.").casefold()
            choice = aliases.get(choice, choice)
            if choice == "0":
                _say("Bye.")
                return
            if choice == "1":
                _initialize()
            elif choice == "2":
                peers = _peers()
                if peers:
                    _show_peers(peers)
                elif peers == []:
                    _say("No peers. Choose 3 to add one.")
            elif choice == "3":
                _create_peer()
            elif choice == "4":
                _perform(["show-ca"])
            elif choice in {"5", "6", "7"}:
                name = _select_peer()
                if name:
                    command = {"5": "show-peer", "6": "show-client", "7": "remove-peer"}[choice]
                    if choice != "7" or _confirm("remove " + name):
                        if _perform([command, name]) and choice == "7":
                            _say("Peer removed.")
            elif choice == "8":
                _help()
            elif choice == "9":
                _web()
            else:
                _say("Unknown option. Use 0–9 or help.")
        except _Cancelled:
            _say("Cancelled.")
        except (EOFError, KeyboardInterrupt):
            _say("Bye.")
            return
        except FileNotFoundError:
            _say("Configuration or tool not found. Choose 1 to initialize; sudo must be installed.")
        except (OSError, ValueError) as exc:
            _say(f"Error: {exc}")

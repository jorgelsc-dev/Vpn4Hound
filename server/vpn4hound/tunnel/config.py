"""Configuración en JSON (0600). Directorio: $VPN4HOUND_HOME o /etc/vpn4hound."""
import ipaddress
import json
import os
import re
import shutil
import tempfile
import time
from pathlib import Path

from . import crypto

_PEER_NAME = re.compile(r"[a-zA-Z0-9_-]{1,64}\Z")
_CONFIG_NAME = re.compile(r"[a-zA-Z0-9_-]+\.json\Z")
_CLIENT_FIELDS = {"server", "server_public_key", "private_key", "address", "address6", "mtu", "full_tunnel", "iface", "dns",
                  "device_id", "credential_version", "issued_at", "expires_at", "revoked", "revocation_reason"}
_OPTIONAL_IDENTITY_FIELDS = {"address6", "device_id", "credential_version", "issued_at", "expires_at", "revoked", "revocation_reason"}


def validate_peer_name(name: str) -> str:
    if not isinstance(name, str) or not _PEER_NAME.fullmatch(name):
        raise ValueError("Invalid peer name: use 1–64 letters, numbers, - or _.")
    return name


def peer_path(name: str) -> Path:
    validate_peer_name(name)
    directory = home() / "peers"
    path = directory / f"{name}.json"
    # A valid name must not turn a symlink into an export of server.json or
    # a write/remove outside the configuration directory.
    if directory.is_symlink() or path.is_symlink():
        raise ValueError("Peer configuration does not allow symbolic links.")
    return path


def home() -> Path:
    return Path(os.environ.get("VPN4HOUND_HOME", "/etc/vpn4hound"))


def _write(path: Path, data: dict) -> None:
    path.parent.mkdir(parents=True, exist_ok=True, mode=0o700)
    fd, tmp_name = tempfile.mkstemp(prefix=f".{path.name}.", dir=path.parent)
    tmp = Path(tmp_name)
    try:
        with os.fdopen(fd, "w") as f:
            json.dump(data, f, indent=2)
            f.flush()
            os.fsync(f.fileno())
        os.replace(tmp, path)
    finally:
        tmp.unlink(missing_ok=True)


def load(name: str = "server.json") -> dict:
    if not isinstance(name, str) or not _CONFIG_NAME.fullmatch(name):
        raise ValueError("Invalid configuration name: use a JSON filename without a path.")
    if (home() / name).is_symlink():
        raise ValueError("Configuration does not allow symbolic links.")
    return json.loads((home() / name).read_text())


def validate_client(client: dict) -> dict:
    """Validate imported client JSON without echoing any of its credentials."""
    required = _CLIENT_FIELDS - {"dns", "full_tunnel"}
    try:
        if not isinstance(client, dict) or not required - _OPTIONAL_IDENTITY_FIELDS <= client.keys() or client.keys() - _CLIENT_FIELDS:
            raise ValueError
        validate_endpoint(client["server"])
        if not re.fullmatch(r"[a-zA-Z0-9_-][a-zA-Z0-9_.-]{0,14}", client["iface"]):
            raise ValueError
        if not isinstance(ipaddress.ip_interface(client["address"]), ipaddress.IPv4Interface):
            raise ValueError
        if "address6" in client and not isinstance(ipaddress.ip_interface(client["address6"]), ipaddress.IPv6Interface):
            raise ValueError
        if type(client["mtu"]) is not int or not 576 <= client["mtu"] <= 65535:
            raise ValueError
        if "full_tunnel" in client and type(client["full_tunnel"]) is not bool:
            raise ValueError
        dns = client.get("dns", [])
        if isinstance(dns, str):
            dns = [dns]
        if not isinstance(dns, list) or any(ipaddress.ip_address(value).version not in (4, 6) for value in dns):
            raise ValueError
        crypto.unb64(client["private_key"])
        crypto.unb64(client["server_public_key"])
        expected = crypto.device_id_from_public(crypto.public_from_private(client["private_key"]))
        if client.get("device_id", expected) != expected:
            raise ValueError
        if type(client.get("credential_version", 1)) is not int or client.get("credential_version", 1) < 1:
            raise ValueError
        if type(client.get("issued_at", 0)) is not int or type(client.get("expires_at", 0)) is not int:
            raise ValueError
        if client.get("expires_at", 0) and client["expires_at"] <= int(time.time()):
            raise ValueError
        if client.get("revoked", False) or not isinstance(client.get("revocation_reason", ""), str):
            raise ValueError
    except (ValueError, TypeError, AttributeError, KeyError):
        raise ValueError("Invalid client configuration: expected peer JSON, never server.json.") from None
    return client


def split_endpoint(endpoint: str) -> tuple[str, int]:
    """Split a DNS/IPv4 endpoint or a bracketed IPv6 endpoint."""
    if not isinstance(endpoint, str):
        raise ValueError
    if endpoint.startswith("["):
        match = re.fullmatch(r"\[([^]]+)]:(\d{1,5})", endpoint)
        if not match:
            raise ValueError
        host, raw_port = match.groups()
        if ipaddress.ip_address(host).version != 6:
            raise ValueError
    else:
        host, raw_port = endpoint.rsplit(":", 1)
        if not re.fullmatch(r"[a-zA-Z0-9._-]+", host):
            raise ValueError
    port = int(raw_port)
    if not 1 <= port <= 65535:
        raise ValueError
    return host, port


def validate_endpoint(endpoint: str, *, allow_unspecified: bool = False) -> str:
    try:
        host, _port = split_endpoint(endpoint)
        if host in ("0.0.0.0", "::") and not allow_unspecified:
            raise ValueError
    except (AttributeError, TypeError, ValueError):
        raise ValueError("Use server IP/domain:UDP-port or [IPv6]:UDP-port, e.g. 192.168.1.50:51821 or [2001:db8::1]:51821. No http:// or unspecified address.") from None
    return endpoint


def list_peers() -> list[dict]:
    """Only public peer identifiers, suitable for the interactive selector."""
    return [{"name": validate_peer_name(peer["name"]), "ip": str(ipaddress.IPv4Address(peer["ip"])),
             **({"ip6": str(ipaddress.IPv6Address(peer["ip6"]))} if peer.get("ip6") else {})}
            for peer in load()["peers"]]


def load_client(path: str | Path) -> dict:
    """An explicit import path may be absolute; its contents must be a client."""
    try:
        client = json.loads(Path(path).read_text())
    except (ValueError, UnicodeError):
        raise ValueError("Client file is not valid JSON.") from None
    return validate_client(client)


def export_peer(name: str) -> str:
    path = peer_path(name)
    server = load()
    peer = next((p for p in server["peers"] if p["name"] == name), None)
    if peer is None:
        raise ValueError(f"Peer {name!r} is not registered. Use Vpn4HoundServer list-peers, or run Vpn4HoundServer to add one.")
    client = load_client(path)
    if (client["server_public_key"] != server["public_key"]
            or crypto.public_from_private(client["private_key"]) != peer["public_key"]
            or str(ipaddress.ip_interface(client["address"]).ip) != peer["ip"]
            or ("ip6" in peer and str(ipaddress.ip_interface(client.get("address6", "::/128")).ip) != peer["ip6"])
            or client["private_key"] == server["private_key"]):
        raise ValueError("Peer file does not match this VPN server.")
    client["full_tunnel"] = True
    return json.dumps(client, indent=2) + "\n"


def init_server(listen: str = "0.0.0.0:51821", subnet: str = "10.77.0.0/24", force: bool = False,
                old_peers: str | None = None, subnet6: str | None = None) -> dict:
    """old_peers decides what happens to existing peer profiles (their private keys would be orphaned by a
    new server identity): "backup" moves them with the old server.json into a private backup-<time>/ directory,
    "discard" deletes them. Without a decision the init is refused and nothing changes."""
    path = home() / "server.json"
    if path.exists() and not force:
        raise FileExistsError(f"{path} already exists (use --force to replace)")
    # Validate everything before generating keys or touching server.json.
    listen = validate_endpoint(listen, allow_unspecified=True)
    try:
        net = ipaddress.IPv4Network(subnet)
    except (ValueError, TypeError):
        raise ValueError("Subnet must be IPv4 CIDR without host bits, e.g. 10.77.0.0/24.") from None
    if not 8 <= net.prefixlen <= 30:
        raise ValueError("Subnet must be between /8 and /30 to fit the server and clients.")
    net6 = None
    if subnet6 is not None:
        try:
            net6 = ipaddress.IPv6Network(subnet6)
        except (ValueError, TypeError):
            raise ValueError("subnet6 must be an IPv6 CIDR without host bits, e.g. fd00:77::/64.") from None
        if not 64 <= net6.prefixlen <= 126:
            raise ValueError("subnet6 must be between /64 and /126 to fit the server and clients.")
    if old_peers not in (None, "backup", "discard"):
        raise ValueError("old_peers must be 'backup' or 'discard'.")
    peers_dir = home() / "peers"
    if peers_dir.is_symlink():
        raise ValueError("Peer configuration does not allow symbolic links.")
    profiles = list(peers_dir.iterdir()) if peers_dir.is_dir() else []  # includes temp leftovers of a killed write
    if profiles and old_peers is None:
        raise ValueError(f"{len(profiles)} existing peer file(s) contain private keys that the new server identity "
                         "will not accept. Re-run init with --backup (move them and the old server.json to a private "
                         "backup directory) or --discard-peers (delete them).")
    priv, pub = crypto.generate_keypair()
    cfg = {"listen": listen, "subnet": str(net), "server_ip": str(net[1]), "iface": "vpn4h0",
           "mirror": "vpn4m0", "mtu": 1380, "private_key": priv, "public_key": pub, "peers": []}
    if net6:
        cfg.update({"subnet6": str(net6), "server_ip6": str(net6[1])})
    backup = None
    if profiles and old_peers == "backup":
        backup = home() / time.strftime("backup-%Y%m%dT%H%M%S")
        backup.mkdir(mode=0o700)
        if path.exists():
            shutil.copy2(path, backup / "server.json")  # copy: the old config stays until the new one is committed
        peers_dir.rename(backup / "peers")
    try:
        _write(path, cfg)
    except BaseException:
        if backup:
            (backup / "peers").rename(peers_dir)
            shutil.rmtree(backup)
        raise
    if old_peers == "discard":
        shutil.rmtree(peers_dir, ignore_errors=True)
    return cfg


def add_peer(name: str, endpoint: str, full_tunnel: bool = True) -> dict:
    """Crea el peer y devuelve (y guarda) su config de cliente. La clave privada del peer solo vive ahí."""
    path = peer_path(name)
    cfg = load()
    if any(p["name"] == name for p in cfg["peers"]):
        raise ValueError(f"Peer {name!r} already exists.")
    net = ipaddress.ip_network(cfg["subnet"])
    used = {p["ip"] for p in cfg["peers"]} | {cfg["server_ip"]}
    ip = next(str(h) for h in net.hosts() if str(h) not in used)
    net6 = ipaddress.IPv6Network(cfg["subnet6"]) if cfg.get("subnet6") else None
    used6 = {p["ip6"] for p in cfg["peers"] if p.get("ip6")} | ({cfg["server_ip6"]} if cfg.get("server_ip6") else set())
    ip6 = next((str(h) for h in net6.hosts() if str(h) not in used6), None) if net6 else None
    priv, pub = crypto.generate_keypair()
    issued = int(time.time())
    client = {"server": endpoint, "server_public_key": cfg["public_key"], "private_key": priv,
              "address": f"{ip}/{net.prefixlen}", "mtu": cfg["mtu"], "full_tunnel": True,
              "iface": "vpn4h1", "device_id": crypto.device_id_from_public(pub),
              "credential_version": 1, "issued_at": issued, "expires_at": 0}
    if ip6:
        client["address6"] = f"{ip6}/{net6.prefixlen}"
    if cfg.get("client_dns"):
        client["dns"] = cfg["client_dns"]
    validate_client(client)
    peer = {"name": name, "public_key": pub, "ip": ip, "device_id": crypto.device_id_from_public(pub),
            "credential_version": 1, "issued_at": issued, "expires_at": 0, "revoked": False}
    if ip6:
        peer["ip6"] = ip6
    cfg["peers"].append(peer)
    # Profile first: a crash in between leaves an unregistered (harmless) orphan that the next
    # add_peer overwrites; a registered peer without profile would be unexportable.
    try:
        _write(path, client)
        _write(home() / "server.json", cfg)
    except BaseException:
        path.unlink(missing_ok=True)
        raise
    return client


def remove_peer(name: str) -> None:
    path = peer_path(name)
    original = load()
    cfg = {**original, "peers": [p for p in original["peers"] if p["name"] != name]}
    # Revoke first (server.json is authoritative); a crash before unlink leaves an orphan profile
    # that calling remove_peer again (or add_peer with the same name) cleans up.
    _write(home() / "server.json", cfg)
    try:
        path.unlink(missing_ok=True)
    except BaseException:
        _write(home() / "server.json", original)
        raise


def revoke_peer(name: str, reason: str = "operator") -> None:
    """Disable a credential while retaining an auditable peer record and profile."""
    if not isinstance(reason, str) or not 1 <= len(reason) <= 200:
        raise ValueError("Revocation reason must contain 1–200 characters.")
    original = load()
    found = False
    peers = []
    for peer in original["peers"]:
        if peer["name"] == name:
            found = True
            peer = {**peer, "revoked": True, "revocation_reason": reason}
        peers.append(peer)
    if not found:
        raise ValueError(f"Peer {name!r} is not registered.")
    _write(home() / "server.json", {**original, "peers": peers})


def rotate_peer(name: str, grace: int = 300) -> dict:
    """Issue a new device key while retaining the previous public key briefly."""
    if type(grace) is not int or not 60 <= grace <= 86400:
        raise ValueError("Rotation grace must be between 60 and 86400 seconds.")
    path = peer_path(name)
    original = load()
    peer = next((item for item in original["peers"] if item["name"] == name), None)
    if peer is None:
        raise ValueError(f"Peer {name!r} is not registered.")
    old_client = load_client(path)
    now = int(time.time())
    priv, pub = crypto.generate_keypair()
    version = int(peer.get("credential_version", 1)) + 1
    previous = list(peer.get("previous_public_keys", []))
    if peer["public_key"] not in previous:
        previous.append(peer["public_key"])
    previous = previous[-2:]
    new_client = {**old_client, "private_key": priv, "device_id": crypto.device_id_from_public(pub),
                  "credential_version": version, "issued_at": now, "revoked": False,
                  "revocation_reason": ""}
    config_peers = []
    for item in original["peers"]:
        if item["name"] != name:
            config_peers.append(item)
            continue
        config_peers.append({**item, "public_key": pub, "device_id": new_client["device_id"],
                             "credential_version": version, "issued_at": now, "revoked": False,
                             "revocation_reason": "", "previous_public_keys": previous,
                             "previous_expires_at": now + grace})
    updated = {**original, "peers": config_peers}
    try:
        _write(path, new_client)
        _write(home() / "server.json", updated)
    except BaseException:
        _write(path, old_client)
        raise
    return new_client

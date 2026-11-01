"""Load a peer profile from a local file or explicitly supplied secure URL."""
import ipaddress
import json
import os
from pathlib import Path
import re
import shlex
import stat
import time
from urllib.parse import urlsplit
from urllib.request import HTTPRedirectHandler, build_opener

from . import crypto

FIELDS = {"server", "server_public_key", "private_key", "address", "mtu", "full_tunnel", "iface", "dns",
          "address6", "device_id", "credential_version", "issued_at", "expires_at", "revoked", "revocation_reason"}
OPTIONAL_IDENTITY_FIELDS = {"address6", "device_id", "credential_version", "issued_at", "expires_at", "revoked", "revocation_reason"}


def _url(value, https_only=False):
    parsed = urlsplit(value)
    if https_only and parsed.scheme != "https":
        raise ValueError("An HTTPS peer URL must stay on HTTPS across redirects.")
    if parsed.scheme not in {"http", "https"} or parsed.username or parsed.password:
        raise ValueError("Use an HTTPS peer URL without embedded credentials.")
    if parsed.scheme == "http" and parsed.hostname not in {"127.0.0.1", "localhost"}:
        raise ValueError("Use HTTPS for remote peer URLs, or transfer the JSON file securely.")
    return value


class _Redirects(HTTPRedirectHandler):
    max_redirections = 3

    def __init__(self, https_only=False):
        self.https_only = https_only

    def redirect_request(self, request, response, code, message, headers, newurl):
        _url(newurl, self.https_only)
        return super().redirect_request(request, response, code, message, headers, newurl)


def _read_private_file(source):
    path = Path(source).expanduser()
    # O_NONBLOCK keeps a FIFO from hanging the open; checks run on the opened descriptor (no TOCTOU).
    descriptor = os.open(path, os.O_RDONLY | os.O_NONBLOCK | os.O_NOCTTY)
    try:
        info = os.fstat(descriptor)
        if not stat.S_ISREG(info.st_mode):
            raise ValueError("Peer profile must be a regular file.")
        if info.st_uid not in _owners():
            raise ValueError("Peer profile must be owned by you or root.")
        if info.st_mode & 0o077:
            raise ValueError(f"Peer profile is accessible to other users; run: chmod 600 {shlex.quote(str(path))}")
        stream = os.fdopen(descriptor, "rb")
    except BaseException:
        os.close(descriptor)
        raise
    with stream:
        return stream.read(65537)


def _owners():
    owners = {0, os.geteuid()}
    # Under sudo the invoking user still owns the file; SUDO_UID is only trusted when we are root.
    if os.geteuid() == 0 and os.environ.get("SUDO_UID", "").isdigit():
        owners.add(int(os.environ["SUDO_UID"]))
    return owners


def validate(client):
    try:
        if not isinstance(client, dict) or not FIELDS - {"dns", "full_tunnel"} - OPTIONAL_IDENTITY_FIELDS <= client.keys() or client.keys() - FIELDS:
            raise ValueError
        host, port = client["server"].rsplit(":", 1)
        if host.startswith("[") and host.endswith("]"):
            host = host[1:-1]
            valid_host = isinstance(ipaddress.ip_address(host), ipaddress.IPv6Address)
        else:
            valid_host = bool(re.fullmatch(r"[a-zA-Z0-9._-]+", host)) and host != "0.0.0.0"
        if not valid_host or not port.isdigit() or not 1 <= int(port) <= 65535:
            raise ValueError
        if not re.fullmatch(r"[a-zA-Z0-9_-][a-zA-Z0-9_.-]{0,14}", client["iface"]):
            raise ValueError
        interface = ipaddress.ip_interface(client["address"])
        network = interface.network
        # Same /8-/30 range the server allows for its subnet; the host must be assignable inside it.
        if (not isinstance(interface, ipaddress.IPv4Interface) or not 8 <= network.prefixlen <= 30
                or interface.ip in (network.network_address, network.broadcast_address)
                or interface.ip.is_unspecified or interface.ip.is_loopback or interface.ip.is_multicast
                or interface.ip.is_link_local or interface.ip.is_reserved):
            raise ValueError
        if "address6" in client:
            interface6 = ipaddress.ip_interface(client["address6"])
            if (not isinstance(interface6, ipaddress.IPv6Interface) or not 64 <= interface6.network.prefixlen <= 126
                    or interface6.ip.is_unspecified or interface6.ip.is_loopback or interface6.ip.is_multicast
                    or interface6.ip.is_link_local or interface6.ip.is_reserved):
                raise ValueError
        # 9000 is the server's own limit; each packet gains crypto.OVERHEAD bytes, far below the UDP maximum.
        if type(client["mtu"]) is not int or not 576 <= client["mtu"] <= 9000:
            raise ValueError
        if "full_tunnel" in client and type(client["full_tunnel"]) is not bool:
            raise ValueError
        crypto.unb64(client["private_key"])
        crypto.unb64(client["server_public_key"])
        expected_device = crypto.device_id(client["private_key"])
        device_id = client.get("device_id", expected_device)
        if not isinstance(device_id, str) or device_id != expected_device:
            raise ValueError
        version = client.get("credential_version", 1)
        issued = client.get("issued_at", 0)
        expires = client.get("expires_at", 0)
        if type(version) is not int or version < 1 or type(issued) is not int or issued < 0 or type(expires) is not int or expires < 0:
            raise ValueError
        now = int(time.time())
        if issued and issued > now + 120 or expires and expires <= now or expires and issued and expires <= issued:
            raise ValueError
        if "revoked" in client and type(client["revoked"]) is not bool:
            raise ValueError
        if client.get("revoked", False):
            raise ValueError
        if "revocation_reason" in client and not isinstance(client["revocation_reason"], str):
            raise ValueError
        dns = client.get("dns", [])
        if isinstance(dns, str):
            dns = [dns]
        # At most 4 resolvers, as the server allows; they must be reachable through the tunnel.
        if not isinstance(dns, list) or len(dns) > 4 or any(type(item) is not str for item in dns):
            raise ValueError
        for item in map(ipaddress.ip_address, dns):
            if item.is_unspecified or item.is_loopback or item.is_multicast or item.is_reserved or item.is_link_local:
                raise ValueError
    except (ValueError, TypeError, AttributeError, KeyError):
        raise ValueError("Invalid peer JSON. Download a client profile from the server; never use server.json.") from None
    return {**client, "full_tunnel": True, "device_id": client.get("device_id", crypto.device_id(client["private_key"])),
            "credential_version": client.get("credential_version", 1), "issued_at": client.get("issued_at", 0),
            "expires_at": client.get("expires_at", 0)}


def load(source):
    if source.startswith(("https://", "http://")):
        https_only = source.startswith("https://")  # local HTTP is allowed only as the initial origin
        with build_opener(_Redirects(https_only)).open(_url(source), timeout=15) as response:
            _url(response.url, https_only)
            content = response.read(65537)
    else:
        content = _read_private_file(source)
    try:
        if len(content) > 65536:
            raise ValueError
        return validate(json.loads(content))
    except (ValueError, UnicodeError):
        raise ValueError("Invalid peer file: expected client JSON, at most 64 KiB.") from None

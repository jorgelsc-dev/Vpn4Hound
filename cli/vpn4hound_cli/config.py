"""Load a peer profile from a local file or explicitly supplied secure URL."""
import ipaddress
import json
from pathlib import Path
import re
from urllib.parse import urlsplit
from urllib.request import HTTPRedirectHandler, build_opener

from . import crypto

FIELDS = {"server", "server_public_key", "private_key", "address", "mtu", "full_tunnel", "iface", "dns"}


def _url(value):
    parsed = urlsplit(value)
    if parsed.scheme not in {"http", "https"} or parsed.username or parsed.password:
        raise ValueError("Use an HTTPS peer URL without embedded credentials.")
    if parsed.scheme == "http" and parsed.hostname not in {"127.0.0.1", "localhost"}:
        raise ValueError("Use HTTPS for remote peer URLs, or transfer the JSON file securely.")
    return value


class _Redirects(HTTPRedirectHandler):
    def redirect_request(self, request, response, code, message, headers, newurl):
        _url(newurl)
        return super().redirect_request(request, response, code, message, headers, newurl)


def validate(client):
    try:
        if not isinstance(client, dict) or not FIELDS - {"dns", "full_tunnel"} <= client.keys() or client.keys() - FIELDS:
            raise ValueError
        host, port = client["server"].rsplit(":", 1)
        if not re.fullmatch(r"[a-zA-Z0-9._-]+", host) or host == "0.0.0.0" or not port.isdigit() or not 1 <= int(port) <= 65535:
            raise ValueError
        if not re.fullmatch(r"[a-zA-Z0-9_-][a-zA-Z0-9_.-]{0,14}", client["iface"]):
            raise ValueError
        if not isinstance(ipaddress.ip_interface(client["address"]), ipaddress.IPv4Interface):
            raise ValueError
        if type(client["mtu"]) is not int or not 576 <= client["mtu"] <= 65535:
            raise ValueError
        if "full_tunnel" in client and type(client["full_tunnel"]) is not bool:
            raise ValueError
        crypto.unb64(client["private_key"])
        crypto.unb64(client["server_public_key"])
        dns = client.get("dns", [])
        if isinstance(dns, str):
            dns = [dns]
        if not isinstance(dns, list) or any(not isinstance(ipaddress.ip_address(item), ipaddress.IPv4Address) for item in dns):
            raise ValueError
    except (ValueError, TypeError, AttributeError, KeyError):
        raise ValueError("Invalid peer JSON. Download a client profile from the server; never use server.json.") from None
    return {**client, "full_tunnel": True}


def load(source):
    if source.startswith(("https://", "http://")):
        with build_opener(_Redirects()).open(_url(source), timeout=15) as response:
            _url(response.url)
            content = response.read(65537)
    else:
        with Path(source).expanduser().open("rb") as stream:
            content = stream.read(65537)
    try:
        if len(content) > 65536:
            raise ValueError
        return validate(json.loads(content))
    except (ValueError, UnicodeError):
        raise ValueError("Invalid peer file: expected client JSON, at most 64 KiB.") from None

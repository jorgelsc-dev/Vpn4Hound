"""Minimal launch: enter a peer profile and connect in full-tunnel mode."""
import argparse
import logging
import os
from pathlib import Path
import sys

from . import config


def main(argv=None):
    parser = argparse.ArgumentParser(prog="Vpn4HoundCli", description="Connect with a peer JSON file or URL. Full IPv4 tunnel by default; IPv6 blocked while active.")
    parser.add_argument("peer", nargs="?", help="client JSON path or HTTPS URL from the server")
    parser.add_argument("--socks", action="store_true", help="optional isolated application SOCKS mode; reports proxyPort")
    parser.add_argument("-v", "--verbose", action="store_true")
    args = parser.parse_args(argv)
    try:
        source = args.peer or input("[peer file or URL] > ").strip()
        if not source:
            parser.error("Provide the downloaded peer JSON path or URL. A server IP alone has no client keys.")
        if not source.startswith(("http://", "https://")):
            source = str(Path(source).expanduser().absolute())
        profile = config.load(source)
        if os.geteuid() != 0:
            command = ["sudo", "--", sys.executable, "-m", "vpn4hound_cli.cli", source,
                       *(["--socks"] if args.socks else []), *(["-v"] if args.verbose else [])]
            print("Requesting sudo for the VPN…", file=sys.stderr, flush=True)
            os.execvp("sudo", command)
            return
        logging.basicConfig(level=logging.DEBUG if args.verbose else logging.INFO, format="%(message)s")
        print(f"Server: {profile['server']} | {'isolated SOCKS' if args.socks else 'full IPv4 tunnel; IPv6 blocked'}", flush=True)
        if args.socks:
            from .browser_client import connect_browser
            connect_browser(profile)
        else:
            from .client import connect
            connect(profile)
    except (EOFError, KeyboardInterrupt):
        return
    except (OSError, ValueError, RuntimeError) as exc:
        parser.exit(1, f"error: {exc}\n")


if __name__ == "__main__":
    main()

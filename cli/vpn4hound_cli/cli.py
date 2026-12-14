"""Minimal launch: enter a peer profile and connect in full-tunnel mode."""
import argparse
import logging
import os
from pathlib import Path
import sys

from . import config, telemetry, updates

PACKAGE = "vpn4hound-cli"


def _version() -> str:
    return updates.current(PACKAGE)


def _update(check_only: bool) -> int:
    status = updates.check(_version(), PACKAGE)
    if status.get("error"):
        print(f"Update check failed: {status['error']}", file=sys.stderr)
        return 1
    if not status["available"]:
        print(f"Vpn4HoundCli {status['current']} is up to date (latest release {status['latest']}).")
        return 0
    print(f"Vpn4HoundCli {status['latest']} is available (installed {status['current']}): {status['releaseUrl']}")
    if check_only:
        return 0
    if not status["installable"]:
        print(status["reason"], file=sys.stderr)
        return 1
    if os.geteuid() != 0:
        print("Requesting sudo to install the update…", file=sys.stderr, flush=True)
        os.execvp("sudo", ["sudo", "--", sys.executable, "-I", "-m", "vpn4hound_cli.cli", "--update"])
    path = updates.download(PACKAGE, status["latest"])
    try:
        updates.install(path)
    finally:
        import shutil
        shutil.rmtree(path.parent, ignore_errors=True)
    print(f"Updated to {status['latest']}.")
    return 0


def _notice() -> None:
    """One line when a newer release exists; interactive terminals only, 3 s at most, silent on failure."""
    if os.environ.get("VPN4HOUND_NO_UPDATE_CHECK") or not sys.stderr.isatty():
        return
    status = updates.check(_version(), PACKAGE, timeout=3)
    if status["available"]:
        hint = "sudo Vpn4HoundCli --update" if status["installable"] else status["releaseUrl"]
        print(f"Update available: Vpn4HoundCli {status['latest']} (installed {status['current']}): {hint}", file=sys.stderr, flush=True)


def main(argv=None):
    parser = argparse.ArgumentParser(prog="Vpn4HoundCli", description="Connect with a peer JSON file or URL. IPv4-only profiles block IPv6; dual-stack profiles need a compatible server gateway.")
    parser.add_argument("peer", nargs="?", help="client JSON path or HTTPS URL from the server")
    parser.add_argument("--socks", action="store_true", help="optional isolated application SOCKS mode; reports proxyPort")
    parser.add_argument("--protocol", type=int, choices=(1, 2), default=2, help="wire protocol generation (1 disables control-plane negotiation)")
    parser.add_argument("-v", "--verbose", action="store_true")
    parser.add_argument("--version", action="version", version=f"%(prog)s {_version()}")
    parser.add_argument("--check-update", action="store_true", help="show whether a newer release exists and exit")
    parser.add_argument("--update", action="store_true", help="install the latest release (.deb installs; asks for sudo)")
    parser.add_argument("--no-update-check", action="store_true", help="skip the release check at start (also VPN4HOUND_NO_UPDATE_CHECK=1)")
    args = parser.parse_args(argv)
    if args.check_update or args.update:
        try:
            return _update(check_only=args.check_update)
        except updates.UpdateError as exc:
            parser.exit(1, f"error: {exc}\n")
    if not args.no_update_check and os.geteuid() != 0:
        _notice()  # before sudo and before any route changes: a direct, unprivileged HTTPS request
    try:
        source = args.peer or input("[peer file or URL] > ").strip()
        if not source:
            parser.error("Provide the downloaded peer JSON path or URL. A server IP alone has no client keys.")
        if not source.startswith(("http://", "https://")):
            source = str(Path(source).expanduser().absolute())
        profile = config.load(source)
        if os.geteuid() != 0:
            command = ["sudo", "--", sys.executable, "-I", "-m", "vpn4hound_cli.cli", source,
                       *(["--socks"] if args.socks else []),
                       *(["--protocol", str(args.protocol)] if args.protocol != 2 else []),
                       *(["-v"] if args.verbose else []), "--no-update-check"]
            print("Requesting sudo for the VPN…", file=sys.stderr, flush=True)
            os.execvp("sudo", command)
            return
        telemetry.install_logging(logging.DEBUG if args.verbose else logging.INFO)
        profile["_protocol"] = args.protocol
        mode = ("isolated SOCKS" if args.socks else
                "full dual-stack tunnel (server IPv6 egress required)" if profile.get("address6") else
                "full IPv4 tunnel; IPv6 blocked")
        print(f"Server: {profile['server']} | {mode}", flush=True)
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
    sys.exit(main())

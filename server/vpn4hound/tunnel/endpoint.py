"""Public endpoint hints, without sending packets or changing the network."""
import ipaddress
import socket


def endpoint_suggestion(server: dict) -> dict:
    host, _, port = str(server.get("listen", "0.0.0.0:51821")).rpartition(":")
    source = "listen"
    if host in ("", "0.0.0.0"):
        host, source = "", "lan"
        try:
            with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as probe:
                # UDP connect only asks the kernel which local source to use.
                probe.connect(("192.0.2.1", 9))
                candidate = ipaddress.IPv4Address(probe.getsockname()[0])
                if not (candidate.is_loopback or candidate.is_unspecified or candidate.is_multicast):
                    host = str(candidate)
        except (OSError, ValueError):
            pass
    port_number = int(port) if port.isdigit() else 51821
    return {"suggestedHost": host, "suggestedPort": port_number if 1 <= port_number <= 65535 else 51821,
            "addressSource": source}

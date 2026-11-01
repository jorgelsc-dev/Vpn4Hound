"""Legacy credential export protocol, retained for CLI compatibility."""
import re

from .tunnel import config
from .tunnel.endpoint import endpoint_suggestion

_ENDPOINT = re.compile(r"[a-zA-Z0-9._-]+:([0-9]{1,5})\Z")


def export_credentials(kind: str, name: str = "", endpoint: str = "", create: bool = False) -> dict:
    if kind == "ca":
        from .mitm.ca import public_pem
        return {"ok": True, "filename": "vpn4hound-ca.pem", "content": public_pem(config.home() / "mitm").decode("ascii")}
    if kind != "peer":
        raise ValueError("tipo de exportación desconocido")
    if name:
        config.validate_peer_name(name)
    server = config.load()
    names = []
    for peer in server["peers"]:
        try:
            names.append(config.validate_peer_name(peer["name"]))
        except ValueError:
            continue
    if not name and len(names) == 1:
        name = names[0]
    if not name:
        return {"ok": False, "code": "choose_peer" if names else "no_peers", "peers": names,
                "message": "Selecciona el peer que quieres exportar." if names else "Todavía no hay peers. Confirma la dirección del servidor y crea el primero.",
                **endpoint_suggestion(server)}
    created = False
    if name not in names:
        if not create:
            return {"ok": False, "code": "no_peers", "peers": names, "message": "Ese peer no existe. Indica su endpoint para crearlo."}
        match = _ENDPOINT.fullmatch(endpoint)
        if not match or not 1 <= int(match[1]) <= 65535 or endpoint.startswith("0.0.0.0:"):
            raise ValueError("Indica una dirección de servidor válida en formato host:puerto.")
        config.add_peer(name, endpoint)
        created = True
    # Return the existing client key. Never rotate keys just to export again.
    content = config.export_peer(name)
    return {"ok": True, "filename": f"vpn4hound-{name}.json", "content": content, "created": created}

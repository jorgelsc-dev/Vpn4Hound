"""Serve the separately built web dashboard without any Electron dependency."""
import mimetypes
import os
from pathlib import Path
from urllib.parse import quote

from wsbuilder import Response


def dashboard_dist() -> Path:
    default = Path(__file__).resolve().parents[2] / "dashboard" / "frontend" / "dist"
    return Path(os.environ.get("VPN4HOUND_DASHBOARD_DIST", str(default))).expanduser().resolve()


def register_dashboard(app, directory: Path | None = None) -> None:
    root = (directory or dashboard_dist()).resolve()

    def serve_file(request, relative):
        path = (root / relative).resolve()
        if not path.is_relative_to(root) or not path.is_file():
            if relative == "index.html":
                return Response.text("Dashboard no compilado: se espera dashboard/frontend/dist/index.html.", status=503)
            return Response.text("Not Found", status=404)
        body = path.read_bytes()
        content_type = mimetypes.guess_type(path.name)[0] or "application/octet-stream"
        return Response(200, body=b"" if request.method == "HEAD" else body, headers={
            "Content-Type": content_type,
            "Content-Length": str(len(body)),
            "Cache-Control": "no-cache",
            "X-Content-Type-Options": "nosniff",
        })

    app.view("/", methods=("GET", "HEAD"))(lambda request: serve_file(request, "index.html"))
    # The Vue router uses hash history. Register only built public files,
    # never a filesystem catch-all that could expose source or credentials.
    for path in sorted(root.rglob("*")):
        relative = path.relative_to(root)
        if (not path.is_file() or not path.resolve().is_relative_to(root)
                or any(part.startswith(".") for part in relative.parts)
                or relative.parts[0] in {"api", "ws", "docs", "docs.json", "realtime"}):
            continue
        route = "/" + quote(relative.as_posix())
        app.view(route, methods=("GET", "HEAD"))(
            lambda request, name=relative: serve_file(request, name)
        )

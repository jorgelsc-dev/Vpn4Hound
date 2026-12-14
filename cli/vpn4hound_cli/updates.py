"""Update check and in-place upgrade from the project's GitHub Releases (same file in server and cli).

Only installations from the .deb (a private venv under /opt/<package>) can upgrade themselves:
the new .deb is downloaded over HTTPS, its size and SHA-256 are checked against the release's
SHA256SUMS and its control fields against the expected package/version, then `apt-get install`
replaces it. Integrity rests on GitHub (HTTPS + the release's checksums); a compromised release
account is outside what this check can detect.
"""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import ssl
import subprocess
import sys
import tempfile
import urllib.request

REPOSITORY = "jorgelsc-dev/Vpn4Hound"
LATEST = f"https://api.github.com/repos/{REPOSITORY}/releases/latest"
ALLOWED_HOSTS = ("https://github.com/", "https://objects.githubusercontent.com/",
                 "https://release-assets.githubusercontent.com/", "https://api.github.com/")
MAX_DEB = 200 * 1024 * 1024
VERSION = re.compile(r"v?(\d+)\.(\d+)\.(\d+)")


class UpdateError(Exception):
    pass


def parse(version: str) -> tuple[int, int, int] | None:
    match = VERSION.fullmatch(version or "")
    return tuple(int(part) for part in match.groups()) if match else None


def installed_from_package(package: str) -> bool:
    """True when this interpreter is the .deb's private venv (/opt/<package>/venv-X.Y.Z)."""
    return Path(sys.prefix).resolve().parent == Path("/opt") / package


def _get(url: str, limit: int, timeout: float) -> bytes:
    if not url.startswith(ALLOWED_HOSTS):
        raise UpdateError(f"refusing download outside GitHub: {url[:80]}")
    request = urllib.request.Request(url, headers={"User-Agent": "vpn4hound-updater", "Accept": "application/vnd.github+json"
                                                   if url.startswith("https://api.github.com/") else "application/octet-stream"})
    try:
        with urllib.request.urlopen(request, timeout=timeout, context=ssl.create_default_context()) as response:
            if not response.geturl().startswith(ALLOWED_HOSTS):  # redirects must stay on GitHub over HTTPS
                raise UpdateError("download redirected outside GitHub")
            data = response.read(limit + 1)
    except OSError as exc:
        raise UpdateError(f"cannot reach GitHub: {getattr(exc, 'reason', exc)}") from exc
    if len(data) > limit:
        raise UpdateError("response larger than expected")
    return data


def latest(timeout: float = 5) -> dict:
    try:
        release = json.loads(_get(LATEST, 1024 * 1024, timeout))
    except ValueError as exc:
        raise UpdateError("invalid release metadata") from exc
    tag = release.get("tag_name", "")
    if not parse(tag):
        raise UpdateError(f"latest release tag is not vX.Y.Z: {tag!r}")
    assets = {asset["name"]: {"url": asset["browser_download_url"], "size": asset["size"]}
              for asset in release.get("assets", []) if isinstance(asset, dict) and "name" in asset}
    return {"version": tag.lstrip("v"), "url": release.get("html_url", ""), "published": release.get("published_at", ""),
            "notes": (release.get("body") or "")[:6000], "assets": assets}


def check(current: str, package: str, timeout: float = 5) -> dict:
    """What the UI shows: never raises; `error` explains a failed check."""
    result = {"current": current, "latest": None, "available": False, "installable": False, "reason": "",
              "releaseUrl": "", "notes": "", "package": package}
    try:
        release = latest(timeout)
    except UpdateError as exc:
        result["error"] = str(exc)
        return result
    result.update(latest=release["version"], releaseUrl=release["url"], notes=release["notes"], published=release["published"])
    if not parse(current):
        result["reason"] = "Running from a source checkout: update with git pull."
        return result
    result["available"] = parse(release["version"]) > parse(current)
    asset = f"{package}_{release['version']}_amd64.deb"
    if not installed_from_package(package):
        result["reason"] = "Not installed from the .deb package: download it from the release page."
    elif platform.machine() not in ("x86_64", "AMD64"):
        result["reason"] = "Packages are built for x86_64 only."
    elif result["available"] and (asset not in release["assets"] or "SHA256SUMS" not in release["assets"]):
        result["reason"] = "The release does not carry this package and its checksums."
    elif not shutil.which("apt-get"):
        result["reason"] = "apt-get is required to install the package."
    else:
        result["installable"] = result["available"]
    return result


def download(package: str, version: str, timeout: float = 60) -> Path:
    """Verified .deb in a private temporary directory (caller removes its parent)."""
    release = latest(timeout)
    if release["version"] != version:
        raise UpdateError(f"the latest release is now {release['version']}, not {version}; check again")
    name = f"{package}_{version}_amd64.deb"
    asset, sums = release["assets"].get(name), release["assets"].get("SHA256SUMS")
    if not asset or not sums:
        raise UpdateError("the release does not carry this package and its checksums")
    expected = None
    for line in _get(sums["url"], 64 * 1024, timeout).decode("utf-8", "replace").splitlines():
        digest, _, filename = line.strip().partition("  ")
        if filename.lstrip("*") == name and re.fullmatch(r"[0-9a-f]{64}", digest):
            expected = digest
    if not expected:
        raise UpdateError(f"{name} is not listed in SHA256SUMS")
    if not 0 < asset["size"] <= MAX_DEB:
        raise UpdateError("unexpected package size")
    data = _get(asset["url"], asset["size"], timeout)
    if len(data) != asset["size"] or hashlib.sha256(data).hexdigest() != expected:
        raise UpdateError("checksum mismatch: the download was not installed")
    folder = Path(tempfile.mkdtemp(prefix="vpn4hound-update-"))
    os.chmod(folder, 0o755)  # apt's sandbox user must be able to read the file
    path = folder / name
    path.write_bytes(data)
    control = subprocess.run(["dpkg-deb", "-f", str(path), "Package", "Version"], capture_output=True, text=True, check=False).stdout
    fields = dict(line.split(": ", 1) for line in control.splitlines() if ": " in line)
    if (fields.get("Package"), fields.get("Version")) != (package, version):
        shutil.rmtree(folder, ignore_errors=True)
        raise UpdateError("the package's control fields do not match the release")
    return path


def install(path: Path, timeout: float = 900) -> str:
    """apt-get install of a verified .deb; requires root. Returns the tail of apt's output."""
    if os.geteuid() != 0:
        raise UpdateError("installing an update requires root")
    env = {**os.environ, "DEBIAN_FRONTEND": "noninteractive"}
    try:
        done = subprocess.run(["apt-get", "install", "-y", "--no-install-recommends", str(path.resolve())],
                              capture_output=True, text=True, timeout=timeout, env=env, check=False)
    except subprocess.TimeoutExpired as exc:
        raise UpdateError("apt-get did not finish in time") from exc
    output = (done.stdout + done.stderr).strip()[-3000:]
    if done.returncode:
        raise UpdateError(f"apt-get failed ({done.returncode}): {output[-600:]}")
    return output


def current(distribution: str) -> str:
    from importlib.metadata import PackageNotFoundError, version
    try:
        return version(distribution)
    except PackageNotFoundError:
        return "dev"

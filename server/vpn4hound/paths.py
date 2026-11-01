"""Shared packet datastore resolution for the writer, web reader and diagnostics."""
import os
from pathlib import Path
import pwd


def packet_db():
    explicit = os.environ.get("SNIFF4HOUND_DB_PATH", "")
    if explicit and Path(explicit).is_absolute():
        return Path(explicit)
    data = os.environ.get("SNIFF4HOUND_DATA_DIR")
    if data:
        return (Path(data) / (explicit or "Vpn4hound.db")).expanduser().absolute()
    base = os.environ.get("XDG_DATA_HOME")
    uid = (os.environ.get("SNIFF4HOUND_INVOKING_UID") or os.environ.get("SUDO_UID") or os.environ.get("VPN4HOUND_UID"))
    if not base:
        home = Path(pwd.getpwuid(int(uid)).pw_dir) if uid and uid.isdigit() else Path.home()
        base = home / ".local/share"
    return (Path(base) / "vpn4hound" / (explicit or "Vpn4hound.db")).expanduser().absolute()

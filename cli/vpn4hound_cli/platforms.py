"""Platform capability boundary for privileged VPN operations."""
import sys


class PlatformError(RuntimeError):
    pass


class Adapter:
    name = "unsupported"
    full_tunnel = False
    socks = False

    def require(self, feature: str) -> None:
        if not getattr(self, feature, False):
            raise PlatformError(f"{feature} is not supported on {self.name}; no host resources were changed")


class LinuxAdapter(Adapter):
    name = "linux"
    full_tunnel = True
    socks = True


class WindowsAdapter(Adapter):
    name = "windows"


def current() -> Adapter:
    if sys.platform.startswith("linux"):
        return LinuxAdapter()
    if sys.platform == "win32":
        return WindowsAdapter()
    return Adapter()


def require(feature: str) -> Adapter:
    adapter = current()
    adapter.require(feature)
    return adapter

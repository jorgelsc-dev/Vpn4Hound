import errno
import struct

import pytest

from vpn4hound_cli import tun

IFF_TUN_EXCL = 0x8000
IFF_PERSIST = 0x0800


@pytest.fixture
def fake(monkeypatch):
    calls = {"ioctl": [], "sh": [], "closed": []}
    monkeypatch.setattr(tun.os, "open", lambda *_args: 77)
    monkeypatch.setattr(tun.os, "close", calls["closed"].append)
    monkeypatch.setattr(tun.fcntl, "ioctl", lambda fd, request, arg: calls["ioctl"].append(arg))
    monkeypatch.setattr(tun.netlink, "add_address", lambda *args: calls["sh"].append(("addr", *args)))
    monkeypatch.setattr(tun.netlink, "set_link", lambda *args, **kwargs: calls["sh"].append(("link", *args, kwargs.get("mtu"))))
    return calls


def test_tun_is_created_exclusive_and_not_persistent(fake):
    assert tun.open_tun("vpn4h1", "10.77.0.2/24", 1380) == 77
    assert fake["sh"] == [("addr", "vpn4h1", "10.77.0.2/24"), ("link", "vpn4h1", 1380)]
    _name, flags = struct.unpack("16sH", fake["ioctl"][0])
    assert flags & IFF_TUN_EXCL and not flags & IFF_PERSIST
    assert fake["closed"] == []


def test_existing_interface_is_not_touched(fake, monkeypatch):
    def busy(*_args):
        raise OSError(errno.EBUSY, "Device or resource busy")

    monkeypatch.setattr(tun.fcntl, "ioctl", busy)
    with pytest.raises(RuntimeError, match="already exists"):
        tun.open_tun("vpn4h1", "10.77.0.2/24", 1380)
    assert fake["sh"] == [] and fake["closed"] == [77]


def test_failure_after_creation_closes_descriptor_to_destroy_own_tun(fake, monkeypatch):
    def fail(*args, **kwargs):
        fake["sh"].append(("link", *args, kwargs.get("mtu")))
        raise RuntimeError("simulated link failure")

    monkeypatch.setattr(tun.netlink, "set_link", fail)
    with pytest.raises(RuntimeError, match="simulated"):
        tun.open_tun("vpn4h1", "10.77.0.2/24", 1380)
    assert fake["closed"] == [77]
    assert all("vpn4h1" in args for args in fake["sh"])

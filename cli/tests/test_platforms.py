from vpn4hound_cli import platforms


def test_linux_adapter_exposes_only_implemented_features(monkeypatch):
    monkeypatch.setattr(platforms.sys, "platform", "linux")
    adapter = platforms.current()
    assert adapter.name == "linux" and adapter.full_tunnel and adapter.socks


def test_windows_backend_fails_before_host_changes(monkeypatch):
    monkeypatch.setattr(platforms.sys, "platform", "win32")
    adapter = platforms.current()
    assert adapter.name == "windows"
    try:
        adapter.require("full_tunnel")
    except platforms.PlatformError as exc:
        assert "no host resources were changed" in str(exc)
    else:
        raise AssertionError("unsupported Windows backend must fail closed")

"""Keep process diagnostics and runtime probes away from live server state."""
import pytest


@pytest.fixture(autouse=True)
def temporary_server_state(tmp_path, monkeypatch):
    monkeypatch.setenv("VPN4HOUND_HOME", str(tmp_path / "server-config"))
    monkeypatch.setenv("VPN4HOUND_RUN", str(tmp_path / "server-run"))
    monkeypatch.setenv("VPN4HOUND_DATA", str(tmp_path / "server-data"))

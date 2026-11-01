"""docs/wsbuilder_matrix.md was audited against one WSBuilder version; an upgrade must re-review it."""
import importlib.metadata
import importlib.util
import re
from pathlib import Path

import pytest

MATRIX = Path(__file__).resolve().parents[1] / "docs/wsbuilder_matrix.md"


def test_matrix_states_the_audited_version():
    assert re.search(r"Audited: \*\*wsbuilder (\d+\.\d+\.\d+)\*\*", MATRIX.read_text())


def test_installed_wsbuilder_matches_the_audit():
    if importlib.util.find_spec("wsbuilder") is None:
        pytest.skip("WSBuilder is optional for the client; the matrix documents why")
    audited = re.search(r"Audited: \*\*wsbuilder (\S+)\*\*", MATRIX.read_text()).group(1)
    assert importlib.metadata.version("wsbuilder") == audited, "re-audit docs/wsbuilder_matrix.md"


def test_client_does_not_import_wsbuilder():
    package = Path(__file__).resolve().parents[1] / "vpn4hound_cli"
    assert not any("wsbuilder" in path.read_text() for path in package.glob("*.py"))

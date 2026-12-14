import pytest

from next_version import plan


def commits(*messages):
    return [(f"{i:040x}", message) for i, message in enumerate(messages)]


def test_first_release_starts_from_zero():
    assert plan(None, commits("fix: a"))["version"] == "0.0.1"
    assert plan(None, commits("feat: a", "fix: b"))["version"] == "0.1.0"


@pytest.mark.parametrize("message, expected", [
    ("fix(cli): x", "1.2.4"), ("perf: x", "1.2.4"), ("build(server): x", "1.2.4"),
    ("feat(crypto): x", "1.3.0"),
    ("feat!: x", "2.0.0"), ("fix: x\n\nBREAKING CHANGE: wire format", "2.0.0"),
])
def test_bump_follows_the_highest_change_type(message, expected):
    assert plan("1.2.3", commits("fix: other", message))["version"] == expected


def test_docs_tests_and_ci_alone_do_not_release():
    result = plan("1.2.3", commits("docs: x", "test: y", "ci: z", "chore: w", "Merge branch 'x'"))
    assert result["version"] is None and result["bump"] is None


def test_release_as_footer_forces_a_greater_version():
    assert plan("0.4.0", commits("chore: go stable\n\nRelease-As: 1.0.0"))["version"] == "1.0.0"
    with pytest.raises(ValueError):
        plan("1.0.0", commits("feat: x\n\nRelease-As: 0.9.0"))


def test_notes_group_changes_by_type():
    notes = plan("1.0.0", commits("feat(server): icon", "fix(cli): socks", "feat!: new handshake", "docs: readme"))["notes"]
    assert notes.index("## Breaking changes") < notes.index("## Features") < notes.index("## Fixes")
    assert "- **server:** icon (0000000)" in notes and "readme" not in notes

#!/usr/bin/env python3
"""Next release version from the Conventional Commits since the last vX.Y.Z tag.

Rules (semver, one version for both packages):
  BREAKING CHANGE footer or `type!:`  -> major
  feat                                -> minor
  fix, perf, build, refactor, revert  -> patch
  docs, test, ci, chore, style, other -> no release on their own
A `Release-As: X.Y.Z` footer forces that version (it must be greater than the last one).

Prints JSON: {"previous", "version", "bump", "notes"}; "version" is null when nothing warrants a release.
"""
import json
import re
import subprocess
import sys

BUMPS = {"feat": "minor", "fix": "patch", "perf": "patch", "build": "patch", "refactor": "patch", "revert": "patch"}
ORDER = {None: 0, "patch": 1, "minor": 2, "major": 3}
SECTIONS = (("breaking", "Breaking changes"), ("feat", "Features"), ("fix", "Fixes"),
            ("perf", "Performance"), ("other", "Other changes"))
HEADER = re.compile(r"^(?P<type>[a-z]+)(?:\((?P<scope>[^)]*)\))?(?P<bang>!)?: (?P<subject>.+)$")
TAG = re.compile(r"v(\d+)\.(\d+)\.(\d+)")


def parse(version: str) -> tuple[int, int, int]:
    match = TAG.fullmatch("v" + version.removeprefix("v"))
    if not match:
        raise ValueError(f"not a X.Y.Z version: {version}")
    return tuple(int(part) for part in match.groups())


def bump(previous: str, kind: str) -> str:
    major, minor, patch = parse(previous)
    if kind == "major":
        return f"{major + 1}.0.0"
    if kind == "minor":
        return f"{major}.{minor + 1}.0"
    return f"{major}.{minor}.{patch + 1}"


def classify(message: str) -> dict:
    header = message.strip().splitlines()[0].strip() if message.strip() else ""
    match = HEADER.match(header)
    breaking = bool(re.search(r"^BREAKING[ -]CHANGE:", message, re.M)) or bool(match and match["bang"])
    kind = match["type"] if match else None
    forced = re.search(r"^Release-As:\s*v?(\d+\.\d+\.\d+)\s*$", message, re.M | re.I)
    return {"type": kind, "scope": match["scope"] if match else None,
            "subject": match["subject"] if match else header,
            "bump": "major" if breaking else BUMPS.get(kind), "breaking": breaking,
            "release_as": forced[1] if forced else None}


def plan(previous: str | None, commits: list[tuple[str, str]]) -> dict:
    """`commits` are (sha, message) pairs, newest first, made after `previous` (None: no release yet)."""
    base = previous or "0.0.0"
    entries = [(sha, classify(message)) for sha, message in commits]
    level = max((entry["bump"] for _, entry in entries), key=ORDER.__getitem__, default=None)
    forced = [entry["release_as"] for _, entry in entries if entry["release_as"]]
    if forced:
        version = max(forced, key=parse)
        if parse(version) <= parse(base):
            raise ValueError(f"Release-As {version} is not greater than {base}")
        level = level or "patch"
    else:
        version = bump(base, level) if level else None
    notes = []
    for key, title in SECTIONS:
        lines = []
        for sha, entry in entries:
            section = ("breaking" if entry["breaking"] else entry["type"] if entry["type"] in ("feat", "fix", "perf")
                       else "other" if entry["bump"] else None)
            if section == key:
                scope = f"**{entry['scope']}:** " if entry["scope"] else ""
                lines.append(f"- {scope}{entry['subject']} ({sha[:7]})")
        if lines:
            notes += [f"## {title}", *lines, ""]
    return {"previous": previous, "version": version, "bump": level, "notes": "\n".join(notes).strip() + "\n"}


def git(*args: str) -> str:
    return subprocess.run(["git", *args], check=True, capture_output=True, text=True).stdout


def last_tag() -> str | None:
    tags = [tag for tag in git("tag", "--merged", "HEAD", "--list", "v*").split() if TAG.fullmatch(tag)]
    return max(tags, key=lambda tag: parse(tag), default=None)


def commits_since(tag: str | None) -> list[tuple[str, str]]:
    records = git("log", "--format=%H%x1f%B%x1e", f"{tag}..HEAD" if tag else "HEAD").split("\x1e")
    return [tuple(record.strip().split("\x1f", 1)) for record in records if record.strip()]


def main() -> int:
    tag = last_tag()
    result = plan(tag[1:] if tag else None, commits_since(tag))
    json.dump(result, sys.stdout, indent=2)
    print()
    return 0


if __name__ == "__main__":
    sys.exit(main())

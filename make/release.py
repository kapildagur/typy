"""The checks and the notes of a release, which the release workflow runs on a tag.

``release.py check TAG`` fails unless TAG is ``v`` and the workspace's version in
Cargo.toml, and CHANGELOG.rst dates a section for that version. ``release.py notes
VERSION`` writes that section as Markdown, the release's notes on GitHub.
"""

from __future__ import annotations

import re
import sys
import tomllib
from pathlib import Path

__all__ = ["main"]

ROOT = Path(__file__).resolve().parent.parent

# A section heading of the changelog: the version, then the date it was released.
HEADING = re.compile(r"^(?P<version>\d+\.\d+\.\d+(?:-[0-9A-Za-z.]+)?) - (?P<date>\d{4}-\d{2}-\d{2})$")


def _version() -> str:
    """Return the workspace's version, which every crate takes."""
    cargo = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    return str(cargo["workspace"]["package"]["version"])


def _section(version: str) -> list[str] | None:
    """Return the lines of the changelog's section for `version`, or None without one."""
    lines = (ROOT / "CHANGELOG.rst").read_text(encoding="utf-8").splitlines()
    start = None
    for index, line in enumerate(lines):
        match = HEADING.match(line)
        if match is None or not lines[index + 1].startswith("---"):
            continue
        if start is not None:
            return lines[start:index]
        if match["version"] == version:
            start = index + 2
    return None if start is None else lines[start:]


def _check(tag: str) -> str | None:
    """Return why `tag` cannot be released, or None when it can."""
    version = _version()
    if tag != f"v{version}":
        return f"the tag {tag} does not name the workspace's version, {version}"
    if _section(version) is None:
        return f"CHANGELOG.rst has no dated section '{version} - YYYY-MM-DD'"
    return None


def _markdown(lines: list[str]) -> str:
    """Return the changelog section `lines` as Markdown: each subsection heading, such as
    ``Added`` over a line of ``~``, as a third-level heading."""
    out: list[str] = []
    for index, line in enumerate(lines):
        if set(line) == {"~"}:
            continue
        if index + 1 < len(lines) and lines[index + 1] and set(lines[index + 1]) == {"~"}:
            out.append(f"### {line}")
            continue
        out.append(line.replace("\\ ", ""))
    return "\n".join(out).strip() + "\n"


def main(arguments: list[str]) -> int:
    """Run the command `arguments` names, and return the exit status."""
    match arguments:
        case ["check", tag]:
            problem = _check(tag)
            if problem is not None:
                print(f"release.py: {problem}", file=sys.stderr)
                return 1
            return 0
        case ["notes", version]:
            section = _section(version)
            if section is None:
                print(f"release.py: CHANGELOG.rst has no section for {version}", file=sys.stderr)
                return 1
            sys.stdout.write(_markdown(section))
            return 0
        case _:
            print("usage: release.py check TAG | notes VERSION", file=sys.stderr)
            return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

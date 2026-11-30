"""Fails when a module or a folder is larger than the limits of make/layout.toml."""

from __future__ import annotations

import pathlib
import sys
import tomllib
from collections import Counter

__all__ = ["main"]

SKIPPED_FOLDERS = {".git", ".tmp", ".cache", "target", "build"}
# Python sources the oracle tests read are inputs, not modules of TyPy.
SKIPPED_PATHS = ("tests/oracle/cases/",)


def modules(root: pathlib.Path) -> list[pathlib.Path]:
    """Returns every Rust and Python module of the repository, relative to `root`."""
    found = []
    for path in sorted(root.rglob("*")):
        relative = path.relative_to(root)
        if path.suffix not in {".rs", ".py"} or not path.is_file():
            continue
        if SKIPPED_FOLDERS.intersection(relative.parts):
            continue
        if any(skipped in relative.as_posix() for skipped in SKIPPED_PATHS):
            continue
        found.append(relative)
    return found


def is_test(path: pathlib.Path) -> bool:
    """Returns whether a module holds tests, which may be longer."""
    return path.name == "tests.rs" or "tests" in path.parts[2:3]


def problems(root: pathlib.Path, settings: dict) -> list[str]:
    """Returns one line for each module or folder over its limit."""
    limits, exceptions = settings["limits"], settings.get("exceptions", {})
    found = []
    folders: Counter[pathlib.Path] = Counter()
    for path in modules(root):
        if path.as_posix() in exceptions:
            continue
        limit = limits["test-module-lines"] if is_test(path) else limits["module-lines"]
        lines = len((root / path).read_text(encoding="utf-8").splitlines())
        if lines > limit:
            found.append(f"{path}: {lines} lines, over the limit of {limit}; split it")
        if path.suffix == ".rs" and path.name != "tests.rs":
            folders[path.parent] += 1
    for folder, count in sorted(folders.items()):
        if count > limits["folder-modules"]:
            limit = limits["folder-modules"]
            found.append(f"{folder}/: {count} modules, over the limit of {limit}; group them")
    return found


def main() -> int:
    """Checks the repository the settings file is in; returns the exit status."""
    settings_path = pathlib.Path(sys.argv[1])
    root = settings_path.resolve().parent.parent
    settings = tomllib.loads(settings_path.read_text(encoding="utf-8"))
    found = problems(root, settings)
    for problem in found:
        print(problem, file=sys.stderr)
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())

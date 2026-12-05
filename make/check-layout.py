"""Fails when a module or a folder is larger than the limits of make/layout.toml, or when
a module uses another its crate's layers do not allow."""

from __future__ import annotations

import pathlib
import re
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
    """Returns whether a module holds tests, which may be longer: `tests.rs`, or a file in a
    folder named `tests`, the crate's own or one inside its `src`."""
    return path.name == "tests.rs" or "tests" in path.parts[2:-1]


def problems(root: pathlib.Path, settings: dict) -> list[str]:
    """Returns one line for each module or folder over its limit."""
    limits, exceptions = settings["limits"], settings.get("exceptions", {})
    found = []
    folders: Counter[pathlib.Path] = Counter()
    for path in modules(root):
        if any(path.as_posix() == name or name.endswith("/") and path.as_posix().startswith(name) for name in exceptions):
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


def crate_uses(text: str) -> set[str]:
    """Returns the first name of each path through `crate::` in a module's text."""
    names = set(re.findall(r"\bcrate::(\w+)", text))
    for group in re.findall(r"\bcrate::\{([^}]*(?:\{[^}]*\}[^}]*)*)\}", text):
        depth, item = 0, ""
        for character in group + ",":
            if character == "{":
                depth += 1
            elif character == "}":
                depth -= 1
            if character == "," and depth == 0:
                names.add(item.strip().split("::")[0])
                item = ""
            else:
                item += character
    return {name for name in names if name}


def reexports(lib: str) -> dict[str, str]:
    """Returns the module each name the crate root re-exports comes from."""
    found = {}
    for module, group in re.findall(r"pub use (\w+)::\{?([^;]*?)\}?;", lib, re.DOTALL):
        for name in re.findall(r"\w+", group):
            found[name] = module
    return found


def has_cycle(layers: dict[str, list[str]]) -> bool:
    """Returns whether a table of layers forms a cycle."""
    state: dict[str, int] = {}

    def visit(module: str) -> bool:
        if state.get(module) == 1:
            return True
        if state.get(module) == 2:
            return False
        state[module] = 1
        cycle = any(visit(used) for used in layers.get(module, []))
        state[module] = 2
        return cycle

    return any(visit(module) for module in layers)


def layer_problems(root: pathlib.Path, settings: dict) -> list[str]:
    """Returns one line for each use a crate's layers do not allow."""
    found = []
    for crate, layers in settings.get("layers", {}).items():
        if has_cycle(layers):
            found.append(f"{crate}: the layers of make/layout.toml form a cycle")
        source = root / crate / "src"
        # The root of a library is lib.rs, and of a command, which has none, main.rs.
        crate_root = source / "lib.rs" if (source / "lib.rs").is_file() else source / "main.rs"
        exported = reexports(crate_root.read_text(encoding="utf-8"))
        for path in sorted(source.rglob("*.rs")):
            relative = path.relative_to(source)
            if len(relative.parts) == 1 and relative.stem in {crate_root.stem, "tests"}:
                continue
            if relative.name == "tests.rs" or "tests" in relative.parts[:-1]:
                continue
            module = relative.parts[0].removesuffix(".rs")
            if module not in layers:
                found.append(f"{crate}/src/{relative}: the module {module} has no layer in make/layout.toml")
                continue
            for name in crate_uses(path.read_text(encoding="utf-8")):
                used = exported.get(name, name)
                if used != module and used not in layers[module]:
                    found.append(f"{crate}/src/{relative}: {module} may not use {used}")
    return found


def main() -> int:
    """Checks the repository the settings file is in; returns the exit status."""
    settings_path = pathlib.Path(sys.argv[1])
    root = settings_path.resolve().parent.parent
    settings = tomllib.loads(settings_path.read_text(encoding="utf-8"))
    found = problems(root, settings) + layer_problems(root, settings)
    for problem in found:
        print(problem, file=sys.stderr)
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())

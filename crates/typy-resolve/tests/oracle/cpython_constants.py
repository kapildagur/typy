"""Writes the constants of CPython's symbol table, as JSON, for the resolver's tests.

Writes an object with `flags`, the names of the `DEF_` flags and `USE` in the order of
their bits, `DEF_BOUND` left out as it combines three of them, so a flag CPython adds
shows; `scopes`, the names of the scopes in the order of their values: every other
integer constant, but the table types (`TYPE_`) and the place of the scope in a flag
word (`SCOPE_`), so a scope CPython adds shows; and `kinds`, the names of the table
types without `TYPE_`, in the order of their values.
"""

from __future__ import annotations

import json
import sys

import _symtable

__all__ = ["main"]

def main() -> int:
    """Writes the constants; returns the exit status."""
    constants = {name: value for name, value in vars(_symtable).items() if isinstance(value, int)}
    flags = {
        name: value
        for name, value in constants.items()
        if (name.startswith("DEF_") or name == "USE") and name != "DEF_BOUND"
    }
    others = [
        name
        for name in constants
        if name not in flags and name not in ("USE", "DEF_BOUND") and not name.startswith(("TYPE_", "SCOPE_"))
    ]
    scopes = sorted(others, key=constants.__getitem__)
    types = sorted((name for name in constants if name.startswith("TYPE_")), key=constants.__getitem__)
    kinds = [name.removeprefix("TYPE_") for name in types]
    answer = {"flags": sorted(flags, key=flags.__getitem__), "scopes": scopes, "kinds": kinds}
    json.dump(answer, sys.stdout)
    return 0


if __name__ == "__main__":
    sys.exit(main())

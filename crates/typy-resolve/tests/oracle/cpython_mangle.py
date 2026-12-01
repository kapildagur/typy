"""Writes how CPython mangles names, as JSON, for the resolver's tests.

Reads a JSON list of [class name, name] pairs on standard input, where a name may be the
dotted name of a module, and writes a JSON list with, for each pair, the name CPython's
compiler imports for `import NAME` in the body of `class CLASS`. That is the name
`_Py_Mangle` gives, as CPython mangles the module of an import as it mangles any name.
"""

from __future__ import annotations

import dis
import json
import sys
import types

__all__ = ["main"]


def mangled(class_name: str, name: str) -> str:
    """Returns the name CPython imports for `import name` in the class `class_name`."""
    code = compile(f"class {class_name}:\n    import {name}\n", "<mangle>", "exec")
    body = next(const for const in code.co_consts if isinstance(const, types.CodeType))
    return next(
        instruction.argval
        for instruction in dis.get_instructions(body)
        if instruction.opname == "IMPORT_NAME"
    )


def main() -> int:
    """Answers for every pair given; returns the exit status."""
    pairs = json.load(sys.stdin)
    json.dump([mangled(class_name, name) for class_name, name in pairs], sys.stdout)
    return 0


if __name__ == "__main__":
    sys.exit(main())

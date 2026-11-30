"""Fails when the Rust code block of the README differs from the example it shows."""

from __future__ import annotations

import pathlib
import sys
import textwrap

__all__ = ["main"]


def rust_block(readme: str) -> str:
    """Returns the first `.. code-block:: rust` of a reStructuredText file, dedented."""
    lines = readme.splitlines()
    start = lines.index(".. code-block:: rust") + 2
    block = []
    for line in lines[start:]:
        if line and not line.startswith("   "):
            break
        block.append(line)
    return textwrap.dedent("\n".join(block)).strip() + "\n"


def main() -> int:
    """Compares the README's block with the example; returns the exit status."""
    readme, example = (pathlib.Path(argument) for argument in sys.argv[1:3])
    if rust_block(readme.read_text(encoding="utf-8")) != example.read_text(encoding="utf-8"):
        print(f"the Rust block of {readme} differs from {example}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())

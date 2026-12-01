"""Writes the NFKC form CPython gives each string, for the lexer's oracle tests.

Reads a JSON list of strings on standard input and writes a JSON list of their forms
under `unicodedata.normalize("NFKC", ...)`, as CPython normalizes a name (LR 2.3.4).
"""

from __future__ import annotations

import json
import sys
import unicodedata

__all__ = ["main"]


def main() -> int:
    """Answers for every string given; returns the exit status."""
    names = json.load(sys.stdin)
    json.dump([unicodedata.normalize("NFKC", name) for name in names], sys.stdout)
    return 0


if __name__ == "__main__":
    sys.exit(main())

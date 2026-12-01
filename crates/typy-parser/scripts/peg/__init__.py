"""The PEG parser generator that `generate-parser.py` runs (ADR-0026).

`grammar` reads a grammar in CPython's pegen notation, `analysis` finds what CPython's
generator finds in it, `writer` writes the Rust methods of its rules, and `files` lays them
out in the parser's files.
"""

from __future__ import annotations

__all__: list[str] = []

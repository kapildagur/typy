"""The PEG parser generator that `generate-parser.py` runs (ADR-0026).

`grammar` reads a grammar in CPython's pegen notation, `analysis` finds what CPython's
generator finds in it, and `writer` writes the Rust parser.
"""

from __future__ import annotations

__all__: list[str] = []

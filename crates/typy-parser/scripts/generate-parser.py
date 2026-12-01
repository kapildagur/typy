"""Writes a PEG parser in Rust from a grammar in CPython's pegen notation (ADR-0026).

Usage: generate-parser.py [--check] GRAMMAR OUTPUT

`make parser` in the parser's folder runs it. `--check` compares the parser with the
committed files and fails when they differ. A grammar without sections becomes one
module, OUTPUT. A grammar with sections, each a title in capitals underlined with `=` or
`-` as CPython's grammar marks them, becomes the folder OUTPUT: `mod.rs`, with the memo,
and one file for each section; an `invalid_` rule goes in a file beside the section whose
rule calls it first, in the folder `invalid/`, as `invalid/expressions.rs`.

The grammar is CPython's notation (PEP 617) with Rust in place of C: a rule's type and
each action are Rust. `@header '''...'''` holds Rust put before the rules, and
`@terminals '''NAME type method'''` gives a terminal a value other than its token, as
CPython's parser reads `NAME` as a name expression. A name in capitals is a terminal. The
first rule is the start rule, and it must reach every other rule.

The package `peg` holds the generator: `grammar` reads the notation, `analysis` finds the
left recursion as pegen finds it and the section of each rule, `writer` writes each rule's
methods, making pegen's choices where they decide which source is accepted or which error
it gets, and `files` lays the methods out in files.
"""

from __future__ import annotations

import argparse
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

from peg.files import files
from peg.grammar import Reader, sections

__all__ = ["main"]


def render(grammar: pathlib.Path) -> dict[str, str]:
    """Returns the generated files by name: `""` for the one module of a grammar without
    sections, else the files of the parser's folder."""
    text = grammar.read_text(encoding="utf-8")
    directives, rules = Reader(text).grammar()
    return files(grammar.name, rules, directives, sections(text))


def main() -> int:
    """Writes or checks the parser; returns the exit status."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--check", action="store_true", help="fail when the files differ")
    parser.add_argument("grammar", type=pathlib.Path)
    parser.add_argument("output", type=pathlib.Path, help="a file, or a folder for a grammar with sections")
    arguments = parser.parse_args()
    generated = {
        (arguments.output / name if name else arguments.output): text
        for name, text in render(arguments.grammar).items()
    }
    if arguments.check:
        stale = set(arguments.output.rglob("*.rs")) - set(generated) if arguments.output.is_dir() else set()
        differing = [path for path, text in generated.items() if not path.exists() or path.read_text(encoding="utf-8") != text]
        for path in sorted(differing) + sorted(stale):
            print(f"{path} differs from {arguments.grammar}; run make parser")
        return 1 if differing or stale else 0
    for path, text in generated.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    if arguments.output.is_dir():
        for path in set(arguments.output.rglob("*.rs")) - set(generated):
            path.unlink()
    return 0


if __name__ == "__main__":
    sys.exit(main())

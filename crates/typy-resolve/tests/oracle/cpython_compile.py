"""Writes the error CPython's compiler raises for each source, for the resolver's tests.

Usage: cpython_compile.py < SOURCES
       cpython_compile.py [--snippets] PATH...

Without a PATH, reads a JSON list of sources on standard input and writes a JSON list
with one [class, message, line, offset, end line, end offset] for each, or null when
CPython compiles the source.

Each PATH is a file or a directory searched for `*.py` files, in sorted order. For each
file one JSON line holds its `path` and either the reason it was skipped, the error
`ast.parse` raises (`parse_error`), or the error a full compile raises, or null
(`error`). `--snippets` gives a line for each snippet of the files instead, each once,
with its `source`, and only for a snippet `ast.parse` accepts. Files and snippets are
those of the parser's oracle, `cpython_ast.py`, so both crates test the same sources.

The place of an error is the `SyntaxError`'s attributes as CPython sets them; an error
of another class, such as the `UnicodeEncodeError` of a docstring, has none, and its
place is four nulls. Warnings are ignored, as DIA-11 reports them in 0.7.
"""

from __future__ import annotations

import argparse
import ast
import json
import pathlib
import sys
import warnings

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[3] / "typy-parser/tests/oracle"))

from cpython_ast import python_files, snippets, usable  # noqa: E402 - found through the path above

__all__ = ["first_error", "main"]

MAX_SOURCE_LENGTH = 16 * 1024 * 1024

# The errors other than a `SyntaxError` that CPython raises for a source it parses.
OTHER_ERRORS = (ValueError, RecursionError, MemoryError)


def error_fields(error: BaseException) -> list[object]:
    """Returns an error's class, message and place."""
    if isinstance(error, SyntaxError):
        return [type(error).__name__, error.msg, error.lineno, error.offset, error.end_lineno, error.end_offset]
    return [type(error).__name__, str(error), None, None, None, None]


def parse_error(source: str) -> list[object] | None:
    """Returns the error `ast.parse` raises for `source`, or None."""
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        try:
            compile(source, "<case>", "exec", flags=ast.PyCF_ONLY_AST, dont_inherit=True)
        except (SyntaxError, *OTHER_ERRORS) as error:
            return error_fields(error)
    return None


def first_error(source: str) -> list[object] | None:
    """Returns the class, message and place of the error CPython raises for `source`."""
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        try:
            compile(source, "<case>", "exec", dont_inherit=True)
        except (SyntaxError, *OTHER_ERRORS) as error:
            return error_fields(error)
    return None


def file_record(path: pathlib.Path) -> dict[str, object]:
    """Returns what CPython gives for one file, or why it is skipped."""
    data = path.read_bytes()
    try:
        text = data.decode("utf-8-sig")
    except UnicodeDecodeError:
        return {"path": str(path), "skipped": "not UTF-8"}
    if len(data) > MAX_SOURCE_LENGTH:
        return {"path": str(path), "skipped": "larger than 16 MiB"}
    if b"\0" in data:
        return {"path": str(path), "skipped": "holds a NUL character"}
    refused = parse_error(text)
    if refused is not None:
        return {"path": str(path), "parse_error": refused}
    return {"path": str(path), "error": first_error(text)}


def main() -> int:
    """Answers for every source given; returns the exit status."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--snippets", action="store_true")
    parser.add_argument("paths", nargs="*")
    arguments = parser.parse_args()
    sys.setrecursionlimit(100_000)
    # Reading the snippets of a file parses it, which may warn.
    warnings.simplefilter("ignore")
    if not arguments.paths:
        sources = json.load(sys.stdin)
        json.dump([first_error(source) for source in sources], sys.stdout)
        return 0
    seen: set[str] = set()
    for path in python_files(arguments.paths):
        if not arguments.snippets:
            sys.stdout.write(json.dumps(file_record(path)) + "\n")
            continue
        for where, snippet in snippets(path):
            if snippet in seen or not usable(snippet):
                continue
            seen.add(snippet)
            if parse_error(snippet) is not None:
                continue
            line = {"path": where, "source": snippet, "error": first_error(snippet)}
            sys.stdout.write(json.dumps(line) + "\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())

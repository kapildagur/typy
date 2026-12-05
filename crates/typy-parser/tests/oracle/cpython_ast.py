"""Writes what CPython's parser gives for Python files, as JSON lines, for the parser's tests.

Usage: cpython_ast.py [--type-comments] [--full] [--snippets] PATH...
       cpython_ast.py [--type-comments] --full --stdin

Each PATH is a file or a directory searched for `*.py` files. For each file one line
holds its path and either the reason it was skipped, or the tree `ast.parse` gives
(`hash`, the FNV-1a hash of its dump, and with `--full` the `dump` itself), or the
error `compile` raises (`error`: class, message, line, offset, end line, end offset).
`--type-comments` parses type comments, as `ast.parse(..., type_comments=True)` does.

`--snippets` gives a line for each snippet of the files instead, as CPython's regression
tests compile strings: each `str` constant, its dedented form, and the source of each
doctest example in it, each once, with `source` holding its text and `path` the file, the
line and the form. A snippet that starts with U+FEFF is left out: TyPy's source is a
file's text, where that character is the byte-order mark. `--stdin` gives one line for
the source on standard input.

A file is decoded as UTF-8 without its byte-order mark and its text compiled, as TyPy's
caller decodes a file and gives the parser its text: an encoding declaration is then
ignored, as encodings other than UTF-8 are out of TyPy's scope (A-01, SRC-05).

The dump writes a node as its class name and, for a node with a place, its
`@line:column-end_line:end_column`, columns in UTF-8 bytes as `ast` counts them; then
each field on a line of its own, `name: value`, indented under it. A list is `[]`, or
`[` and its items indented one each and `]`. A name or another string is quoted, each
character outside printable ASCII, a quote and a backslash as `\\u{hex}`. A constant is
`None`, `True`, `False` or `Ellipsis`, `int:` and its digits, `float:` or `complex:`
and the 16 hex digits of the IEEE double (of the imaginary part for a complex), `str:`
and the quoted text, or `bytes:` and the hex of the bytes.
"""

from __future__ import annotations

import argparse
import ast
import doctest
import json
import pathlib
import struct
import sys
import textwrap
import warnings
from collections.abc import Iterator

__all__ = ["main"]

MAX_SOURCE_LENGTH = 16 * 1024 * 1024
MAX_SNIPPET_LENGTH = 64 * 1024
CONSTANT_FIELDS = {("Constant", "value"), ("MatchSingleton", "value"), ("Interpolation", "str")}
FNV_OFFSET = 0xCBF29CE484222325
FNV_PRIME = 0x100000001B3


def python_files(paths: list[str]) -> Iterator[pathlib.Path]:
    """Returns every file named, and every `*.py` file under each directory named, sorted."""
    for name in paths:
        path = pathlib.Path(name)
        if path.is_dir():
            yield from sorted(path.rglob("*.py"))
        else:
            yield path


def quoted(text: str) -> str:
    """Returns `text` quoted, each character outside printable ASCII escaped."""
    escaped = "".join(
        character if " " <= character <= "~" and character not in "'\\" else f"\\u{{{ord(character):x}}}"
        for character in text
    )
    return f"'{escaped}'"


def double_bits(value: float) -> str:
    return struct.pack(">d", value).hex()


def constant(value: object) -> str:
    """Returns a constant's dump."""
    if value is None or value is True or value is False:
        return str(value)
    if value is Ellipsis:
        return "Ellipsis"
    if isinstance(value, int):
        return f"int:{value}"
    if isinstance(value, float):
        return f"float:{double_bits(value)}"
    if isinstance(value, complex):
        return f"complex:{double_bits(value.imag)}"
    if isinstance(value, str):
        return f"str:{quoted(value)}"
    if isinstance(value, bytes):
        return f"bytes:{value.hex()}"
    raise TypeError(f"unexpected constant {value!r}")


def scalar(value: object) -> str:
    """Returns the dump of a field's value that is no node and no list."""
    if value is None:
        return "None"
    if isinstance(value, str):
        return quoted(value)
    if isinstance(value, int):
        return str(value)
    raise TypeError(f"unexpected value {value!r}")


def dump(value: object, indent: int, out: list[str], constant_field: bool = False) -> None:
    """Writes `value`, whose line's start is written, and the lines under it."""
    if isinstance(value, ast.AST):
        head = type(value).__name__
        if "lineno" in value._attributes:
            head += f" @{value.lineno}:{value.col_offset}-{value.end_lineno}:{value.end_col_offset}"
        out.append(head + "\n")
        for name in value._fields:
            out.append("  " * (indent + 1) + name + ": ")
            is_constant = (type(value).__name__, name) in CONSTANT_FIELDS
            dump(getattr(value, name), indent + 1, out, is_constant)
        return
    if isinstance(value, list):
        if not value:
            out.append("[]\n")
            return
        out.append("[\n")
        for item in value:
            out.append("  " * (indent + 1))
            dump(item, indent + 1, out)
        out.append("  " * indent + "]\n")
        return
    out.append((constant(value) if constant_field else scalar(value)) + "\n")


def fnv1a(text: str) -> str:
    """Returns the 64-bit FNV-1a hash of the UTF-8 bytes of `text`, in hex."""
    value = FNV_OFFSET
    for byte in text.encode("utf-8", "surrogatepass"):
        value = ((value ^ byte) * FNV_PRIME) & 0xFFFFFFFFFFFFFFFF
    return f"{value:016x}"


def compiled(text: str, name: str, type_comments: bool, full: bool) -> dict[str, object]:
    """Returns what CPython gives for `text`: the hash of its tree's dump and, with `full`,
    the dump, or its error."""
    flags = ast.PyCF_ONLY_AST | (ast.PyCF_TYPE_COMMENTS if type_comments else 0)
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        try:
            tree = compile(text, name, "exec", flags=flags, dont_inherit=True)
        except SyntaxError as error:
            place = [error.lineno, error.offset, error.end_lineno, error.end_offset]
            return {"error": [type(error).__name__, error.msg, *place]}
        except (ValueError, RecursionError, MemoryError) as error:
            return {"error": [type(error).__name__, str(error), None, None, None, None]}
    out: list[str] = []
    dump(tree, 0, out)
    dumped = "".join(out)
    result: dict[str, object] = {"hash": fnv1a(dumped)}
    if full:
        result["dump"] = dumped
    return result


def record(path: pathlib.Path, type_comments: bool, full: bool) -> dict[str, object]:
    """Returns what CPython gives for one file."""
    data = path.read_bytes()
    try:
        text = data.decode("utf-8-sig")
    except UnicodeDecodeError:
        return {"path": str(path), "skipped": "not UTF-8"}
    if len(data) > MAX_SOURCE_LENGTH:
        return {"path": str(path), "skipped": "larger than 16 MiB"}
    if b"\0" in data:
        return {"path": str(path), "skipped": "holds a NUL character"}
    return {"path": str(path), **compiled(text, str(path), type_comments, full)}


def snippets(path: pathlib.Path) -> Iterator[tuple[str, str]]:
    """Returns each snippet of a file that CPython parses, with where it is."""
    # Only the file's strings matter here, so the warnings of its source, such as those
    # `Lib/test/test_import/data/syntax_warnings.py` holds on purpose, are not printed.
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        try:
            tree = ast.parse(path.read_bytes().decode("utf-8-sig"))
        except (SyntaxError, UnicodeDecodeError, ValueError, MemoryError, RecursionError):
            return
    examples = doctest.DocTestParser()
    for node in ast.walk(tree):
        if not (isinstance(node, ast.Constant) and isinstance(node.value, str)):
            continue
        where = f"{path}:{node.lineno}"
        yield f"{where}:str", node.value
        yield f"{where}:dedent", textwrap.dedent(node.value)
        if ">>>" in node.value:
            try:
                found = examples.get_examples(node.value)
            except ValueError:
                found = []
            for index, example in enumerate(found):
                yield f"{where}:doctest{index}", example.source


def usable(snippet: str) -> bool:
    """Returns whether a snippet is a source the parser takes: not empty, not too long, no
    NUL, no lone surrogate, and no leading byte-order mark."""
    if not snippet or len(snippet) > MAX_SNIPPET_LENGTH or "\0" in snippet:
        return False
    if snippet.startswith("\ufeff"):
        return False
    try:
        snippet.encode("utf-8")
    except UnicodeEncodeError:
        return False
    return True


def main() -> int:
    """Writes a line for each file; returns the exit status."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--type-comments", action="store_true")
    parser.add_argument("--full", action="store_true")
    parser.add_argument("--snippets", action="store_true")
    parser.add_argument("--stdin", action="store_true")
    parser.add_argument("paths", nargs="*")
    arguments = parser.parse_args()
    sys.setrecursionlimit(100_000)
    if arguments.stdin:
        text = sys.stdin.read()
        line = {"path": "<stdin>", **compiled(text, "<stdin>", arguments.type_comments, True)}
        sys.stdout.write(json.dumps(line) + "\n")
        return 0
    seen: set[str] = set()
    for path in python_files(arguments.paths):
        if not arguments.snippets:
            line = json.dumps(record(path, arguments.type_comments, arguments.full))
            sys.stdout.write(line + "\n")
            continue
        for where, snippet in snippets(path):
            if snippet in seen or not usable(snippet):
                continue
            seen.add(snippet)
            found = compiled(snippet, "<snippet>", arguments.type_comments, arguments.full)
            sys.stdout.write(json.dumps({"path": where, "source": snippet, **found}) + "\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())

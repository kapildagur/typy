"""Writes what CPython's parser gives for Python files, as JSON lines, for the parser's tests.

Usage: cpython_ast.py [--type-comments] [--full] PATH...

Each PATH is a file or a directory searched for `*.py` files. For each file one line
holds its path and either the reason it was skipped, or the tree `ast.parse` gives
(`hash`, the FNV-1a hash of its dump, and with `--full` the `dump` itself), or the
error `compile` raises (`error`: class, message, line, offset, end line, end offset).
`--type-comments` parses type comments, as `ast.parse(..., type_comments=True)` does.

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
import json
import pathlib
import struct
import sys
import warnings
from collections.abc import Iterator

__all__ = ["main"]

MAX_SOURCE_LENGTH = 16 * 1024 * 1024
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
    flags = ast.PyCF_ONLY_AST | (ast.PyCF_TYPE_COMMENTS if type_comments else 0)
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        try:
            tree = compile(text, str(path), "exec", flags=flags, dont_inherit=True)
        except SyntaxError as error:
            place = [error.lineno, error.offset, error.end_lineno, error.end_offset]
            return {"path": str(path), "error": [type(error).__name__, error.msg, *place]}
        except (ValueError, RecursionError, MemoryError) as error:
            return {"path": str(path), "error": [type(error).__name__, str(error), None, None, None, None]}
    out: list[str] = []
    dump(tree, 0, out)
    text = "".join(out)
    result: dict[str, object] = {"path": str(path), "hash": fnv1a(text)}
    if full:
        result["dump"] = text
    return result


def main() -> int:
    """Writes a line for each file; returns the exit status."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--type-comments", action="store_true")
    parser.add_argument("--full", action="store_true")
    parser.add_argument("paths", nargs="+")
    arguments = parser.parse_args()
    sys.setrecursionlimit(100_000)
    for path in python_files(arguments.paths):
        line = json.dumps(record(path, arguments.type_comments, arguments.full))
        sys.stdout.write(line + "\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())

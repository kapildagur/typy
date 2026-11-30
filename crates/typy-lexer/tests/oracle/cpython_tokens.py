"""Writes what CPython says about Python files, as JSON lines, for the lexer's oracle tests.

Usage: cpython_tokens.py PATH...

Each PATH is a file or a directory searched for `*.py` files. For each file one line
holds its path and either the reason it was skipped, or whether CPython parses it
(`parses`, and the `error` it raises) and the tokens `tokenize` gives (`tokens`, a list
of [type, start, end] with byte offsets, or `tokenize_error`).

The tokens are put in the lexer's terms (ADR-0002): byte offsets instead of line and
column; the newline CPython adds at the end of the input, and the tokens after it, at
the end of the text; and each run of f-string or t-string middles merged into one token
that ends where the next token starts, since CPython leaves the second brace of `{{` and
`}}` out of every token and gives empty middles. A run that is empty is dropped.
"""

from __future__ import annotations

import ast
import io
import json
import pathlib
import sys
import tokenize
import warnings
from collections.abc import Iterator

__all__ = ["main"]

MAX_SOURCE_LENGTH = 16 * 1024 * 1024
BYTE_ORDER_MARK = "\ufeff"
MIDDLES = {"FSTRING_MIDDLE", "TSTRING_MIDDLE"}


def python_files(paths: list[str]) -> Iterator[pathlib.Path]:
    """Returns every file named, and every `*.py` file under each directory named, sorted."""
    for name in paths:
        path = pathlib.Path(name)
        if path.is_dir():
            yield from sorted(path.rglob("*.py"))
        else:
            yield path


def skip_reason(data: bytes, text: str | None) -> str | None:
    """Returns why a file cannot be compared, or None."""
    if text is None:
        return "not UTF-8"
    if len(data) > MAX_SOURCE_LENGTH:
        return "larger than 16 MiB"
    if "\0" in text:
        return "holds a NUL character"
    if "\r" in text.replace("\r\n", ""):
        # tokenize reads lines split at LF only, so a lone CR is no newline to it.
        return "holds a lone CR"
    return None


def parse_result(data: bytes, path: pathlib.Path) -> dict[str, object]:
    """Returns whether CPython parses the file's bytes, and its error when it does not.

    The bytes, not the decoded text, go to the compiler, as when Python reads a file, so a
    byte-order mark is dropped rather than read as a character.
    """
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        try:
            compile(data, str(path), "exec", flags=ast.PyCF_ONLY_AST, dont_inherit=True)
        except SyntaxError as error:
            return {"parses": False, "error": [type(error).__name__, error.msg, error.lineno]}
        except (ValueError, RecursionError, MemoryError) as error:
            return {"parses": False, "error": [type(error).__name__, str(error), None]}
    return {"parses": True}


def byte_offsets(text: str) -> tuple[list[str], list[int]]:
    """Returns the lines as `readline` splits them, at LF only, and the byte offset of each."""
    lines = io.StringIO(text).readlines()
    starts = []
    offset = 0
    for line in lines:
        starts.append(offset)
        offset += len(line.encode("utf-8"))
    return lines, starts


def cpython_tokens(text: str, bom: int) -> list[list[object]]:
    """Returns the normalized tokens of `text`."""
    lines, starts = byte_offsets(text)
    end_of_text = len(text.encode("utf-8"))

    def offset(row: int, column: int) -> int:
        if row > len(lines):
            return end_of_text
        line = lines[row - 1]
        return min(starts[row - 1] + len(line[:column].encode("utf-8")), end_of_text)

    raw = []
    for token in tokenize.generate_tokens(io.StringIO(text).readline):
        name = tokenize.tok_name[token.type]
        if name in {"NEWLINE", "NL"} and token.string == "":
            start = end = end_of_text
        else:
            start, end = offset(*token.start), offset(*token.end)
        raw.append([name, start + bom, end + bom])

    merged: list[list[object]] = []
    index = 0
    while index < len(raw):
        name, start, end = raw[index]
        index += 1
        if name not in MIDDLES:
            merged.append([name, start, end])
            continue
        while index < len(raw) and raw[index][0] == name:
            end = raw[index][2]
            index += 1
        if index < len(raw):
            end = raw[index][1]
        if start != end:
            merged.append([name, start, end])
    return merged


def describe(path: pathlib.Path) -> dict[str, object]:
    """Returns the JSON object for one file."""
    data = path.read_bytes()
    try:
        text: str | None = data.decode("utf-8")
    except UnicodeDecodeError:
        text = None
    reason = skip_reason(data, text)
    if reason is not None or text is None:
        return {"path": str(path), "skipped": reason}
    result: dict[str, object] = {"path": str(path)}
    result.update(parse_result(data, path))
    bom = 0
    if text.startswith(BYTE_ORDER_MARK):
        text = text[1:]
        bom = len(BYTE_ORDER_MARK.encode("utf-8"))
    try:
        result["tokens"] = cpython_tokens(text, bom)
    except (SyntaxError, tokenize.TokenError) as error:
        result["tokenize_error"] = str(error)
    return result


def main() -> int:
    """Writes one JSON line for each file; returns the exit status."""
    if len(sys.argv) < 2:
        print(__doc__, file=sys.stderr)
        return 2
    sys.setrecursionlimit(10_000)
    for path in python_files(sys.argv[1:]):
        print(json.dumps(describe(path)), flush=False)
    return 0


if __name__ == "__main__":
    sys.exit(main())

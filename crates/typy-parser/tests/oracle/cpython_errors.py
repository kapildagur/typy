"""Writes the error CPython's compiler raises for each source, for the parser's tests.

Reads a JSON list of [source, type_comments] pairs on standard input and writes a JSON list
with one [class, message, line, offset, end line, end offset] for each, or null when
CPython compiles the source to a tree. `type_comments` parses type comments, as
`ast.parse(..., type_comments=True)` does.
"""

from __future__ import annotations

import ast
import json
import sys
import warnings

__all__ = ["main"]


def first_error(source: str, type_comments: bool) -> list[object] | None:
    """Returns the class, message and place of the error CPython raises for `source`."""
    flags = ast.PyCF_ONLY_AST | (ast.PyCF_TYPE_COMMENTS if type_comments else 0)
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        try:
            compile(source, "<case>", "exec", flags=flags, dont_inherit=True)
        except SyntaxError as error:
            place = [error.lineno, error.offset, error.end_lineno, error.end_offset]
            return [type(error).__name__, error.msg, *(-1 if value is None else value for value in place)]
        except (MemoryError, ValueError) as error:
            # A MemoryError, or the UnicodeDecodeError of a format spec, has no place.
            return [type(error).__name__, str(error), 0, 0, 0, 0]
    return None


def main() -> int:
    """Answers for every source given; returns the exit status."""
    cases = json.load(sys.stdin)
    json.dump([first_error(source, type_comments) for source, type_comments in cases], sys.stdout)
    return 0


if __name__ == "__main__":
    sys.exit(main())

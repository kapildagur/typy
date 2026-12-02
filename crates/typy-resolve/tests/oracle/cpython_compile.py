"""Writes the error CPython's compiler raises for each source, for the resolver's tests.

Reads a JSON list of sources on standard input and writes a JSON list with one
[class, message, line, offset, end line, end offset] for each, or null when CPython
compiles the source. The place is the `SyntaxError`'s attributes as CPython sets them; an
error of another class, such as the `UnicodeEncodeError` of a docstring, has none, and
its place is four nulls. Warnings are ignored, as DIA-11 reports them in 0.7.
"""

from __future__ import annotations

import json
import sys
import warnings

__all__ = ["first_error", "main"]

# The errors other than a `SyntaxError` that CPython raises for a source it parses.
OTHER_ERRORS = (ValueError, RecursionError, MemoryError)


def first_error(source: str) -> list[object] | None:
    """Returns the class, message and place of the error CPython raises for `source`."""
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        try:
            compile(source, "<case>", "exec", dont_inherit=True)
        except SyntaxError as error:
            place = [error.lineno, error.offset, error.end_lineno, error.end_offset]
            return [type(error).__name__, error.msg, *place]
        except OTHER_ERRORS as error:
            return [type(error).__name__, str(error), None, None, None, None]
    return None


def main() -> int:
    """Answers for every source given; returns the exit status."""
    sys.setrecursionlimit(100_000)
    sources = json.load(sys.stdin)
    json.dump([first_error(source) for source in sources], sys.stdout)
    return 0


if __name__ == "__main__":
    sys.exit(main())

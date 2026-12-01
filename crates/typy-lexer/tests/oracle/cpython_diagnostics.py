"""Writes what CPython's compiler reports first for each source, for the lexer's tests.

Reads a JSON list of sources on standard input and writes a JSON list with one
[class, message, line, column, end line, end column] for each: the SyntaxError CPython
raises, or when it raises none, the first SyntaxWarning, or null when it reports
nothing. Columns count characters from 1, as SyntaxError's offset and end_offset do.
A warning carries no columns, so they are those of the SyntaxError CPython raises for
the same warning when warnings are errors.
"""

from __future__ import annotations

import json
import sys
import warnings

__all__ = ["main"]


def place(error: SyntaxError) -> list[object]:
    """Returns the line, column, end line and end column CPython gives `error`."""
    return [error.lineno, error.offset, error.end_lineno, error.end_offset]


def first_report(source: str) -> list[object] | None:
    """Returns the class, message and place of the first error or warning for `source`."""
    with warnings.catch_warnings(record=True) as caught:
        warnings.simplefilter("always")
        try:
            compile(source, "<case>", "exec", dont_inherit=True)
        except SyntaxError as error:
            return [type(error).__name__, error.msg, *place(error)]
    for report in caught:
        if issubclass(report.category, SyntaxWarning):
            return [report.category.__name__, str(report.message), *warning_place(source)]
    return None


def warning_place(source: str) -> list[object]:
    """Returns the place of the first SyntaxWarning for `source`, raised as an error."""
    with warnings.catch_warnings():
        warnings.simplefilter("error", SyntaxWarning)
        try:
            compile(source, "<case>", "exec", dont_inherit=True)
        except SyntaxError as error:
            return place(error)
    message = "a SyntaxWarning that is no error when warnings are errors"
    raise AssertionError(message)


def main() -> int:
    """Answers for every source given; returns the exit status."""
    sources = json.load(sys.stdin)
    json.dump([first_report(source) for source in sources], sys.stdout)
    return 0


if __name__ == "__main__":
    sys.exit(main())

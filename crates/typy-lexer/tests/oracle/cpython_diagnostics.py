"""Writes what CPython's compiler reports first for each source, for the lexer's tests.

Reads a JSON list of sources on standard input and writes a JSON list with one
[class, message, line] for each: the SyntaxError CPython raises, or when it raises none,
the first SyntaxWarning, or null when it reports nothing.
"""

from __future__ import annotations

import json
import sys
import warnings

__all__ = ["main"]


def first_report(source: str) -> list[object] | None:
    """Returns the class, message and line of the first error or warning for `source`."""
    with warnings.catch_warnings(record=True) as caught:
        warnings.simplefilter("always")
        try:
            compile(source, "<case>", "exec", dont_inherit=True)
        except SyntaxError as error:
            return [type(error).__name__, error.msg, error.lineno]
    for report in caught:
        if issubclass(report.category, SyntaxWarning):
            return [report.category.__name__, str(report.message), report.lineno]
    return None


def main() -> int:
    """Answers for every source given; returns the exit status."""
    sources = json.load(sys.stdin)
    json.dump([first_report(source) for source in sources], sys.stdout)
    return 0


if __name__ == "__main__":
    sys.exit(main())

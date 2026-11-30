"""Writes how CPython reads each comment when it parses type comments, for the lexer's tests.

Reads a JSON list of comments on standard input. Each is put after `x = 1` and parsed
with `ast.parse(..., type_comments=True)`; the answer for it is ["TypeIgnore", tag],
["Type", annotation] or ["Plain", comment].
"""

from __future__ import annotations

import ast
import json
import sys

__all__ = ["main"]


def kind_of(comment: str) -> list[str]:
    """Returns the kind CPython gives `comment`, and the text of its token."""
    module = ast.parse(f"x = 1  {comment}\n", type_comments=True)
    if module.type_ignores:
        return ["TypeIgnore", module.type_ignores[0].tag]
    statement = module.body[0]
    assert isinstance(statement, ast.Assign)
    if statement.type_comment is not None:
        return ["Type", statement.type_comment]
    return ["Plain", comment]


def main() -> int:
    """Answers for every comment given; returns the exit status."""
    json.dump([kind_of(comment) for comment in json.load(sys.stdin)], sys.stdout)
    return 0


if __name__ == "__main__":
    sys.exit(main())

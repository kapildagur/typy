ADR-0005: Classify type comments as CPython's tokenizer does
============================================================

Status
------

Accepted

Date
----

2026-11-30

Context
-------

Typed Python adds one lexical feature: comments that carry types. A type comment,
``x = []  # type: list[int]``, annotates the line it ends (PEP 484), and
``# type: ignore`` silences a type checker, optionally for named errors:
``# type: ignore[misc]``. CPython's tokenizer recognises both when type comments are
enabled, as ``ast.parse(..., type_comments=True)`` and mypy's first parser enable
them, and gives them the token types ``TYPE_COMMENT`` and ``TYPE_IGNORE``. mypy's new
parser reads them from comment tokens, and also reads ``# mypy:`` comments, which are
mypy's settings and not part of Python.

Options considered
------------------

1. **Plain comments only.** Every consumer finds type comments again.
2. **Comment tokens that say what they hold, by CPython's rule.** The token keeps
   its span, so the stream still matches ``tokenize``.
3. **Option 2, and parsing the error codes of ``# type: ignore[...]`` and ``# mypy:``
   comments.** These rules belong to each type checker.

Decision
--------

Option 2. A comment token has a kind: ``Plain``, ``Type`` or ``TypeIgnore``.
``CommentKind::classify`` applies CPython's rule from ``lexer.c``: ``#``, any spaces and
tabs, ``type:``, any spaces and tabs; then ``ignore`` followed by the end or an ASCII
character that is not a letter or a digit makes a type ignore. It returns the text
CPython's token holds: the annotation, or what follows ``ignore``.

Consequences
------------

- A parser and a type checker get type comments from the token stream without
  reading comments again; an oracle test checks the kinds against ``ast.parse``.
- Error codes and mypy's settings stay with the tools that define them.

Related requirements
--------------------

CMT-01, CMT-02.

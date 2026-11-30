Compatibility with CPython
==========================

The lexer follows CPython 3.15 and is tested against CPython 3.15.2 on its whole
standard library and its own test suite.

Tokens
------

The tokens have the types and spans of CPython's ``tokenize`` module, comments
and non-logical newlines included, with two differences:

- A run of literal text in an f-string or t-string is one middle token that
  keeps ``{{`` and ``}}``. CPython splits the run at each doubled brace and leaves
  the second brace out of every token.
- A middle token is never empty. CPython gives empty middle tokens around a
  nested field of a format specification.

``TokenKind::cpython_name`` gives CPython's token type of a kind. Operators and
keywords have kinds of their own where ``tokenize`` says ``OP`` and ``NAME``.

Errors and warnings
-------------------

Each diagnostic has CPython's message, exception class and line. Columns may
differ from CPython's. Where CPython's ``tokenize`` module is more lenient than
its compiler, for example on ``012``, the lexer reports what the compiler reports.

Versions and limits
-------------------

The lexer reads Python 3.15. It does not read encoding declarations: pass text
you have decoded as UTF-8. The limits are CPython's: 200 open brackets, 99 levels
of indentation, 3 replacement fields nested in format specifications, and 149
f-strings or t-strings nested in one another; and the lexer's own, 16 MiB of text.

ADR-0002: Give CPython's token stream, with lossless f-string middles
=====================================================================

Status
------

Accepted

Date
----

2026-11-30

Context
-------

A parser needs the tokens CPython's parser reads. A formatter or an editor also
needs comments, non-logical newlines and every byte of the source. CPython's
``tokenize`` module gives the first set plus comments and non-logical newlines, which
makes it both a fit stream and an oracle that can run on any amount of code.

Two details of CPython's stream lose information. The tokenizer leaves the second
brace of ``{{`` and ``}}`` out of every f-string middle token, so the token texts no
longer add up to the source, and it gives empty middle tokens before and after
nested fields of a format specification, as in ``f"{x:{y}}"``.

Options considered
------------------

1. **CPython's C tokenizer stream, without comments and non-logical newlines.**
   What CPython's parser reads; a formatter cannot use it.
2. **The ``tokenize`` stream exactly.** Comments included; middles are not lossless.
3. **The ``tokenize`` stream, with each run of literal text one middle token that
   keeps its doubled braces, and no empty middle.**

Decision
--------

Option 3. The token stream equals the ``tokenize`` stream in token types and spans,
except that:

1. a run of literal text in an f-string or t-string is one middle token, from the
   end of the previous token to the start of the next, ``{{`` and ``}}`` included; and
2. a middle token is never empty.

Operators keep their specific kind, where ``tokenize`` reports the generic ``OP``, and
keywords their own kind, where it reports ``NAME``. A token holds a kind and a byte
span; its text is a slice of the source. After an error the lexer goes on, so one
pass finds every lexical error, and the diagnostics keep the order they were found
in, which puts CPython's first.

Consequences
------------

- Every byte of the source belongs to a token, except whitespace between tokens
  and line joins (TOK-02); a property test checks it on generated input.
- The oracle tests merge CPython's middles and drop its empty ones before comparing;
  ``tests/oracle/cpython_tokens.py`` documents the normalization.
- A parser decodes ``{{`` and ``}}`` when it reads a middle's value, as it decodes
  escape sequences.

Related requirements
--------------------

TOK-01, TOK-02, TOK-03, FTS-01, DIA-02, DIA-03.

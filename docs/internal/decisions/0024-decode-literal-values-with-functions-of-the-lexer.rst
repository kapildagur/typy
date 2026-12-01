ADR-0024: Decode literal values with functions of the lexer
===========================================================

Status
------

Accepted

Date
----

2026-12-01

Context
-------

The parser needs the value of each literal: a number, a string, bytes, or the text of
an f-string or a t-string. Decoding also finds errors, such as a truncated ``\x``
escape, an unknown ``\N{...}`` name, a non-ASCII character in bytes or a decimal
literal past 4,300 digits, and warnings, such as ``"\q"``. CPython finds these in its
parser and reports them at the literal, but the lexer reports every lexical error in
the order CPython finds them (DIA-03). A token is a kind and a span, small and
``Copy``, and the lexer gives tokens one at a time (TOK-03).

Options considered
------------------

1. **Decode functions.** ``typy-lexer`` exports functions that decode a literal's text.
   The parser calls them for values; the lexer calls the same functions while lexing
   for the literals that can hold a problem, and reports what they find.
2. **Values in the token stream.** The lexer decodes every literal and ``Tokens`` keeps
   the values in a table by token index. One decode per literal, but a larger
   ``Tokens``, and a second channel beside the one-at-a-time ``Lexer``.

Decision
--------

Option 1. The decode functions return a value and the diagnostics they find, placed in
the literal. The lexer decodes a literal while lexing only where it can hold a problem:
a string with a backslash, bytes with a non-ASCII character, or a decimal integer longer
than 4,300 digits. An error is placed at the whole literal and a warning at its escape,
as CPython places them.

Consequences
------------

- Tokens stay a kind and a span, and lexing text without escapes decodes nothing.
- The parser decodes each literal once more; for one without escapes that is a copy.
- One decoder serves the lexer, the parser and any tool, so their answers cannot drift
  apart.

Related requirements
--------------------

NUM-03, NUM-04, STR-03, STR-05, STR-06, TOK-03, DIA-03.

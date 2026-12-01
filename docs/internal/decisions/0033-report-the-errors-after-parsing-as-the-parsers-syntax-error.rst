ADR-0033: Report the errors after parsing as the parser's SyntaxError
=====================================================================

Status
------

Accepted

Date
----

2026-12-01

Context
-------

``typy-parser`` reports a source's first error as a ``SyntaxError``: CPython's message,
its ``ErrorClass`` and the bytes it is placed at. The errors CPython's compiler raises
after parsing are the same kind of thing, and a caller treats both the same way.
Most are ``SyntaxError``; one, a docstring holding a lone surrogate, is a
``UnicodeEncodeError`` with no place. CPython places these errors with offsets counted
in UTF-8 bytes, where it counts the parser's in characters, but a ``Span`` is bytes in
both, so the place is exact either way.

``SyntaxError`` can be built only inside ``typy-parser``. A crate of diagnostics, which
renders an error with its code and its source line, is planned with the first programs
in 0.5 (DIA-04 to DIA-07).

Options considered
------------------

1. **The parser's ``SyntaxError``,** which later crates build: ``SyntaxError::new``
   becomes public, and ``ErrorClass`` gains ``UnicodeEncodeError``. ``typy-resolve``
   depends on ``typy-parser`` for the tree already.
2. **A crate of diagnostics now,** to which ``SyntaxError`` and ``ErrorClass`` move, with
   the parser re-exporting them. It is the place they end up, built a release early,
   before the requirements that shape it.
3. **An error type of the resolve crate's own** with the same fields. Two types for one
   concept, which every caller then matches twice.

Decision
--------

Option 1. ``typy-resolve`` returns ``typy_parser::SyntaxError``. When the crate of
diagnostics is built, a new decision record moves the type there, and the parser
re-exports it for one minor release, as the compatibility policy asks.

Consequences
------------

- One error type for every error before type checking; a caller matches one
  ``ErrorClass``, which is non-exhaustive.
- ``SyntaxError::new`` is public, so any crate can build one; it is a value, and its
  documentation says what its span means.
- The tests convert a span to CPython's numbers by the pass that raised it: characters
  for the parser's errors, bytes for the errors after parsing.

Related requirements
--------------------

SYN-01, RES-02, RES-04, RES-05.

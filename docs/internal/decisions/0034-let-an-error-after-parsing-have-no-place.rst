ADR-0034: Let an error after parsing have no place
==================================================

Status
------

Accepted

Date
----

2026-12-02

Context
-------

``typy_parser::SyntaxError`` holds CPython's message, its ``ErrorClass`` and a
``Span``, which ``span()`` returns (ADR-0033). Every error of the parser has a place,
but two errors CPython's compiler raises after parsing have none:

- A docstring holding a lone surrogate is a ``UnicodeEncodeError``, which has no line
  at all: CPython raises it while it encodes the docstring.
- A ``break``, ``continue`` or ``return`` that leaves an ``except*`` handler through a
  ``with`` statement, or through a ``try`` body with a ``finally``, is a
  ``SyntaxError`` at line -1 and offset 0: the code generator clears the location as
  it unwinds those blocks, before it finds the ``except*`` handler. A ``finally`` body
  that opens a 22nd block is refused with no place for the same reason.

The crate's compatibility policy keeps a replaced name working for one minor release,
with a warning that names its replacement.

Options considered
------------------

1. **``place()`` returns ``Option<Span>``,** ``SyntaxError::without_place`` builds an
   error without one, and ``span()`` is deprecated in 0.4, naming ``place()``, and
   removed in 0.5. It returns an empty span at offset 0 for an error without a place.
2. **``has_place()`` beside ``span()``.** Nothing changes for a caller, but ``span()``
   returns an empty span at offset 0 for an error without a place, which reads as the
   start of the source unless the caller asks ``has_place()`` first.
3. **``span()`` returns ``Option<Span>``** from 0.4. One name, but every caller breaks
   in the same release, with no release that warns first.

Decision
--------

Option 1. ``SyntaxError`` keeps its place as an ``Option<Span>``; ``place()`` returns
it, and ``SyntaxError::without_place`` builds an error without one. ``span()`` is
deprecated in 0.4.0 and removed in 0.5.0. ``ErrorClass`` gains ``UnicodeEncodeError``,
as ADR-0033 planned.

Consequences
------------

- A caller reads ``place()``, and the type says when an error has no place, so no
  caller takes an empty span at 0 for the start of the source.
- Every error of the parser has a place, so its callers change only the name they call.
- Code that calls ``span()`` compiles through 0.4 with a deprecation warning, and stops
  compiling in 0.5; the changelog says to call ``place()``.
- The tests write an error without a place as CPython reports it: a ``SyntaxError`` at
  line -1, offset 0, and a ``UnicodeEncodeError`` with no line.

Related requirements
--------------------

SYN-01, RES-02, RES-04, RES-05.

ADR-0004: Take name characters from CPython's Unicode data
==========================================================

Status
------

Accepted

Date
----

2026-11-30

Context
-------

A name may hold non-ASCII characters: it starts with a character of Python's
``xid_start`` and continues with ones of ``xid_continue`` (LR 2.3.4). These sets follow
Unicode's XID properties, closed under NFKC, for the Unicode version of the
``unicodedata`` module, 17.0.0 in CPython 3.15. When a name holds a character outside
them, CPython reports it as printable or not, which needs the printable set too.

Options considered
------------------

1. **The ``unicode-ident`` crate.** Small and fast; its Unicode version is the
   crate's, not CPython's, and Python's sets differ from Unicode's in places.
2. **Tables generated from CPython 3.15 itself.** A script asks CPython about each
   code point and writes sorted ranges.

Decision
--------

Option 2. ``crates/typy-lexer/scripts/generate-unicode-tables.py``, run with CPython 3.15
by the lexer's ``make unicode-tables``, writes ``src/names/unicode_tables.rs``: the ranges where
``str.isidentifier`` holds for a character alone and after a letter, and where
``str.isprintable`` holds. ``make tables-check``, part of the commit gate, fails when the
committed tables differ from CPython's.

Consequences
------------

- A name is valid exactly when CPython 3.15 says so, and the tables change only
  with the CPython version.
- The lexer keeps no runtime dependency (NFR-05).
- The generated module, about 580 lines, is source code under review like any other.

Related requirements
--------------------

NAM-01, NFR-05.

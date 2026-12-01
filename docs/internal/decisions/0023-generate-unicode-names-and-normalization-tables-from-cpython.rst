ADR-0023: Generate Unicode names and normalization tables from CPython
======================================================================

Status
------

Superseded by ADR-0025

Date
----

2026-12-01

Context
-------

A ``\N{name}`` escape names a character by its Unicode name or by one of its aliases,
such as ``\N{BOM}``, but not by a named sequence (LR 2.5.4). A name with non-ASCII
characters is normalized to NFKC (LR 2.3.4), so ``file`` spelt with the ligature U+FB01
is the name ``file``. Both follow the Unicode version of CPython's ``unicodedata``,
17.0.0 in CPython 3.15, as the name tables of ADR-0004 do. Crates that hold the same
data follow their own Unicode version.

Options considered
------------------

1. **The crates ``unicode_names2`` and ``unicode-normalization``.** No data in the
   repository; their Unicode version follows the crates, not CPython.
2. **Tables generated from CPython 3.15,** as ADR-0004 generates the name tables.

Decision
--------

Option 2. The lexer's ``make unicode-tables`` asks CPython 3.15 for the name of every
code point, and its decomposition and combining class, and writes Rust tables:

- the names, compressed into a dictionary of words and the words of each name;
- the aliases of ``NameAliases.txt`` for Unicode 17.0.0, fetched with a pinned SHA-256
  and checked against ``unicodedata.lookup``;
- the compatibility decompositions, the combining classes, and the compositions NFC
  makes, found by asking ``unicodedata.normalize``.

Names that Unicode derives from the code point, such as ``CJK UNIFIED IDEOGRAPH-4E00``
and the Hangul syllables, are computed as CPython computes them. ``make tables-check``,
part of the commit gate, fails when a committed table differs from CPython's.

Consequences
------------

- ``\N{...}`` and normalization give exactly CPython 3.15's answers, and each new
  CPython version regenerates them (ADR-0013).
- The tables add about 1 MB of generated source, listed in ``make/layout.toml`` as
  exceptions to the module limit.
- The same names later serve the runtime's ``unicodedata`` and ``re`` (LIB-44).

Related requirements
--------------------

STR-03, NAM-04, LIB-44.

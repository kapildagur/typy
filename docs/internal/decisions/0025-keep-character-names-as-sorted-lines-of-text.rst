ADR-0025: Keep character names as sorted lines of text
======================================================

Status
------

Accepted

Date
----

2026-12-01

Context
-------

ADR-0023 generates the Unicode names of ``\N{...}`` escapes and the normalization
tables from CPython 3.15, and compresses the names into a dictionary of words and the
words of each name. Measured on Unicode 17.0.0, CPython stores 34,594 names, 883 KB of
text, built from 13,788 words used 136,202 times; about 130,000 more names are derived
from the code point. In Rust source a word index takes five or six characters, so the
compressed names take more space than the names themselves, and a dense encoding needs
characters outside ASCII or a base of its own.

Options considered
------------------

1. **A dictionary of words,** as ADR-0023 has it, with the indices in integer arrays.
   About 1.2 MB of source, and a lookup that maps each word first.
2. **A dictionary of words in a custom base,** packed into string literals. About
   0.5 MB, and an encoder and a decoder of their own.
3. **Sorted lines of text,** ``NAME;HEX`` one to a line, in one string, searched by
   bisecting its bytes. About 1.1 MB of ASCII, and a lookup of 30 lines.

Decision
--------

Option 3, which supersedes ADR-0023 and keeps the rest of its decision. The lexer's
``make unicode-tables`` asks CPython 3.15 for the name of every code point and writes
``src/strings/character_names.rs``:

- the stored names, as sorted ``NAME;HEX`` lines;
- the aliases of ``NameAliases.txt`` for Unicode 17.0.0, fetched with a pinned SHA-256
  and each checked against ``unicodedata.lookup``, in the same form;
- the ranges whose names are a prefix and the code point in hexadecimal, such as
  ``CJK UNIFIED IDEOGRAPH-4E00``;
- the short names of the jamo that compose the names of Hangul syllables.

The normalization tables of NFKC are generated from CPython 3.15 as ADR-0023 has them.
``make tables-check``, part of the commit gate, fails when a committed table differs
from CPython's.

Consequences
------------

- The table is ASCII, one name to a line, so a new CPython version shows as a readable
  difference, and the lookup needs no decoding.
- The lexer carries about 1.1 MB of names, against 0.5 MB for the densest encoding; the
  compiler links LLVM, beside which the difference does not count.
- The same table later serves the runtime's ``unicodedata`` and ``re`` (LIB-44).

Related requirements
--------------------

STR-03, NAM-04, LIB-44.

ADR-0052: Take the runtime's Unicode properties from CPython's data
====================================================================

Status
------

Accepted

Date
----

2026-12-09

Context
-------

``repr()`` of a ``str`` writes each code point as it is when it is printable and escapes
it otherwise, and CPython decides what is printable from its own Unicode database:
every code point but those of the categories Cc, Cf, Cs, Co, Cn, Zl, Zp and Zs, with the
space kept (``Tools/unicode/makeunicodedata.py``). CPython 3.15 holds Unicode 17.0.0.
Later releases need more of the same data in the runtime: the decimal digits and white
space ``int()`` of a ``str`` accepts, and the case mappings of ``str.upper`` and
``str.lower``. The runtime depends on nothing but ``core`` and the C library, and every
program links it, so its data adds to every program that uses it.

ADR-0004 settled the same question for the lexer, whose tables a program never links.

Options considered
------------------

1. **A crate of Unicode properties,** such as ``unicode-properties``. Its Unicode
   version is the crate's, not CPython's, and the runtime would gain a dependency.
2. **Tables generated from CPython 3.15 itself,** as ADR-0004 does for the lexer: a
   script asks CPython about each code point and writes sorted ranges.
3. **Tables generated from the Unicode Character Database's files.** The right version
   can be fetched, but Python's properties differ from Unicode's in places, so the
   script would have to repeat ``makeunicodedata.py``'s rules.

Decision
--------

Option 2. ``crates/typy-runtime/scripts/generate-unicode-tables.py``, run with CPython 3.15
by the runtime's ``make unicode-tables``, writes ``src/unicode/tables.rs``, the ranges of
non-ASCII code points ``str.isprintable`` accepts. Each property is a table of inclusive
ranges in order, which a binary search reads. The same script writes, for the tests, a
checksum of CPython's ``repr()`` of every code point of each plane, and a unit test
compares the runtime's ``repr()`` with them. ``make tables-check``, which CI runs, fails
when a committed file differs from what CPython gives.

Consequences
------------

- A code point is printable exactly when CPython 3.15 says so, and ``repr()`` of every
  one of the 1,114,112 code points is checked against CPython's in about a second.
- The runtime still depends on nothing but ``core`` (architecture, section 4.3).
- The printable table is 740 ranges, 5,920 bytes, linked only into a program that
  takes ``repr()`` of a ``str``. Once the runtime holds several properties, one
  two-stage table for all of them, as CPython's own ``unicodedata`` keeps, will be
  smaller, and a later decision record will weigh it.
- A CPython upgrade that changes Unicode data fails ``tables-check`` until
  ``make unicode-tables`` writes the tables again.

Related requirements
--------------------

LIB-01, DAT-05.

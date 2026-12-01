ADR-0006: Follow Python 3.15 alone
==================================

Status
------

Superseded by ADR-0013

Date
----

2026-11-30

Context
-------

Python's lexical grammar changes between versions: f-strings were formalized in 3.12
(PEP 701), t-strings arrived in 3.14 (PEP 750), and ``lazy`` became a soft keyword in
3.15 (PEP 810). A lexer for several versions needs a version setting and tests for
each version; typy-lang supported 3.12 to 3.15.

Options considered
------------------

1. **Python 3.12 to 3.15, chosen by a setting.** Programs that also run on older
   CPython are checked for them; every rule that changed carries a version test.
2. **Python 3.15 alone.** One grammar, one oracle.

Decision
--------

Option 2. The lexer reads Python 3.15 and is tested against CPython 3.15.2 alone.

Consequences
------------

- A t-string prefix is always a t-string, as in 3.15; a program that must run on
  CPython 3.13 is not checked for that by the lexer.
- Supporting another version later means a version setting and a new decision that
  supersedes this one.

Related requirements
--------------------

TOK-01, FTS-01, NAM-03.

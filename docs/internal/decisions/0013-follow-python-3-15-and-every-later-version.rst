ADR-0013: Follow Python 3.15 and every later version
====================================================

Status
------

Accepted

Date
----

2026-12-01

Context
-------

ADR-0006 decided that the lexer follows Python 3.15 alone. The question stands for
every phase, and for the versions CPython releases after 3.15. typy-lang supported
3.12 to 3.15, which carried three older grammars and libraries in every phase and
four oracles in every test.

Options considered
------------------

1. **Python 3.12 and later, as typy-lang.** Programs for older CPython are checked;
   every phase carries the conditions of versions TyPy's own language needs least.
2. **Python 3.15 alone.** One grammar and one oracle; programs cannot use what later
   versions add.
3. **Python 3.15 and every later version.** 3.15 is the oldest version a program can
   target; each later version is added as CPython releases it.

Decision
--------

Option 3, for the whole compiler. A program's floor is 3.15 unless its project names
a later one, and TyPy accepts a program only where every supported CPython version
from its floor up gives it the same meaning. The first minor release of TyPy after a
CPython version's final release adds that version as an oracle, with a requirement
for each of its language changes. This supersedes ADR-0006, whose decision it extends
from the lexer to every phase and to later versions.

Consequences
------------

- Today 3.15 is the newest final release, so every phase follows one grammar and every
  test runs against one oracle.
- When CPython 3.16 is final, the lexer and the parser gain a version setting for its
  changes, and the tests run against each oracle from a program's floor up.
- A program that must run on CPython 3.14 or earlier is not checked for that.

Related requirements
--------------------

STD-04, C-03.

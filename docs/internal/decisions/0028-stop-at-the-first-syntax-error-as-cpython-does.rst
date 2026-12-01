ADR-0028: Stop at the first syntax error, as CPython does
=========================================================

Status
------

Accepted

Date
----

2026-12-01

Context
-------

CPython reports one syntax error and stops. Its parser picks that error with care: a
tokenizer error anywhere in the source wins over any error of the parser; otherwise
the error an ``invalid_`` rule raises in the second pass, and otherwise ``invalid
syntax`` at the furthest token the first pass reached. An editor would rather see every
error at once, which needs recovery rules CPython does not have.

Options considered
------------------

1. **The first error, as CPython,** compared with CPython's message, class and place;
   recovery comes later, as a requirement of its own.
2. **Recovery now,** going on after an error as the lexer does. Only the first error
   can be compared with CPython, and the recovery rules are TyPy's own.

Decision
--------

Option 1. ``parse_module`` returns the tree, or the first syntax error, chosen as
CPython chooses it: the first error of the lexer, then an error found while building a
literal's value or raised by an ``invalid_`` rule, then ``invalid syntax``. Recovery that
reports the errors after the first is planned for 1.0 (SYN-05).

Consequences
------------

- Every error the parser reports can be checked against CPython's.
- An editor sees one syntax error at a time until SYN-05.

Related requirements
--------------------

SYN-01, SYN-04, SYN-05.

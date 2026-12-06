ADR-0050: Hold each built-in class to its whole Python 3.15 surface
===================================================================

Status
------

Accepted

Date
----

2026-12-06

Context
-------

The conformance suite (ADR-0046, ADR-0048) checks each program against CPython, but
a program tests only what its author thought of. A class such as ``int`` has 74
members in CPython 3.15: operators and their reflected forms, conversions,
comparisons, ``bit_length`` and ``to_bytes``, and the members every object inherits.
Release 0.5 implements ``int.__add__`` and printing. Nothing in the suite lists the
other 72, so a member can be forgotten, or implemented without a program that proves
it, and the suite stays green.

Options considered
------------------

1. **A table of members for each built-in class, checked against CPython:** each
   member CPython lists for the class is marked ``runs``, naming a program of the
   suite that runs it, or ``planned``, with a line of Python that uses it. The suite
   checks the table against CPython's ``dir()`` of the class, runs each planned line
   with CPython, and checks that TyPy refuses each as planned.
2. **A program for every member now, each expected to be refused:** about 280
   programs for five classes, most of them the same three lines, with no record of
   which members run.
3. **A list of members in the requirements:** written by hand, so it drifts from
   CPython, and nothing fails when it does.

Decision
--------

Option 1. ``crates/typy-conformance/surfaces/CLASS.txt`` holds one row for each
member of ``CLASS``, as CPython 3.15 lists them:

.. code-block:: text

   __add__ runs expressions/addition/inline.py
   __sub__ planned print(7 - 3)

The suite fails when:

- the table lacks a member CPython lists, or lists one CPython does not;
- a ``runs`` row names a file that is not a program of the suite that runs;
- a method the built-ins stub declares on the class is not ``runs``, as the stub
  declares only what TyPy implements end to end (ADR-0039);
- CPython raises an exception running a ``planned`` line, so each example is real;
- TyPy accepts a ``planned`` line, so a member a release implements moves to
  ``runs`` with a program; or TyPy refuses it with a code other than ``TY7000``, so a
  member is refused only as planned, with the release that plans it.

Each class the stub declares has a table. The suite writes how many members of each
class run to ``build/conformance/surfaces.txt``.

Consequences
------------

- A release that implements a member changes its row, and the suite proves the
  change: the planned line stops being refused, and the row fails until it names a
  program that runs.
- The table of a class records which of its members TyPy implements, by the release's
  own suite rather than by its documents.
- A new CPython release that adds a member fails the suite until the table lists it.
- A planned line is checked by ``typy check`` alone, so the check costs about a
  second for every table.

Related requirements
--------------------

NFR-18, NFR-44, DIA-12.

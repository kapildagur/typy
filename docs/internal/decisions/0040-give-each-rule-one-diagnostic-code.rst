ADR-0040: Give each rule one diagnostic code
============================================

Status
------

Accepted

Date
----

2026-12-05

Context
-------

Every diagnostic shall have a stable code (DIA-04), never reused (DIA-09), and a
diagnostic that refuses valid Python shall name the TyPy rule the program falls
outside (DIA-06). The rules are requirements, such as TYP-03, which says every
parameter carries an annotation. Requirement IDs belong to the engineering documents,
which are not published, and one requirement may hold several rules or one rule span
several requirements.

Options considered
------------------

1. **One code for each rule:** the code is the rule's ID, listed with the rule on a
   public page of codes; requirement IDs stay internal.
2. **A code and the rule's requirement ID:** the requirement IDs a diagnostic names
   become public, on a page of rules beside the page of codes.

Decision
--------

Option 1. A code is ``TY`` and four digits, whose first digit is its family: ``TY0``
for CPython's errors and warnings, one code for each class; ``TY1`` for TyPy's rules
on names and modules; ``TY2`` for its rules on types; ``TY7000`` for every feature a
later release plans (DIA-12); and ``TY9000`` for an internal error. DIA-06 is worded so
that the code is the rule's ID.

Consequences
------------

- A reader meets one identifier for a problem: the code, which ``typy explain`` (CLI-10)
  and the public page of codes explain.
- The engineering documents trace each code to its requirements; the public pages
  never name a requirement.
- A rule that changes its meaning gets a new code, and the old one is retired.

Related requirements
--------------------

DIA-04, DIA-06, DIA-09, DIA-12, CLI-10.

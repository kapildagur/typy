ADR-0057: Mark a member TyPy refuses as a later CPython does
============================================================

Status
------

Accepted

Date
----

2026-12-14

Context
-------

Each built-in class has a surface table that marks every member CPython 3.15 gives it
as run by a program of the suite, or as planned with a line CPython runs and TyPy
refuses as planned (ADR-0050). A member CPython 3.15 deprecates and a later CPython
removes fits neither. ``~`` of a ``bool`` warns in 3.15 and fails in 3.16, and TyPy
refuses it as 3.16 does (DAT-19), so no program runs it and no release plans it.

Options considered
------------------

1. **Mark it planned.** Says a release brings it, which none does, and the suite
   would fail, as TyPy refuses the line with another code than ``TY7000``.
2. **Mark it runs with a program that is refused.** Says a program runs it, which
   none does.
3. **A third mark: refused, with the code TyPy gives its line.** The suite checks that
   CPython 3.15 runs the line and that TyPy refuses it with that code alone.

Decision
--------

Option 3. A row ``MEMBER refused CODE LINE``, such as ``__invert__ refused TY2002
print(~True)``, is checked as a planned row is, with ``CODE`` in place of ``TY7000``.

Consequences
------------

- A member a later CPython removes stays in its class's table, with how TyPy treats it.
- A refusal that changes its code, or a line TyPy comes to accept, fails the suite.

Related requirements
--------------------

DAT-19, NFR-44.

ADR-0049: Prove that each call finds what it reaches bound
==========================================================

Status
------

Accepted

Date
----

2026-12-06

Context
-------

A function reads a module variable, or calls a module function, whenever it is
called, and in Python the name may not be bound yet: CPython then raises
``NameError``. TyIR's design gives each module variable a flag that says whether it
is set, so a function would test the flag and raise ``NameError`` when it is clear.
Exceptions arrive later in 0.5; until then a raise has nowhere to go, and a function
could neither read a module variable nor call another function.

The checker sees every statement of the module, in order, and in 0.5's first programs
the module's statements run in that order. So it can tell, for each call the module
makes, whether every name the called function reaches is bound by then.

Options considered
------------------

1. **Prove it at compile time:** for each call a module statement makes, follow the
   called function through every function it calls, and require each of them defined,
   and each module variable they read assigned, by a statement before the call; refuse
   a call it cannot prove so with CPython's message, "name 'g' is not defined"
   (``TY2007``). No test runs when the program does, and no error path is generated.
2. **Test at run time and end the program:** the flag test, and an uncaught
   ``NameError`` written without CPython's traceback, which the conformance suite could
   not compare until exceptions arrive.
3. **Refuse what needs the proof:** a function could neither read a module variable
   nor call another function until exceptions arrive.

Decision
--------

Option 1. The checker reads the signature of each ``def`` first, so a call may name a
function the module defines later, checks the module's statements, then each
function's body, recording the module variables it reads and the functions it calls,
and then proves each call the module makes. The proof is sound: a call it accepts
never reads a variable that is not set. With ``if`` and ``while``, the set of names
assigned on every path to the call, which the checker already keeps for TYP-14, takes
the place of "a statement before".

Consequences
------------

- A module variable a function reads, and a call of a module function, cost no test
  when the program runs.
- A program that calls a function before the module binds what it reaches is refused,
  also when CPython would run it because the function does not reach the name on the
  path it takes; such a program is rare, and moving the call after the binding fixes
  it.
- When exceptions arrive, a call the proof cannot establish may test the flag and raise
  ``NameError`` instead of being refused, which a later decision record would settle.

Related requirements
--------------------

FUN-01, TYP-14, DIA-07.

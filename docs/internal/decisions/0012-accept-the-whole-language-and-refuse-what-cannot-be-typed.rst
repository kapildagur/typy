ADR-0012: Accept the whole language and refuse what cannot be typed
===================================================================

Status
------

Accepted

Date
----

2026-12-01

Context
-------

TyPy promises Python's readability with C's speed and the safety of Java and Rust,
ahead of time. Speed comes from trusting types: an ``int`` held in a register, an
object laid out at fixed offsets. A value of the wrong type at such a place corrupts
memory instead of raising an exception. Python's typing has holes that let a wrong
type through: ``typing.Any``, ``typing.cast``, mutable containers read as their
supertypes, overrides that accept less than their base. Some programs cannot be typed
before they run at all: ``exec`` of text made at run time, a method replaced while
the program runs. typy-lang called TyPy a "strict subset" and closed the holes case
by case.

Options considered
------------------

1. **A typed subset,** listed feature by feature, as typy-lang. The boundary moves
   with each feature and is hard to state.
2. **The whole language; programs whose types are known before they run are compiled,
   others refused,** with every unprovable type refused rather than trusted.
3. **The whole language, with run-time checks** where a type cannot be proved. Safe,
   but such a program can raise where CPython would not, which breaks the promise of
   CPython's meaning.

Decision
--------

Option 2. TyPy accepts every Python program, 3.15 or later, whose type at each use is
known before the program runs, and compiles it with CPython's meaning. It refuses
every other program with a diagnostic that names the rule it breaks. Compiled code
never uses a value as a value of another type: where the checker cannot prove a
type, through ``Any``, ``cast``, an unsound override or a dynamic feature, the
program is refused, and the compiled program makes no type check that CPython would
not make.

Consequences
------------

- The boundary is one sentence a user can test their program against.
- Each dynamic feature gets a rule saying whether and how it is accepted, written with
  the checker's requirements.
- A program that type checks under a gradual checker may still be refused where it
  relies on ``Any``; the diagnostic says where.

Related requirements
--------------------

STD-01, STD-02, STD-03, TYP-01, TYP-02.

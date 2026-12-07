ADR-0051: Declare what the built-ins plan in the stub, with its release
=======================================================================

Status
------

Accepted

Date
----

2026-12-07

Context
-------

The built-ins stub holds typeshed's signatures cut to what TyPy runs end to end
(ADR-0039). A cut signature also cuts what CPython accepts: ``min`` declared for
``int`` alone makes ``min(a, b)`` on two ``str`` values a type error, ``TY2001``,
though CPython runs it, and ``str`` without ``__add__`` made ``s + s`` one. A program
TyPy cannot run yet must be refused as planned, ``TY7000`` with the release that plans
it (DIA-12), never as an error it does not have.

Release 0.5 met this for operators with a table in the checker of the operator
methods CPython's classes define and the stub lacks. Calls of the built-in functions
had no such table, and a second one would be a second list to keep in step with the
stub, which already names each class and function.

Options considered
------------------

1. **Planned declarations in the stub:** the stub also declares the overloads and
   methods TyPy does not run yet, each marked ``@planned("0.5")`` with the release
   that plans it. The checker tries the others first, and refuses as planned a call or
   an operator that only a planned declaration takes.
2. **A table in the checker for calls,** of each function, the class of an argument,
   and the release, beside the table of operator methods.
3. **Planned for any argument of a class TyPy does not cover yet,** such as ``str``:
   a call no overload takes is planned when one of its arguments is a ``str``. Calls
   CPython also refuses, such as ``abs('x')``, would be planned rather than errors.

Decision
--------

Option 1. A function or a method of ``crates/typy-stdlib/stubs/builtins.pyi`` may
carry ``@planned("RELEASE")``, alone or after ``@overload``:

.. code-block:: python

   @overload
   def min(arg1: int, arg2: int, /, *args: int, key: None = None) -> int: ...
   @overload
   @planned("0.5")
   def min(arg1: str, arg2: str, /, *args: str, key: None = None) -> str: ...

   class str:
       @planned("0.5")
       def __add__(self, value: str, /) -> str: ...

``Builtins`` keeps planned declarations apart from the others, so the classes, the
methods and the functions TyPy runs are what they were. The reader reads a planned
declaration's parameters but not its return annotation, which may name a class the
stub does not declare yet, such as ``float``. A planned function also has an overload
TyPy runs; a built-in whose every form is planned stays a planned name of the checker
(DIA-12).

The checker refuses with ``TY7000`` and the planned release:

- a call of a built-in function that no overload TyPy runs takes and a planned one
  does;
- an operator or a comparison whose methods TyPy runs do not take its operands, when
  a planned method that an operand's class finds, on the class or a class it derives
  from, does.

Anything else no declaration takes stays CPython's ``TypeError``, ``TY2001``,
``TY2002`` or ``TY2006``.

Consequences
------------

- One file says what each built-in takes, now and in a later release; the checker's
  table of planned operator methods goes.
- A planned declaration is precise: ``s + s`` is planned, while ``s + 1``, which
  CPython refuses, stays a type error.
- Implementing a planned overload or method removes its decorator, and the surface
  tables (ADR-0050) then require a program that runs it.
- The stub may declare a planned method whose result names a class it does not
  declare, which a method TyPy runs may not.

Related requirements
--------------------

DIA-12, LIB-01, EXP-02, EXP-06.

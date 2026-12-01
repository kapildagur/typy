ADR-0015: Accept an int where a float is declared
=================================================

Status
------

Accepted

Date
----

2026-12-01

Context
-------

The specification of Python's type system lets an ``int`` stand where a ``float`` is
declared, and an ``int`` or a ``float`` where a ``complex`` is declared. Programs rely
on it everywhere: ``f(1)`` for a parameter annotated ``float``, ``math.sqrt(2)``,
``total: float = 0``. CPython converts nothing: the value stays an ``int``, so
``x: float = 1`` followed by ``print(x)`` prints ``1``, and ``isinstance(x, float)`` is
false.

typy-lang refused such a program, so that every ``float`` could be held as a bare
IEEE double in a register or in 8 bytes of a list. That made TyPy narrower than the
language mypy and every other checker accept, against ADR-0012, and made users write
``f(1.0)`` where Python needs no such thing.

Options considered
------------------

1. **Refuse an int where a float is declared,** as typy-lang. Every ``float`` is a
   bare double; ordinary programs fail to compile.
2. **Accept it and convert the int to a float.** Fast, but ``x: float = 1`` prints
   ``1.0`` where CPython prints ``1``, which breaks CPython's meaning (STD-01).
3. **Accept it and keep the int.** A place declared ``float`` that may receive an
   ``int`` holds a ``float`` or an ``int``, told apart by a tag; the compiler keeps a
   bare double wherever it proves that no ``int`` arrives.

Decision
--------

Option 3. An ``int`` is accepted where a ``float`` is declared, and an ``int`` or a
``float`` where a ``complex`` is declared, as the typing specification has it. The
value keeps its own type and CPython's behaviour: its text, ``type()``,
``isinstance`` and the arithmetic of mixed operands (EXP-02). The compiler sees the
whole program, so it decides for each variable, attribute, parameter and container
whether an ``int`` can reach it, and only those places carry the tag.

Consequences
------------

- Programs written for CPython and mypy compile without ``1.0`` in place of ``1``.
- Arithmetic on a tagged place tests the tag first; code whose ``float`` places
  receive only floats runs as before. The speed targets (NFR-08, NFR-09) measure the
  cost.
- A ``list[float]`` into which no ``int`` is stored keeps 8 bytes per item (MEM-02);
  one that receives an ``int`` takes the tagged layout, which the detailed design of
  the runtime fixes.
- The checker and the lowering of TyPy's intermediate representation carry the
  analysis of where an ``int`` can arrive.

Related requirements
--------------------

TYP-11, EXP-02, MEM-02, NFR-08, NFR-09.

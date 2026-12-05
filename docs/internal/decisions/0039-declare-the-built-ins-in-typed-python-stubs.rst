ADR-0039: Declare the built-ins in typed Python stubs
=====================================================

Status
------

Accepted

Date
----

2026-12-05

Context
-------

Release 0.5 checks calls of the built-ins of LIB-01, several of them overloaded:
``abs`` of an ``int`` is an ``int`` and of a ``float`` a ``float``. Its operators are
the special methods of the built-in classes, as Python defines them: ``1 + 2.0`` is
``float.__radd__``, and a ``bool`` is an ``int`` because ``bool`` derives from it.
The architecture plans ``typy-stdlib`` as the supported standard library in typed
Python with typeshed's signatures, and later releases add classes of the program whose
special methods the same operators call (CLS-07).

Options considered
------------------

1. **A stub in typed Python,** ``builtins.pyi`` in ``typy-stdlib``, with typeshed's
   signatures cut to what TyPy provides, read by TyPy's own parser and checker; the
   built-in classes are classes with methods, and the operators resolve through them.
2. **A table in Rust** of the built-ins' signatures and of each operator's result for
   each pair of types, moved to stubs when the standard library grows.

Decision
--------

Option 1. The built-ins are declared in ``crates/typy-stdlib/stubs/builtins.pyi``. The
checker reads the stub once a process, and resolves operators, truth and calls through
the classes and functions it declares. The stub may use what user code cannot yet,
such as ``@overload`` and ``object`` as a parameter type. The runtime implements each
built-in under its qualified name.

Consequences
------------

- One model for every class: ``int`` and a program's class are typed by one rule, so
  operator methods of program classes (CLS-07) add no second path.
- The checker resolves overloads from 0.5, for the stubs; programs may write
  ``@overload`` from 0.11 (TYP-31).
- More work before the first program runs: the checker reads classes and overloads
  from the start.
- The reference of the built-ins can be generated from the same file.

Related requirements
--------------------

LIB-01, LIB-09, EXP-02, EXP-06, EXP-10, CLS-07, TYP-31.

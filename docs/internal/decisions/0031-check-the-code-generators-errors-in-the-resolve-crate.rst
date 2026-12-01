ADR-0031: Check the code generator's errors in the resolve crate
================================================================

Status
------

Accepted

Date
----

2026-12-01

Context
-------

RES-04 and RES-05 refuse, in release 0.4, every source CPython's compiler refuses after
parsing, and RES-06 reports the error CPython reports first. CPython finds about thirty
of these errors in its code generator, ``codegen.c``, not in its symbol table:
``return`` outside a function, ``break`` outside a loop, a repeated keyword argument,
the rules of patterns, starred unpacking, a type parameter without a default after one
with a default, and more than 21 blocks of one function open at once. Of the sources
of CPython's ``Lib`` and its snippets that ``ast.parse`` accepts, 236 are refused by the
code generator and 465 by the symbol table.

The code generator walks the tree in an order of its own: a class body before its
bases, a value before its targets, the annotations of a module after its body, and a
``finally`` body again each time a ``return``, a ``break`` or a ``continue`` unwinds
through it. It never compiles some subtrees: a variable's annotation in a function,
an annotation whose target is an attribute, every annotation under ``from __future__
import annotations``. Its errors come after every error of the symbol table, whatever
their lines.

TyPy's code generator is planned for 0.5 and emits native code, not CPython's
bytecode, so it walks the tree in its own order.

Options considered
------------------

1. **Raise them in TyPy's code generator.** 0.4 then accepts what CPython refuses, and
   the error reported first follows TyPy's code generation, not CPython's.
2. **Raise them during the symbol table's first pass.** One walk fewer, but a code
   generator's error would then win over an error of the symbol table's second pass,
   which CPython reports first.
3. **A third pass in ``typy-resolve``,** after the symbol table, that walks the tree as
   ``codegen.c`` walks it, keeps its stack of open blocks (loops, ``try``, ``with``,
   ``except*``, handlers) and raises its errors in its order. It generates no code.

Decision
--------

Option 3. ``typy-resolve`` runs three passes: the symbol table's two, then the checks of
the code generator. The checks read the table, as ``codegen.c`` does, to tell a module
from a function or an async function.

Consequences
------------

- 0.4 refuses what CPython 3.15 refuses after parsing, and reports the same first error;
  the tests compare both with ``compile()`` over the 449 sources of the research and
  every source of CPython's ``Lib`` and its snippets.
- The checks follow CPython's default optimisation level, 0: the test and the message
  of an ``assert`` are checked, and a docstring is kept, so a docstring holding a lone
  surrogate is refused as CPython refuses it.
- A mapping pattern's duplicate keys are found after the folding CPython does first,
  so ``-0`` and ``0`` or ``1`` and ``1.0`` are the same key: the checks fold constants
  and compare them as Python compares them.
- The order of the checks must follow ``codegen.c`` when a new CPython changes it; the
  error tests show where it differs.
- TyPy's code generator then needs none of these checks.

Related requirements
--------------------

RES-04, RES-05, RES-06.

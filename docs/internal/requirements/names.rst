4.5 Names and scopes
====================

.. list-table::
   :header-rows: 1
   :widths: 11 69 10 10

   * - ID
     - Requirement
     - Priority
     - Release
   * - RES-01
     - Each name shall be bound in the scope that CPython's compiler gives it, local, global, free, cell or class, with the annotation scopes and type parameter scopes of LR 4.2.3, as CPython's ``symtable`` module reports it, except that a load of ``__debug__``, which the compiler reads as a constant before it builds its table, binds no name (LR 4.2).
     - M
     - 0.4
   * - RES-02
     - A binding CPython's compiler refuses, such as ``nonlocal`` of a name no enclosing function binds or a name declared ``global`` after its use, shall be refused with CPython's message and line (LR 7.12, 7.13).
     - M
     - 0.4
   * - RES-03
     - A private name in a class shall be mangled as LR 6.2.2.1 defines.
     - M
     - 0.4
   * - RES-04
     - A source CPython's compiler refuses after parsing it, for a statement or an expression where the language does not allow it, such as ``return`` or ``yield`` outside a function, ``break`` or ``continue`` outside a loop, ``await`` outside an async function, or a ``from __future__`` import after other statements, shall be refused with CPython's message and place; this meets, in 0.4, the misplaced future import of LIB-29 (LR 6.2.9, 6.4, 7.6, 7.9, 7.10, 7.11.1).
     - M
     - 0.4
   * - RES-05
     - Any other source CPython's compiler refuses after parsing it, such as one that repeats a keyword argument, binds a name twice in one pattern, has more starred targets or values than CPython allows, puts a type parameter without a default after one with a default, or keeps more loops, ``try`` and ``with`` blocks open at once than CPython's limit of 21, shall be refused with CPython's message and place (LR 6.3.4, 7.2, 8.6, 8.10).
     - M
     - 0.4
   * - RES-06
     - Of several errors CPython's compiler finds after parsing a source, TyPy shall report the one CPython reports: the first error of its symbol table's first pass, else of its second pass, else of its code generation, each pass in the order CPython walks the tree.
     - M
     - 0.4

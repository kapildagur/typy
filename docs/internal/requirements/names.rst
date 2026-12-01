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
     - Each name shall be bound in the scope that CPython's ``symtable`` module gives it, local, global, free, cell or class, with the annotation scopes and type parameter scopes of LR 4.2.3 (LR 4.2).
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

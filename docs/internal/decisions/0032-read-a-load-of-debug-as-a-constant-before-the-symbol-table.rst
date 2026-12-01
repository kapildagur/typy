ADR-0032: Read a load of ``__debug__`` as a constant before the symbol table
============================================================================

Status
------

Accepted

Date
----

2026-12-01

Context
-------

CPython's compiler preprocesses the tree before it builds its symbol table, and turns
every load of ``__debug__`` into the constant ``True``, at its default optimisation
level. Its table therefore never holds a ``__debug__`` it only reads. CPython's
``symtable`` module builds the table without that step, and lists ``__debug__`` as a
global name. The two differ in their errors too: in a function,
``print(__debug__)`` and then ``global __debug__`` compile, but the ``symtable`` module
refuses them, as the name was used before its declaration.

Options considered
------------------

1. **Match the compiler.** The table is the one CPython compiles with, and the errors
   are the ones ``compile()`` raises. The tests drop, from the ``symtable`` module's
   dump, a ``__debug__`` that is only read.
2. **Match the ``symtable`` module,** as RES-01 first said. The table equals the
   module's dump without exception, but TyPy then refuses a source CPython compiles.

Decision
--------

Option 1. ``typy-resolve`` reads a load of ``__debug__`` as a constant before its first
pass, and records no name for it. A store or a deletion of ``__debug__`` is still
refused, as CPython refuses it. RES-01 says so.

Consequences
------------

- The table oracle drops a ``__debug__`` symbol whose only flag is a use, and documents
  that difference; the error oracle compares with ``compile()`` and needs none.
- When TyPy adds an optimisation level, ``__debug__`` becomes ``False`` under it, as in
  CPython; nothing else changes.

Related requirements
--------------------

RES-01, RES-02.

ADR-0035: Answer what a name is with questions its symbol answers
=================================================================

Status
------

Accepted

Date
----

2026-12-05

Context
-------

ADR-0030 ports ``symtable.c`` into ``typy-resolve`` and keeps its types: among them
``Flags``, CPython's eleven ``DEF_`` flags and ``USE`` with CPython's names and bits.
As built, ``Flags`` is public: ``Symbol::flags()`` returns it, and a caller asks
``flags.contains(Flags::DEF_PARAM)``. ADR-0030 names the cost among its consequences:
the public API holds CPython's internal flags, which a later CPython can change.

Those bits are how ``symtable.c`` stores the facts of a name, not what a caller wants
to know. The checker and the code generator of 0.5 ask whether a name is a parameter,
is assigned or is read. Python's documented ``symtable`` module answers the same
questions over the same bits, with ``Symbol.is_parameter()``, ``is_assigned()``,
``is_referenced()`` and the like, and keeps the bits in its private ``_symtable``.

0.4.0 is not released, so the API can still change without a deprecation.

Options considered
------------------

1. **Keep ``Flags`` public,** as built. The smallest API, but every caller reads
   CPython's bit words, and a flag CPython adds, removes or renumbers changes TyPy's
   API with it.
2. **Questions on ``Symbol``,** one for each flag, named as the ``symtable`` module
   names them; ``Flags`` is internal to the crate. The passes keep the bits, so the
   port stays line for line with ``symtable.c``.
3. **Both.** Two ways to ask one fact, against the rule of one name for one concept,
   and the bits stay part of the API.

Decision
--------

Option 2. ``Symbol`` answers eleven questions, each for one flag:

.. list-table::
   :header-rows: 1
   :widths: 45 55

   * - Question
     - CPython's flag
   * - ``is_declared_global()``
     - ``DEF_GLOBAL``
   * - ``is_assigned()``
     - ``DEF_LOCAL``
   * - ``is_parameter()``
     - ``DEF_PARAM``
   * - ``is_nonlocal()``
     - ``DEF_NONLOCAL``
   * - ``is_referenced()``
     - ``USE``
   * - ``is_free_in_class()``
     - ``DEF_FREE_CLASS``
   * - ``is_imported()``
     - ``DEF_IMPORT``
   * - ``is_annotated()``
     - ``DEF_ANNOT``
   * - ``is_comprehension_variable()``
     - ``DEF_COMP_ITER``
   * - ``is_type_parameter()``
     - ``DEF_TYPE_PARAM``
   * - ``is_comprehension_cell()``
     - ``DEF_COMP_CELL``

``Symbol::flags()`` and ``Flags`` leave the public API. The questions take the names
of the ``symtable`` module's, written in full where it abbreviates: ``is_comp_iter``
is ``is_comprehension_variable``, ``is_comp_cell`` is ``is_comprehension_cell`` and
``is_free_class`` is ``is_free_in_class``. ``scope()`` stays, an enum, where the module
asks ``is_local()``, ``is_global()`` and ``is_free()``. The rest of ADR-0030 stands.

Consequences
------------

- A caller reads what a name is, and no bit layout of CPython's is part of TyPy's API.
  A flag CPython adds is a new question, which a minor release adds without breaking a
  caller.
- The table oracle writes each symbol's flags from its answers, so every answer is
  compared with CPython's flag word over CPython's ``Lib`` and the committed cases. An
  oracle test fails when CPython's flags are not exactly those the questions answer
  for, so a flag CPython adds is seen.
- The bits are tested inside the crate against ``pycore_symtable.h``, as before; no
  public test reads them.

Related requirements
--------------------

RES-01.

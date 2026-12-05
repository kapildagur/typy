Resolve names and scopes
========================

``typy-resolve`` gives the symbol table CPython's compiler builds for a parsed
module: a table for each block, the names each holds, and the scope each name
resolves to. It also reports the errors CPython's compiler raises once a module
parses, such as ``'break' outside loop``.

Resolve a module
----------------

``resolve_module`` takes the ``ModModule`` the parser gives and the ``Source`` it
was parsed from. It returns a ``SymbolTable``, or the first error:

.. literalinclude:: /../crates/typy-resolve/examples/resolve.rs
   :language: rust

It prints:

.. literalinclude:: /../crates/typy-resolve/examples/resolve.out
   :language: text

``count`` is a cell of ``counter``, as ``add`` reads it, and free in ``add``. The
tables, names and scopes are those of Python's ``symtable`` module for the same
source.

Read the tables
---------------

``SymbolTable::module()`` gives the module's table, named ``top``, and
``tables()`` gives every table, each before the tables inside it. A ``Table``
has:

.. list-table::
   :header-rows: 1
   :widths: 30 70

   * - Method
     - Gives
   * - ``kind()``
     - ``TableKind``: ``Module``, ``Class``, ``Function``, ``Annotation``,
       ``TypeAlias``, ``TypeParameters`` or ``TypeVariable``; ``name()`` gives
       CPython's name of it, such as ``FUNCTION``
   * - ``name()``
     - ``top``, the name of a function, a class or a type alias, ``<lambda>``,
       ``<genexpr>`` or ``__annotate__``
   * - ``start()``
     - The offset of the source the table's line is taken from, such as the
       ``def`` of a function; ``LineIndex`` gives the line. The module has none.
   * - ``is_nested()``
     - Whether the block is inside a function, or inside a nested block
   * - ``parameters()``
     - The parameters, in order, implicit ones such as ``.0`` included
   * - ``symbols()``, ``symbol(name)``
     - The names the block holds, sorted by name, or one of them
   * - ``children()``
     - The tables of the blocks inside, in the order CPython's compiler visits
       them

The tables are CPython 3.15's, so they hold what its compiler adds:

- Every function has an annotation table, ``__annotate__``, even without
  annotations, and annotations of a module or a class are read in one too.
- A list, set or dict comprehension has no table of its own: its names are in the
  block around it, as CPython inlines it. A generator expression keeps its table,
  ``<genexpr>``.
- A private name used inside a class is mangled: ``__balance`` in
  ``class Account`` is ``_Account__balance``. ``mangle`` gives that name.
- Names you never write appear where CPython adds them, such as ``.0``, the
  iterator a comprehension or a generator expression receives, and
  ``__class__`` in a class whose methods call ``super()``.
- A read of ``__debug__`` is a constant and records no name, as CPython's
  compiler reads it before it builds the table.

Ask what a name is
------------------

A ``Symbol`` gives its ``name()``, mangled as the table holds it, its
``scope()``, and answers what its block does with the name. Each answer has the
name of the method of Python's ``symtable.Symbol`` that gives it:

.. list-table::
   :header-rows: 1
   :widths: 45 55

   * - ``Symbol``
     - Python's ``symtable.Symbol``
   * - ``is_parameter()``
     - ``is_parameter()``
   * - ``is_assigned()``
     - ``is_assigned()``
   * - ``is_referenced()``
     - ``is_referenced()``
   * - ``is_imported()``
     - ``is_imported()``
   * - ``is_annotated()``
     - ``is_annotated()``
   * - ``is_declared_global()``
     - ``is_declared_global()``
   * - ``is_nonlocal()``
     - ``is_nonlocal()``
   * - ``is_type_parameter()``
     - ``is_type_parameter()``
   * - ``is_comprehension_variable()``
     - ``is_comp_iter()``
   * - ``is_comprehension_cell()``
     - ``is_comp_cell()``
   * - ``is_free_in_class()``
     - ``is_free_class()``
   * - ``scope() == Scope::Free``, ``scope() == Scope::Cell``
     - ``is_free()``, ``is_cell()``

``Scope`` is ``Local``, ``GlobalExplicit``, ``GlobalImplicit``, ``Free`` or
``Cell``, and ``name()`` gives CPython's name of it, such as
``GLOBAL_IMPLICIT``. There is no class scope: a name bound in a class body is
``Local`` in the class's table.

Errors after parsing
--------------------

A module the parser accepts can still be refused by CPython's compiler.
``resolve_module`` refuses it with CPython's message, class and place:

- code where the language does not allow it, such as ``return`` outside a
  function, ``break`` outside a loop, ``await`` outside an async function, or a
  ``from __future__`` import after other statements;
- bindings CPython refuses, such as ``nonlocal x`` where no enclosing function
  binds ``x``, or ``global x`` after ``x`` is used;
- a keyword argument repeated, a name bound twice in one pattern, a mapping
  pattern that repeats a key, more starred targets than CPython allows, or more
  than 21 loops, ``try`` and ``with`` blocks open at once.

Of several errors, it reports the one CPython reports, whatever their lines. An
expression nested deeper than 50,000 levels is refused with ``RecursionError``.

For these errors CPython counts the offset in bytes of UTF-8, where it counts a
syntax error's in characters. In a line of ASCII the two agree; in another line,
count the bytes from the start of the line to ``span.start()`` and add 1.

``place()`` is ``None`` where CPython gives an error no place: a docstring that
holds a lone surrogate, which is a ``UnicodeEncodeError``; a ``break``,
``continue`` or ``return`` that leaves an ``except*`` handler, or a ``finally``
body that opens a 22nd block, once the statement has left a ``with`` statement
or a ``try`` statement with a ``finally``; and a mapping pattern that repeats an
integer key of more than 4,300 digits, a ``ValueError``, as CPython cannot write
the key in its message.

CPython's warnings after parsing, such as the ``SyntaxWarning`` of ``x is 1``,
are not reported yet; a later release adds them.

Deep modules
------------

``resolve_module`` runs on a thread of its own, with a stack of 64 MiB in a
release build and 1 GiB in a debug build, so a deeply nested module does not
overflow the stack of the thread that calls it. When a thread cannot be started,
it runs on the calling thread.

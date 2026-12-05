Detailed design of the resolver
===============================

.. list-table::
   :widths: 25 75

   * - Document
     - Detailed design of the resolver
   * - Version
     - 0.16
   * - Status
     - Draft
   * - Owner
     - TyPy contributors
   * - Last updated
     - 2026-12-05

1. Purpose and scope
--------------------

This document describes how the crate ``typy-resolve`` meets the requirements of names
and scopes, RES-01 to RES-06, with NFR-39 and NFR-40, in release 0.4, under
:doc:`ADR-0030 <../decisions/0030-port-cpythons-symbol-table-into-the-resolve-crate>`,
:doc:`ADR-0031
<../decisions/0031-check-the-code-generators-errors-in-the-resolve-crate>`,
:doc:`ADR-0032 <../decisions/0032-read-a-load-of-debug-as-a-constant-before-the-symbol-table>`
and :doc:`ADR-0033 <../decisions/0033-report-the-errors-after-parsing-as-the-parsers-syntax-error>`.
It builds on the :doc:`parser's design <parser>`, whose tree it reads. Given a module
the parser accepted, the crate gives CPython's symbol table of it, or the first error
CPython's compiler raises after parsing. Its behaviour is that of CPython 3.15.2's
``symtable.c`` and of the checks of ``codegen.c`` and ``compile.c``; the names here are
the names in the code.

The module graph of a project, which follows imports from module to module, is planned
with modules and packages in 0.7 (MOD-01 onward); this crate reads one module.

2. Package layout
-----------------

.. list-table::
   :header-rows: 1
   :widths: 30 70

   * - Path
     - Holds
   * - ``src/table.rs``, ``src/table/``
     - ``SymbolTable``, ``Table``, ``TableKind``, ``Symbol``, ``Flags`` and ``Scope``,
       and the facts of a block the passes share
   * - ``src/mangle.rs``
     - Private name mangling (RES-03), ``_Py_Mangle`` and ``_Py_MaybeMangle``
   * - ``src/visit.rs``, ``src/visit/``
     - The first pass: ``Visitor`` and the recording of names, then ``statements``,
       ``expressions``, ``comprehensions``, ``definitions`` for functions, classes,
       ``type`` statements, type parameters and annotations, ``patterns``, and
       ``future``, which finds the future imports that open the module
   * - ``src/analyze.rs``, ``src/analyze/``
     - The second pass: ``analyze_block`` and the order of the children, then
       ``names`` for ``analyze_name`` and its errors, ``inline`` for
       ``inline_comprehension``, and ``cells`` for ``analyze_cells``,
       ``drop_class_free`` and ``update_symbols``
   * - ``src/checks.rs``, ``src/checks/``
     - The third pass, the checks of the code generator: the code units in
       ``checks.rs``, the stack of open blocks and its unwinding in ``frames``, then
       ``statements``, ``handlers`` for ``try`` and ``with``, ``definitions``,
       ``expressions``, ``comprehensions``, ``docstrings``, ``patterns``, and
       ``constants``, the folding, equality and ``repr`` of the constants of patterns
   * - ``src/tree.rs``
     - The views of the tree the passes read alike: ``Function`` for a ``def`` and an
       ``async def``, and ``Comprehended`` for the four kinds of comprehension, each
       with the ``NodeKey`` of its node
   * - ``src/resolve.rs``
     - ``resolve_module``: the three passes and the error they give, on a thread of
       their own
   * - ``src/lib.rs``
     - The public API of section 3
   * - ``tests/oracle.rs``, ``tests/oracle/``
     - The oracle tests: ``cpython_mangle.py`` gives the names CPython mangles,
       ``cpython_constants.py`` the flags, scopes and table kinds of its symbol table,
       ``cpython_symtable.py`` dumps CPython's tables, ``cpython_compile.py`` gives
       ``compile()``'s errors, and ``scope_cases.py`` holds the sources CPython's
       ``Lib`` does not reach
   * - ``tests/support/dump.rs``, ``tests/support/place.rs``
     - The dump of the tables in the oracle's form, and the place of an error as
       CPython gives it, shared by the unit tests and the oracle tests
   * - ``tests/depth.rs``
     - The depth of expression a release build holds on the resolver's thread
   * - ``tests/support/error_cases.rs``, ``tests/support/error_cases/``
     - The error table: sources CPython refuses after parsing them, each with the error
       its ``compile()`` raises, and sources it compiles, shared by the tests of each
       pass, ``tests/errors.rs`` and the oracle tests
   * - ``tests/errors.rs``
     - ``resolve_module`` against every case of the error table
   * - ``benches/throughput.rs``
     - The benchmark of NFR-40's speed
   * - ``fuzz/``
     - The fuzz target, a workspace of its own (NFR-39)

``typy-resolve`` depends on ``typy-lexer`` and ``typy-parser``. ``make/layout.toml``
lists its layers, which ``make layout-check`` enforces:

.. list-table::
   :header-rows: 1
   :widths: 25 75

   * - Module
     - May use
   * - ``table``, ``mangle``
     - No other module of the crate
   * - ``tree``
     - ``table``: each view carries the ``NodeKey`` of its node
   * - ``visit``
     - ``table``, ``mangle`` and ``tree``: the first pass records facts in the tables
   * - ``analyze``
     - ``table``: the second pass reads and completes them
   * - ``checks``
     - ``table`` and ``tree``: the third pass reads the facts of the blocks, as the code
       generator reads the symbol table
   * - ``resolve``
     - Every other module: it runs the passes in order

3. Public API
-------------

.. list-table::
   :header-rows: 1
   :widths: 30 70

   * - Name
     - What it is
   * - ``mangle(class_name, name)``
     - A private name as CPython reads it inside a class (RES-03), for the names the
       table holds and for the attributes the passes after it compile
   * - ``resolve_module(module, source)``
     - The ``SymbolTable`` of a ``ModModule`` parsed from ``source``, or the first
       ``SyntaxError`` CPython's compiler raises for it after parsing; the source
       places a few errors as CPython does, by their lines
   * - ``SymbolTable``
     - The tables of a module: ``module()`` gives the module's table, named ``top``,
       and ``tables()`` every table, each before the tables inside it
   * - ``Table``
     - One block: its ``kind()``, ``name()``, ``start()``, the offset CPython takes
       its line from, or ``None`` for the module, which CPython gives no line,
       ``is_nested()``, its ``parameters()`` in order, its ``symbols()``, sorted by
       name, ``symbol(name)``, and its ``children()`` in CPython's order
   * - ``TableKind``
     - ``Module``, ``Class``, ``Function``, ``Annotation``, ``TypeAlias``,
       ``TypeParameters`` or ``TypeVariable``, with ``name()``, CPython's name of
       it, and ``is_function_like()``; non-exhaustive
   * - ``Symbol``
     - A name as the table holds it, mangled, with its ``scope()`` and the answers to
       eleven questions, one for each of CPython's flags (ADR-0035):
       ``is_declared_global()``, ``is_assigned()``, ``is_parameter()``,
       ``is_nonlocal()``, ``is_referenced()``, ``is_free_in_class()``,
       ``is_imported()``, ``is_annotated()``, ``is_comprehension_variable()``,
       ``is_type_parameter()`` and ``is_comprehension_cell()``
   * - ``Scope``
     - ``Local``, ``GlobalExplicit``, ``GlobalImplicit``, ``Free`` or ``Cell``, with
       ``name()``, CPython's name of it, such as ``GLOBAL_IMPLICIT``; non-exhaustive

The tables are values the passes build once: a caller reads them and changes nothing.
A table's symbols are sorted by name rather than kept in CPython's order, as CPython
inserts the names a block only passes through in the order of a hash set, which changes
from one run to the next, and its compiler sorts them too.

An error is ``typy_parser::SyntaxError`` (ADR-0033), whose ``ErrorClass`` gains
``UnicodeEncodeError`` for a docstring that holds a lone surrogate. Its ``place()`` is
the bytes of the node CPython places it at, or ``None`` for an error CPython places
nowhere (ADR-0034).

4. The symbol table
-------------------

A table is a block of CPython's: the module, a class body, a function, a lambda, a
comprehension or a generator expression, an annotation scope, the value of a ``type``
statement, the type parameter list of a generic definition, or one bound, constraint
tuple or default of a type parameter.

.. list-table::
   :header-rows: 1
   :widths: 25 75

   * - Construct
     - Tables, in the order they are entered
   * - ``def f(...)``
     - ``Annotation`` named ``__annotate__``, even without annotations, then
       ``Function`` ``f``
   * - ``def f[T](...)``
     - ``TypeParameters`` ``f``, holding the ``TypeVariable`` tables, the
       ``Annotation`` and the ``Function``
   * - ``lambda``
     - ``Function`` ``<lambda>``, with no annotation table
   * - ``class C``, ``class C[T]``
     - ``Class`` ``C``; for a generic class, ``TypeParameters`` ``C`` around its
       ``TypeVariable`` tables, its bases and keywords, and the ``Class``
   * - ``type A = v``, ``type A[T] = v``
     - ``TypeAlias`` ``A``, inside ``TypeParameters`` ``A`` when generic
   * - ``x: A`` in a module or a class
     - one ``Annotation`` table per block, created by the first such statement
   * - a comprehension, a generator expression
     - ``Function`` ``<listcomp>``, ``<setcomp>``, ``<dictcomp>`` or ``<genexpr>``

Every block but the module and a class is function-like: its names are visible to
the blocks inside it, and its cells are found. A table's children are in the order the
first pass enters them, which is neither source nor evaluation order: a ``def``'s
defaults before its decorators, a dict display's keys before its values, a dict
comprehension's value before its key, ``a if t else b`` as ``t``, ``a``, ``b``.

Each symbol carries ``Flags``, the facts the first pass records, and a ``Scope``, which
the second pass decides. ``Flags`` keeps CPython's names and bits, ``DEF_BOUND`` among
them, inside the crate, so the passes read as ``symtable.c`` does; a caller asks the
symbol's questions instead (ADR-0035). There is no class scope: a name bound in a class body is
``Local`` in the class's table, and what a class lets its methods see is the
analysis's. The table also holds the names CPython adds:

.. list-table::
   :header-rows: 1
   :widths: 30 70

   * - Name
     - When
   * - ``.0``
     - the iterator parameter of a comprehension or a generator expression
   * - ``.format``
     - the parameter of an annotation, type alias or type variable table
   * - ``.type_params``, ``.generic_base``, ``__type_params__``
     - a generic class
   * - ``.defaults``, ``.kwdefaults``
     - a generic function; the second only with a keyword-only default
   * - ``__classdict__``
     - a block that can see a class: its annotation and type scopes, and every
       method's annotation table
   * - ``__class__``
     - any function-like block that loads ``super``
   * - ``__conditional_annotations__``
     - a module with an annotated assignment, a class with one inside ``if``,
       ``for``, ``while``, ``try``, ``with`` or ``match``

``from __future__ import annotations`` leaves the annotation tables out of the tree,
as CPython builds them but never attaches them.

5. The first pass
-----------------

The first pass's state is a ``Visitor``, CPython's ``struct symtable``: the blocks made
so far, the stack of blocks the walk is in, the module's block, the class whose names
are mangled, the module's future features, and how deep the walk is. Each block's facts are a ``Block``, CPython's ``_symtable_entry``,
reached by its ``BlockId``: its names with their flags in the order each was first
seen, as the analysis reads them in that order, its parameters, its children and its
``global`` and ``nonlocal`` directives. ``add_def`` records a name as CPython's
``symtable_add_def`` does: it refuses a binding or deletion of ``__debug__``, mangles the
name, refuses a second parameter or type parameter of it by the name as written,
refuses an iteration variable of a comprehension that names a walrus target, adds a
parameter to the parameters, and marks a ``global`` name in the module's block too.
An implicit name CPython adds, such as ``.0``, ``.type_params`` or ``__classdict__``,
and a ``global`` or ``nonlocal`` declaration go to ``record``, which only joins the
flags, as none of those checks can refuse them. So each error the pass can return is
one a source reaches.

``visit`` walks the module in ``symtable.c``'s order and records, for each name of
each block, its flags: ``DEF_LOCAL`` for a store or a deletion, ``USE`` for a load,
``DEF_PARAM`` for a parameter, ``DEF_GLOBAL`` and ``DEF_NONLOCAL`` for the
declarations, ``DEF_IMPORT``, ``DEF_ANNOT``, ``DEF_COMP_ITER`` and
``DEF_TYPE_PARAM``. It mangles each name first (section 6). It reads a load of
``__debug__`` as the constant CPython's preprocessing makes of it, and records nothing
(ADR-0032). Rules that are easy to miss:

- ``x += 1`` records ``DEF_LOCAL`` and no ``USE``; ``del x`` binds ``x``; ``x: int``
  without a value makes ``x`` local.
- ``global x`` anywhere sets ``DEF_GLOBAL`` on ``x`` in the module's table too.
- A walrus in a comprehension binds its target in the nearest enclosing block that is
  not a comprehension, passing over annotation scopes: in a function it is
  ``DEF_LOCAL`` there and ``DEF_NONLOCAL`` in the comprehension, at module level
  ``DEF_GLOBAL`` in both.
- An annotation of a variable in a function body is never evaluated, so its names are
  not recorded, but a lambda or a comprehension inside it opens a table that records
  its own.
- Loading ``super`` adds a use of ``__class__``.

The pass raises the errors CPython's first pass raises, at the first offending node in
its walking order: a duplicate parameter or type parameter, a ``global`` or
``nonlocal`` after a use, an assignment, an annotation or a parameter of the name, a
store or deletion of ``__debug__``, a late ``from __future__`` import, a lazy import
inside a function, a class or a ``try``, ``import *`` outside the module, the walrus
errors of comprehensions, ``yield``, ``await`` and the walrus in annotation and type
scopes, ``yield`` in a comprehension, ``await``, ``async with``, ``async for`` and
asynchronous comprehensions outside an async function, and ``__classdict__`` as a type
parameter.

The walk counts how deep it is in expressions, as CPython's ``ENTER_RECURSIVE`` does,
and refuses an expression nested deeper than ``MAX_DEPTH``, 50,000 levels, with
CPython's ``RecursionError: maximum recursion depth exceeded during compilation`` at
the node past the limit. CPython refuses a chain of operations between 22,674 and
47,409 levels deep, by its build, so every source it compiles passes. CPython counts
statements, patterns and type parameters too; the walk does not, as they never come
near the limit: the lexer allows 100 levels of indentation and 200 nested brackets,
and the parser 6,000 levels of other nesting. Only a left-recursive chain, such as
``a + a + ...`` or ``a.b.c``, grows deeper. The walk recurses once for each level, so
``resolve_module`` runs the passes on a thread of their own, as ``parse_module`` runs
the parser. At ``MAX_DEPTH`` the deepest of the three passes takes between 8 and 16 MiB
of stack in a release build, and at most 448 MiB in a debug build, whose frames are
larger; the thread's stack is 64 MiB in a release build and 1 GiB in a debug build. The stack is
address space, and only the pages a walk touches take memory. When the thread cannot
be started, the passes run on the caller's thread.

6. Mangling
-----------

Inside a class, and every block nested in it until another class, a name that starts
with ``__`` becomes ``_`` and the class's name without its leading underscores and the
name. A name that ends with ``__`` or holds a dot is kept, and so is every name of a
class named only with underscores. In the type parameter table of a generic class
only the type parameters are mangled, so a generic class's bases are read as a plain
class's are. Mangling applies to every name a table records, attributes, the module of
``import __m``, which imports ``_C__m``, and the member of ``from m import __f``; it does
not apply to keyword arguments, to the ``__name__`` of a ``def`` or a ``class``, or to
string contents.

7. The second pass
------------------

``analyze`` resolves every symbol's scope as ``symtable.c``'s ``analyze_block`` does:
from the module down, each block with the names bound in the function-like blocks
around it and the type parameters around it, ``Visible``, each copied for each child
so siblings do not see one another's changes. A class's own names are not visible in
the blocks inside it: they see what the class saw, with ``__class__``,
``__classdict__`` and ``__conditional_annotations__`` added. ``analyze_name`` gives,
in the block's order of first sight, the first of:

1. ``DEF_GLOBAL``: ``GlobalExplicit``, and the name is no longer bound for the
   blocks inside.
2. ``DEF_NONLOCAL``: ``Free``, once a function-like block around binds the name.
3. A binding (``DEF_LOCAL``, ``DEF_PARAM`` or ``DEF_IMPORT``): ``Local``; a binding
   that is no type parameter ends one of the name for the blocks inside.
4. In a block that can see a class, a name the class binds and does not declare
   ``nonlocal``: ``GlobalImplicit``, or ``GlobalExplicit`` when the class declares it
   global. The class is the block's parent, or the one its parent can see.
5. A name a block around binds: ``Free``.
6. Otherwise ``GlobalImplicit``.

The children are analysed in order. A list, set or dict comprehension is then inlined
into its parent, unless the parent can see a class: its table leaves the tree, its
children take its place, and its names join the parent's, its iteration variables as
``DEF_LOCAL|DEF_COMP_ITER``, its cells as ``Cell`` with ``DEF_COMP_CELL``. Inlining one
child before analysing the next is what CPython does, and a later child's scopes depend
on it; the comprehension's block records that it was inlined, as the checks read it. A
function-like block then turns each of its locals that a child reads into a
``Cell``. A class drops ``__class__``, ``__classdict__`` and
``__conditional_annotations__`` from what it passes up; one of them free in a
comprehension inlined into a class is a global of the class. A block that only passes
a free name through to a child records it as ``Free`` with no flags, and a free name a
class or a block that can see one holds gains ``DEF_FREE_CLASS``.

Four things ``symtable.c`` does decide nothing the tables hold, and the port leaves them
out, so that each line of it changes a result a test can see:

- The set of names declared ``global`` around a block: a name found in it and a name
  not found are both ``GlobalImplicit`` in CPython 3.15.
- ``ste_needs_class_closure``, ``ste_needs_classdict`` and ``ste_method``, which only
  the code generator reads, and with the first, the removal from the free names of a
  class name a block inside an inlined comprehension does not read.
- The deletion of the class names from an inlined comprehension's table, which has
  left the tree.
- The test in ``update_symbols`` that skips a free name no block around binds: a block
  reads as free only a name that it or a block around it binds, and a name a block
  declares global it holds, so the test never succeeds.

The pass raises the four errors of ``analyze_name``, each at the first ``global`` or
``nonlocal`` statement of the name in its block: a name both ``nonlocal`` and
``global``, ``nonlocal`` at module level, a ``nonlocal`` no block around binds, and a
``nonlocal`` of a type parameter. A block's names are taken in the order each was first
seen, so the error is that of the first name seen, not of the first declaration.

8. The checks of the code generator
-----------------------------------

``checks`` walks the module as ``codegen.c`` compiles it (ADR-0031): decorators,
defaults and type parameters of a ``def`` before its annotations and its body; a class
body before its bases and keywords; a value before its targets; a ``for``'s iterable
before its target; the annotations of a module or a class after its body; a call's
repeated keywords before its callee. It keeps the stack of blocks ``codegen.c`` keeps,
each loop, ``try``, handler, ``finally``, ``with`` item and ``except*``, and walks a
``finally`` body again each time a ``return``, a ``break`` or a ``continue`` leaves
through it, as CPython compiles it again there. It does not walk what CPython never
compiles: a variable's annotation in a function, the annotation of an attribute or a
subscript, every annotation under ``from __future__ import annotations``.

It raises, at CPython's default optimisation level:

- ``return``, ``yield`` and ``yield from`` outside a function, ``return`` with a value
  in an async generator, ``yield from`` in an async function;
- ``break`` outside a loop, ``continue`` not properly in a loop, and ``break``,
  ``continue`` or ``return`` leaving an ``except*`` handler;
- ``default 'except:' must be last``;
- a starred target alone, a starred expression where one is compiled alone, two
  starred targets in one list, and too many targets before a star;
- a repeated keyword argument;
- a type parameter without a default after one with a default;
- the rules of patterns: a name bound twice, alternatives that bind different names,
  a capture or a wildcard that makes later patterns unreachable, a repeated attribute
  of a class pattern, two stars in a sequence pattern, a duplicate key of a mapping
  pattern, and keys or values that are no literal or attribute;
- a 22nd block open at once in one code unit;
- a docstring holding a lone surrogate, as ``UnicodeEncodeError`` with no place.

A mapping pattern's keys are compared after CPython's folding, so ``-0`` and ``0``,
``1`` and ``1.0``, and ``'ab'`` and ``'a' 'b'`` are the same key, by Python's equality.

The walk keeps the code units CPython compiles: the module, a class body, a function,
a lambda, a comprehension the second pass did not inline, and each annotation scope,
type parameter scope and ``type`` value. An inlined comprehension is compiled in the
unit around it, after its first iterable; any other, in a unit of its own and before
its first iterable, which the unit around evaluates. The first pass binds the block of
each ``def``, ``lambda`` and comprehension to its node, by its ``NodeKey``, as CPython
finds an entry of its table by its node, so the walk reads whether a unit is a
generator or a coroutine, and whether a comprehension was inlined.

Each unit has its own stack of blocks, ``Frame``, with CPython's kinds and its limit of
21. A generator or a coroutine opens one for its body, an asynchronous ``for`` clause
of a comprehension one for itself, so their limits come sooner. ``return``, ``break``
and ``continue`` unwind the stack as ``codegen_unwind_fblock_stack`` does: from the
innermost block out, refusing at an ``except*`` handler, and walking a ``finally`` body
they leave through. A ``finally`` body is walked twice besides: after the ``try`` body,
and inside its own block, for an exception; with 20 blocks open, the second walk is the
one that opens a 22nd.

An error is placed at its node, with three rules of CPython's:

- A ``return`` whose value is a constant on its own line is placed at the value.
- Unwinding through a ``with`` or a ``finally`` clears the place, so an ``except*``
  handler reached after one refuses with no place (ADR-0034).
- A docstring is encoded after its tabs are expanded, so the positions in its message
  count the spaces of each tab, and a run of surrogates is one error.

A pattern is checked as ``codegen_pattern`` compiles it. Each case collects the names
its pattern binds, and a pattern that always matches, a capture or ``_``, may stand
only where nothing after it is unreachable: in a case with a guard or in the last case,
in the last alternative of such a pattern, and inside another pattern. Each alternative
of an or-pattern is checked first, then its names against the first's, then all
against the names bound before. A mapping pattern's keys are checked before the
patterns of its values, and a class pattern's keyword attributes before its arguments.

The constants of patterns are folded first, as CPython's ``fold_const_match_patterns``
folds them: a unary minus or plus of a number, and a sum or a difference of a real
number and an imaginary one, which Python 3.15 computes as ``(r + 0.0, im)`` and
``(r - 0.0, -im)``. An ``int`` too large for a ``float`` is not folded, and is refused
as no literal. A key is compared by Python's equality, so ``1``, ``1.0``, ``True`` and
``1+0j`` are one key, and a big integer is rounded to a ``float`` as Python rounds it.
The repeated key is named by Python's ``repr``: a ``float`` by its shortest digits that
read back the same, a ``complex`` without a ``.0`` in its parts, a ``str`` by
``Text::repr``. An ``int`` of more than 4,300 digits cannot be written, and the error
is then Python's ``ValueError`` with no place, as CPython's message fails to write it.

Five checks of ``codegen.c`` are not ported, as no source reaches them: a lazy import
outside the module and a lazy ``import *``, which the first pass refuses first; and
8,388,607 targets or patterns after a star, which take 16,777,218 bytes at least, more
than a ``Source`` holds. Four things CPython does when it compiles patterns are left
out, as none can refuse a source: the pattern of a last case that is a bare ``_``, and
each ``_`` and ``*_`` inside a sequence or class pattern, which it does not compile;
and the values, keys and classes of patterns, constants, names and attributes, which it
compiles.

9. Errors
---------

``resolve_module`` runs the three passes in order and returns the first error of the
first pass that raises one, whatever their lines (RES-06): an error of the first pass
on the last line wins over an error of the second pass on line 2, which wins over an
error of the checks on line 1. Each pass stops at its first error.

An error is placed at one node, its start and its end, as CPython places it. CPython
counts these offsets in UTF-8 bytes, where it counts the parser's in characters: the
tests convert a span by the pass that raised it. ``'break', 'continue' and 'return'
cannot appear in an except* block`` has no place when the unwinding first passes a
``with`` or a ``try`` body with a ``finally``, as CPython gives it none.

CPython's warnings, such as ``is`` with a literal, wait for DIA-11 in 0.7, and so does
the warning of a ``return`` in a ``finally`` block. A source CPython refuses only because
its own stack overflows is out of scope: between 22,674 levels and ``MAX_DEPTH`` the
crate accepts a chain that CPython, by its build, may refuse (section 5).

10. Verification
----------------

.. list-table::
   :header-rows: 1
   :widths: 20 35 45

   * - Level
     - Where
     - What it proves
   * - Unit
     - ``src/**/tests.rs``, ``src/visit/tests/``, ``src/analyze/tests/``
     - Mangling, each rule and error of the first pass, each rule and error of the
       analysis and inlining, the passes on their thread, the stack of blocks, the
       folding of constants
   * - Checks
     - ``src/checks/tests.rs``
     - Each error of the code generator, in CPython's order and at its place, and
       sources CPython compiles, which pass
   * - Depth
     - ``tests/depth.rs``
     - An expression ``MAX_DEPTH`` levels deep resolves on the resolver's thread in a
       release build, and a deeper one is refused
   * - Error table
     - ``tests/errors.rs``, ``tests/support/error_cases/``
     - ``resolve_module`` refuses each of 538 sources with CPython's class, message and
       place, the first of several errors, and accepts 267 sources CPython compiles
   * - Oracle
     - ``tests/oracle.rs``
     - The tables of every committed case and of every file of CPython's ``Lib`` dump
       as CPython's ``symtable`` module's do; every file and snippet ``ast.parse``
       accepts gets ``compile()``'s error or none; the error table is what CPython
       reports
   * - Fuzz
     - ``fuzz/fuzz_targets/resolve.rs``
     - No module the parser accepts makes the crate panic, a module resolves to the
       same tables or error each time, and every table and error lies inside the source
   * - Benchmark
     - ``benches/throughput.rs``
     - ``resolve_module`` reads CPython's ``Lib`` at 20 MiB a second or faster in a
       release build, parsing not included; it first measured 26

The first pass has no result of its own in the API, so its tests compare a dump of
its blocks with CPython's tables less what the second pass adds: the scope of each
symbol, the flags ``DEF_FREE_CLASS`` and ``DEF_COMP_CELL``, and the symbols that carry
no other flag. A list, set or dict comprehension is compared with the generator
expression of the same clauses, as CPython's table shows it already inlined. The
expected dumps are CPython 3.15.2's, written into the tables of ``src/visit/tests/``:

.. list-table::
   :header-rows: 1
   :widths: 25 75

   * - Table
     - What it holds
   * - ``walk.rs``
     - 44 sources, one or a few constructs each, with the dump CPython's tables give
   * - ``comprehensions.rs``
     - Comprehensions of each kind, each compared with its generator expression
   * - ``depth.rs``
     - A chain CPython compiles passes, and one past ``MAX_DEPTH`` is refused, also as
       the value of a pattern

The second pass is tested with the dumps of both passes, in the oracle's form, against
CPython's: ``src/analyze/tests/scopes.rs`` holds 65 sources, one rule of the analysis or
a few each. The third pass is tested against CPython's ``compile()``, and the folding of
constants also on trees the parser never makes, against CPython's rules. Each rule of
the analysis and of the walk of the third pass was checked by breaking it on purpose:
every break fails a test.

The errors of the three passes are one table, in ``tests/support/error_cases/``: each
case is a name, a source, and the class, message and place CPython 3.15.2's
``compile()`` gives, or none. Sources CPython compiles are cases too. The tests of each
pass check it against the files of the table that are its own, ``tests/errors.rs``
checks ``resolve_module`` against every case, and the oracle checks every case against
CPython, so the table cannot drift from it. A test also checks that no two cases share
a name or a source. The table holds every source of the research's catalogue that
``ast.parse`` accepts, 425 of its 449; the parser refuses the other 24.

.. list-table::
   :header-rows: 1
   :widths: 30 15 55

   * - File
     - Pass
     - What it holds
   * - ``declarations.rs``, ``placement.rs``
     - First
     - The 164 sources of the catalogue whose error is the first pass's
   * - ``propagation.rs``
     - First
     - 63 sources, each with an error in a different part of a construct, so the walk
       is seen to reach every part and to stop there
   * - ``analysis.rs``
     - Second
     - The 13 sources of the catalogue whose error is the second pass's, and 7 where
       the order of names and blocks decides which error is first
   * - ``blocks.rs``, ``definitions.rs``, ``expressions.rs``
     - Third
     - 190 sources: the 70 of the catalogue whose error is the code generator's,
       outside patterns, and 120 that put an error in each place the walk reaches and
       order each pair of places it walks
   * - ``patterns.rs``
     - Third
     - 101 sources: the 48 of the catalogue whose error is a pattern's, and 53 for each
       rule of patterns and each kind of constant a repeated key is named by
   * - ``accepted.rs``
     - None
     - 139 sources CPython compiles: unpacking where it is allowed, loops left through
       ``finally``, generators, 21 open blocks, annotations CPython never compiles,
       docstrings it encodes, and the sources of the first two passes' tables
   * - ``boundaries.rs``
     - None
     - The 128 other sources of the catalogue CPython compiles, beside ones it refuses,
       those it compiles with a warning among them

The table oracle dumps one line for each table, its kind, name, line, whether it is
nested and its parameters, and one for each symbol, its name, scope and flags, sorted
by name, as CPython's ``set`` order of some names changes from run to run. It reads the
flag word from the ``symtable`` module's private ``_table``, as no public predicate
gives ``DEF_GLOBAL``, and drops a ``__debug__`` that is only read (ADR-0032). Over
CPython's ``Lib`` it compares 168,124 tables and 650,247 symbols. ``cases/`` holds the
150 sources of the research that CPython compiles, which reach what ``Lib`` does not,
such as a comprehension that keeps its table in a class's annotation; the 61 it refuses
are cases of the error table. The oracle is tested itself: its reading of every flag
word agrees with each public predicate of the ``symtable`` module, over ``Lib`` and the
cases; its dump is the same under any hash seed; and it drops a ``__debug__`` that is
only read but keeps one that is declared.

The error oracle, ``cpython_compile.py``, gives the error CPython's ``compile()`` raises
for a source, or none, with warnings ignored. Besides the error table, it compares
``resolve_module`` with CPython over the 2,055 files of CPython's ``Lib`` and the 45,027
snippets of those files that ``ast.parse`` accepts. The snippets are the parser
oracle's: each ``str`` constant, its dedented form, and each doctest example in it.
CPython refuses 6 of the files and 695 of the snippets, 10 with the
``UnicodeEncodeError`` of a docstring, and ``resolve_module`` gives each the same error.

.. list-table::
   :header-rows: 1
   :widths: 20 80

   * - Requirement
     - Tests
   * - RES-01
     - The dumps of the first and second passes against CPython's; the table oracle
       over ``Lib`` and the committed cases, which writes each symbol's flags from its
       answers; the oracle of constants, which fails when CPython's flags are not those
       the questions answer for, or its scopes or table kinds differ from the crate's
   * - RES-02
     - The errors of both passes against CPython's; the error table's binding cases,
       and the error oracle
   * - RES-03
     - Mangling's unit and property tests; the oracle of 2,103 pairs of a class name
       and a name, which CPython mangles as it compiles ``import NAME`` in the class;
       and the table oracle, whose names are mangled
   * - RES-04
     - The error table's cases of misplaced code, and the error oracle
   * - RES-05
     - The error table's other cases, and the error oracle
   * - RES-06
     - The error table's cases of several errors, and the error oracle over the
       snippets
   * - NFR-39
     - The fuzz target, run by ``make fuzz`` and the nightly gate
   * - NFR-40
     - The benchmark, run by ``make bench``

11. Risks
---------

.. list-table::
   :header-rows: 1
   :widths: 40 60

   * - Risk
     - Answer
   * - A new CPython changes ``symtable.c`` or ``codegen.c``
     - The passes keep the C functions' names and order, so a new version is a
       difference of two C files; the oracles show what changed.
   * - The order of the checks departs from ``codegen.c`` in a case no test reaches
     - The error oracle over the files and snippets of CPython's ``Lib``, 701
       refusals, and the 805 cases of the error table, many with several errors.
   * - The oracle reads a private attribute of the ``symtable`` module
     - Its tests check the decoded flags against every public predicate, so a change
       of the attribute fails at once rather than silently.

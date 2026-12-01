ADR-0030: Port CPython's symbol table into the resolve crate
============================================================

Status
------

Accepted

Date
----

2026-12-01

Context
-------

RES-01 binds each name in the scope CPython's compiler gives it, as CPython's
``symtable`` module reports it, and RES-02 and RES-03 add the bindings it refuses and
the mangling of private names. CPython 3.15 decides all three in ``symtable.c``, and its
rules are many and depend on one another:

- seven kinds of table: module, class, function, annotation, type alias, type
  parameters and type variable; every ``def`` has an ``__annotate__`` table, even
  without annotations, and so do 73,180 of the 168,124 tables of CPython's ``Lib``;
- list, set and dict comprehensions are inlined into their parent (PEP 709), one
  child at a time, and the scope a name takes can depend on whether an earlier
  comprehension of the same class was inlined before it;
- implicit symbols a user never writes, such as ``.0``, ``.type_params``,
  ``.defaults``, ``__classdict__``, ``__class__`` and
  ``__conditional_annotations__``, each with its own rule;
- a table's children in the order ``symtable.c`` visits them, which is neither source
  order nor evaluation order;
- errors raised by the first pass at the first offending node, and by the second
  pass after the whole tree is read.

The old implementation derived parts of these rules inside its type checker, from a
function's source alone, and never compared them with CPython.

Options considered
------------------

1. **A scope model of TyPy's own,** as a linter or a type checker builds one: scopes,
   bindings and references, translated into CPython's tables for the tests. Every rule
   above is derived again, and the translation must rebuild the inlining, the implicit
   symbols and the order of the children.
2. **A port of ``symtable.c``** over TyPy's syntax tree: the same two passes, one that
   records each name's flags block by block in CPython's visiting order, and one that
   resolves the scopes, with the same kinds of table, flags and scopes. A table
   compares with the ``symtable`` module's line for line, and a new CPython is a
   difference of two versions of one C file.
3. **Running CPython** to build the tables. TyPy does not depend on CPython at build or
   at run time.

Decision
--------

Option 2. The crate ``typy-resolve`` ports ``symtable.c``. Its types keep the names of
the domain, ``SymbolTable``, ``Table``, ``Symbol``, ``Scope`` and ``Flags``, and its
functions the names of the C functions they port without the ``symtable_`` prefix,
``analyze_block``, ``analyze_name`` and ``inline_comprehension`` among them, as the
parser's actions keep the names of ``action_helpers.c``.

Consequences
------------

- The tests compare every table with a dump of CPython's ``symtable`` module over
  CPython's ``Lib`` and the edge cases ``Lib`` does not reach, as the parser's tests
  compare trees with ``ast.parse``.
- The table holds what CPython's holds: mangled names, implicit symbols, the inlined
  comprehensions' names in their parent, and children in visiting order. The
  passes after it read CPython's facts, not a model of their own.
- The table keeps CPython's internal flags in its public API, which a later CPython can
  change; a new version is then a change to the crate as it is to ``symtable.c``.

Related requirements
--------------------

RES-01, RES-02, RES-03, RES-06.

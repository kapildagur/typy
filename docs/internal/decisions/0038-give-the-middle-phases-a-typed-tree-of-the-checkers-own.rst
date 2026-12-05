ADR-0038: Give the middle phases a typed tree of the checker's own
==================================================================

Status
------

Accepted

Date
----

2026-12-05

Context
-------

The checker gives each expression of a module its type, and ``typy-lower`` turns the
typed program into TyIR (architecture, section 5.1). The lowering needs more than a
type for each node: which binding each name reads, which method each operator calls,
which argument fills each parameter, and where an ``int`` goes to a ``float`` place
(ADR-0015). ``typy build --emit=typed-ast`` writes the typed program as text (CLI-04).
The parser's tree is CPython's ``ast``, shared behind ``Arc`` (ADR-0029), and the
resolver keys its blocks by node address.

Options considered
------------------

1. **Side tables keyed by the parser's nodes:** the type of each expression and the
   binding of each name, in maps the lowering reads beside the tree. Nothing is
   copied, but the lowering repeats the checker's decisions, such as how an operator
   dispatches, and every reader needs both the tree and the maps.
2. **A typed tree of the checker's own:** each expression with its type, names
   replaced by bindings, operators by the methods they call, calls by their matched
   arguments, and each change of class marked.
3. **Lowering straight from the parser's tree,** typing as it goes: one walk fewer,
   but the checker's errors and the lowering's code mix, and ``typy check`` would run
   half a code generator.

Decision
--------

Option 2. ``typy-check`` gives a ``TypedModule``, the only input of the middle phases,
whose text form is what ``--emit=typed-ast`` writes.

Consequences
------------

- The lowering reads decisions, not rules: it never looks up a method or matches an
  argument again.
- Each feature a release adds is a node of the typed tree, and its text form is
  tested with the programs that use it.
- The tree copies what it keeps of the source, a cost the speed of a build measures.

Related requirements
--------------------

TYP-01, TYP-13, CLI-04, NFR-11.

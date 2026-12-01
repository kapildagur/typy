ADR-0029: Share each node of the syntax tree behind an Arc
==========================================================

Status
------

Accepted

Date
----

2026-12-01

Context
-------

CPython's parser keeps the result of a memoized or left-recursive rule at each position
and hands it out again when the rule is called there a second time. Its nodes live in
an arena, so keeping and handing out a result copies a pointer. A tree of owned
``Box`` nodes, as ADR-0027 first wrote it, copies the whole subtree each time instead.
An operand passes through the ten left-recursive rules of the expression grammar, each
of which keeps and reads its result about four times, and an identifier is a
``String``, so each copy allocates. The first measure parsed CPython's ``Lib`` at
1.3 MiB a second, and a chain of 5,967 unary minus signs, which CPython accepts, took
3 seconds, as each level copied all the levels under it.

Options considered
------------------

1. **Owned nodes,** ``Box`` and ``Vec`` as now. Copies stay deep: slow on every source,
   quadratic in the depth of a nested one.
2. **An arena of nodes** addressed by index, as CPython's. Copies are an index, but
   every reader of the tree goes through the arena, and the tree no longer reads as
   plain Rust data.
3. **An internal tree of shared nodes** converted to owned nodes once the parse ends.
   Copies are cheap and the public tree is unchanged, at the price of a second set of
   generated types and a conversion of every node.
4. **Shared nodes in the public tree:** each variant of a sum type with fields, such as
   ``Expr::BinOp``, holds its struct behind an ``Arc``. A copy of a node is one count;
   a field reads as before, and a change goes through ``Arc::make_mut``, which copies
   the node only while it is shared.

Decision
--------

Option 4. ``scripts/generate-ast.py`` writes each variant of ``Mod``, ``Stmt``,
``Expr``, ``Pattern`` and ``TypeParam`` as ``Variant(Arc<SumVariant>)``. Fields keep
their types: a ``Box`` for one node, a ``Vec`` for a sequence. ``Arc`` rather than
``Rc``, as a parse runs on a thread of its own and hands its tree back.

Consequences
------------

- CPython's ``Lib`` parses at 5.2 MiB a second, lexing included, and the deepest source
  CPython accepts in 2 ms, so the parser meets NFR-35 and SYN-02 without a quadratic
  case.
- A tree is cheap to copy whole, which the passes after the parser can use to share it.
- A node is built as ``Expr::Name(Arc::new(ExprName { .. }))``, and a pattern matches
  the variant before it reads the struct's fields.
- An ``Arc`` is a pointer and a count, so a sum type is two words and its nodes are
  allocated at their own size, not that of the largest variant.

Related requirements
--------------------

SYN-02, SYN-03, NFR-35.

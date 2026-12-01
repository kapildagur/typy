ADR-0027: Generate the syntax tree from CPython's ASDL
======================================================

Status
------

Accepted

Date
----

2026-12-01

Context
-------

The parser's tree is the input of every later phase, and its oracle is CPython's
``ast.parse`` (SYN-03). CPython defines the nodes of the ``ast`` module in
``Parser/Python.asdl``, 154 lines of the Zephyr Abstract Syntax Description Language,
and generates its C structures from it. Each node holds its fields and its place:
``lineno``, ``col_offset``, ``end_lineno`` and ``end_col_offset``, the columns in UTF-8
bytes.

Options considered
------------------

1. **Generate the tree from a copy of ``Python.asdl``.** The same nodes and fields as
   CPython's, so the tree compares with ``ast.parse`` field by field.
2. **A tree of TyPy's own,** shaped for the checker. Comparing it with ``ast.parse``
   needs a translation, and it drifts from the reference the requirements cite.

Decision
--------

Option 1. ``scripts/generate-ast.py`` reads ``crates/typy-parser/grammar/Python.asdl``
and writes ``src/generated/ast.rs``, committed and checked by ``make parser-check``. A
sum type becomes an enum, a product a struct, a sequence a ``Vec`` and an optional
field an ``Option``; a node's place is the ``Span`` of its bytes, from which a
``LineIndex`` gives CPython's lines and columns. A constant holds the values of
``typy-lexer``: ``Number``, ``Text`` and bytes (ADR-0021, ADR-0022).

Consequences
------------

- The oracle test serializes both trees the same way and compares them.
- The tree is the language as written; desugaring belongs to the lowering into TyIR.
- A new CPython version is a difference between two ASDL files.

Related requirements
--------------------

SYN-03.

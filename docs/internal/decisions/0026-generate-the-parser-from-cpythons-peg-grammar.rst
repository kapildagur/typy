ADR-0026: Generate the parser from CPython's PEG grammar
========================================================

Status
------

Accepted

Date
----

2026-12-01

Context
-------

TyPy accepts exactly the source CPython parses, and refuses the rest with CPython's
syntax error, its message and its place (SYN-01). CPython's parser is generated from
``Grammar/python.gram``, a PEG grammar of 276 rules for Python 3.15.2. Of them, 69 are
``invalid_`` rules that do not parse anything valid: they run only in a second pass,
after the first pass has failed, and raise CPython's specific messages, such as
``expected ':'`` or ``cannot assign to function call``. Each rule's action, in C, builds
a node of the ``ast`` module. A new CPython version changes the grammar, and TyPy
follows each version (ADR-0013).

Options considered
------------------

1. **Generate the parser from a copy of CPython's grammar.** The copy keeps CPython's
   rules and their order, with each action rewritten in Rust; a generator turns it into
   Rust with CPython's algorithm: memoized PEG with left recursion, and the two passes.
2. **A hand-written recursive descent parser,** like Ruff's or rustc's. Smaller and
   easier to read; the 69 error rules and the two passes are ported by hand, so the
   messages drift from CPython's and only the oracle tests catch it.
3. **An existing Rust parser,** such as Ruff's. Its tree and its messages are not
   CPython's, which typy-lang worked around at length.

Decision
--------

Option 1. ``crates/typy-parser/grammar/python.gram`` is CPython 3.15.2's grammar with
Rust actions. ``scripts/generate-parser.py``, run by the crate's ``make parser``, turns
it into ``src/generated/parser.rs``, which is committed; ``make parser-check``, part of
the commit gate, fails when the committed parser differs from the generator's output.
The generator implements what CPython's generator implements: sequences,
alternatives, optional and repeated items, gathers, lookaheads, cuts, forced tokens,
keywords and soft keywords, memoization, and left recursion by growing a seed. The
runtime parses as CPython does: a first pass without the ``invalid_`` rules and, when it
fails, a second pass with them.

Consequences
------------

- Every syntax error, and where it is placed, follows the rule CPython follows, so the
  oracle can compare all of them.
- A new CPython version is a difference between two grammars, applied rule by rule.
- The generated parser is large and is listed in ``make/layout.toml`` as generated; its
  tests must still reach every line and branch of it (NFR-04).
- The generator is TyPy's own code, tested like the rest.

Related requirements
--------------------

SYN-01, SYN-02, SYN-03, NFR-04.

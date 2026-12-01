ADR-0011: Build the compiler as the phases of a compiler, one crate each
========================================================================

Status
------

Accepted

Date
----

2026-12-01

Context
-------

TyPy compiles Python 3.15 and later versions ahead of time through LLVM. typy-lang, its earlier
implementation, had 13 crates: one, ``typy-check``, resolved names, checked types and
applied every language rule, and grew to 111,000 lines; parsing came from Ruff's
parser, whose strings lose lone surrogates and whose messages are not CPython's. The
classic decomposition of a compiler (Aho, Lam, Sethi and Ullman, *Compilers:
Principles, Techniques, and Tools*, figure 1.6) separates lexical, syntax and semantic
analysis, intermediate code generation, machine-independent optimisation and code
generation, with a symbol table that every phase reads, and a run-time environment
(chapter 7) beside them.

Options considered
------------------

1. **typy-lang's 13 crates, rebuilt.** Known to work; keeps the oversized checker and
   the parser of another project.
2. **One crate per phase of the classic decomposition,** with semantic analysis split
   into names, types and checking, and optimisation a phase of its own.
3. **Fewer, larger crates** (front end, middle, back end). Fewer boundaries; each
   crate again grows past what one reader holds.

Decision
--------

Option 2. The crates, in the order of the phases:

- Front end: ``typy-lexer`` (lexical analysis), ``typy-parser`` (syntax analysis,
  the whole grammar, an AST shaped as CPython's ``ast``), ``typy-source`` (projects
  and modules), ``typy-resolve`` (scopes and the symbol table), ``typy-types`` (the
  type system), ``typy-check`` (type inference and checking, and the language rules).
- Middle: ``typy-ir`` (the typed intermediate representation and its verifier),
  ``typy-lower`` (syntax tree to IR), ``typy-optimize`` (machine-independent
  optimisation).
- Back end: ``typy-codegen`` (IR to LLVM IR and object code; LLVM does the
  machine-dependent optimisation), ``typy-build`` (assembling and linking),
  ``typy-runtime`` (the run-time environment linked into every program).
- Around them: ``typy-stdlib``, ``typy-bind``, ``typy-diagnostics``, ``typy-driver``,
  ``typy-cli`` and ``typy-conformance``.

Each crate is organised by domain and kept under the limits of ADR-0008. Each phase
is checked against CPython where CPython has the same phase: tokens against
``tokenize``, trees against ``ast``, programs against their output.

Consequences
------------

- A phase can be built, tested and replaced alone; its input and output types are its
  contract.
- The front end is built phase by phase; from type checking on, the work goes in
  vertical slices that compile a growing part of the language down to a program that
  runs.
- No crate depends on Ruff; only ``typy-codegen`` depends on LLVM.

Related requirements
--------------------

STD-01, TYP-01, C-04.

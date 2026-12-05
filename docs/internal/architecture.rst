Software architecture
=====================

.. list-table::
   :widths: 25 75

   * - Document
     - Software architecture
   * - Version
     - 0.5
   * - Status
     - Draft
   * - Owner
     - TyPy contributors
   * - Last updated
     - 2026-12-05

1. Purpose and scope
--------------------

This document describes how TyPy is built: the phases a program passes through, the
crate that carries out each phase, the rules between the crates, and how the
architecture meets the :doc:`requirements <requirements/index>`. It builds on the
requirements and on the :doc:`decision records <decisions/index>`; the
:doc:`detailed design <design/index>` describes each crate in turn. In release 0.4 the
lexer, with the values of literals, the parser and the resolver are built; the other
crates follow in the order of the release plan, section 8 of the requirements.

2. Architecture drivers
-----------------------

2.1 Quality goals
~~~~~~~~~~~~~~~~~

TyPy's goal is Python's readability with the speed of C and the safety of Java and
Rust, compiled ahead of time. Each part of that goal is a requirement:

.. list-table::
   :header-rows: 1
   :widths: 22 38 40

   * - Goal
     - Meaning for TyPy
     - Requirements
   * - Python's readability
     - Programs are ordinary Python; TyPy adds nothing to the language
     - STD-01, STD-03, STD-04
   * - Fully typed
     - Every value's type is known before the program runs; what cannot be typed is refused
     - STD-02, TYP-01, TYP-02
   * - Ahead of time
     - One native program through LLVM, with no interpreter in it
     - C-04
   * - C's speed
     - Never slower than CPython, and within 1.5 times C on the benchmark suite by 1.0
     - NFR-08, NFR-09
   * - Java's security
     - No undefined behaviour in compiled code, no code run while compiling, signed releases
     - NFR-10, NFR-12
   * - Rust's safety
     - No value used as another type, no invalid memory access, and memory safety under threads when threads arrive
     - TYP-01, NFR-10, A-03

2.2 Constraints and decisions
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The compiler is written in Rust without ``unsafe`` code (C-01), follows Python 3.15
and every later version (C-03, ADR-0013), and generates code through LLVM (C-04).
TyPy accepts the whole language and refuses what cannot be typed (ADR-0012), and
programs run on one thread until 1.0 (ADR-0014). The phases and crates follow
ADR-0011.

3. System context
-----------------

.. list-table::
   :header-rows: 1
   :widths: 25 75

   * - Neighbour
     - What passes between it and TyPy
   * - Developer
     - Writes Python source and ``typy.toml``; runs ``typy check``, ``typy build`` and ``typy run``; reads diagnostics
   * - Editor, formatter, CI
     - Read TyPy's tokens, syntax trees and diagnostics through the crates' APIs and the command line's JSON output
   * - LLVM
     - Linked into the compiler; turns TyPy's LLVM IR into object code for a target
   * - System linker
     - Run as a subprocess with an argument list; links object code, the runtime archive and C libraries into a program
   * - C libraries
     - Called from programs through ``ctypes`` declarations; ``typy bind`` writes the declarations from C headers
   * - CPython
     - The oracle of the tests: never used while compiling, run beside TyPy to compare tokens, trees, errors and program output

4. Building blocks
------------------

4.1 Phases
~~~~~~~~~~

TyPy follows the phases of a compiler as Aho, Lam, Sethi and Ullman lay them out
(figure 1.6): the front end analyses the program, the back end synthesises the
target program, and a symbol table that every phase reads holds what the analysis
learns.

.. list-table::
   :header-rows: 1
   :widths: 30 40 30

   * - Phase
     - Representation it passes on
     - Crates
   * - Lexical analysis
     - Tokens, with literal values on request
     - ``typy-lexer``
   * - Syntax analysis
     - Syntax tree, shaped as CPython's ``ast``
     - ``typy-parser``, ``typy-source``
   * - Semantic analysis
     - Symbol table, then a typed program
     - ``typy-resolve``, ``typy-types``, ``typy-check``
   * - Intermediate code generation
     - TyIR, a typed intermediate representation in static single assignment form
     - ``typy-ir``, ``typy-lower``
   * - Machine-independent optimisation
     - Optimised TyIR
     - ``typy-optimize``
   * - Code generation and machine-dependent optimisation
     - LLVM IR, then object code; LLVM optimises for the machine
     - ``typy-codegen``
   * - Assembling and linking
     - A program or a library
     - ``typy-build``, with the archive of ``typy-runtime``

4.2 Crates
~~~~~~~~~~

.. figure:: diagrams/component-crates.svg
   :target: _images/component-crates.svg
   :alt: The crates of TyPy in four groups, front end, middle, back end and around the
         phases, with an arrow from each crate to each crate it depends on.

   The crates and the dependencies they may have.

.. list-table::
   :header-rows: 1
   :widths: 22 58 20

   * - Crate
     - Responsibility
     - Status
   * - ``typy-lexer``
     - Python source to tokens and literal values, with CPython's diagnostics
     - Built
   * - ``typy-parser``
     - Tokens to the syntax tree of the whole grammar, with CPython's syntax errors
     - Built
   * - ``typy-source``
     - Projects, ``typy.toml``, finding and reading modules, the import graph
     - Planned
   * - ``typy-resolve``
     - Scopes and the symbol table: closures, ``global``, ``nonlocal``, class and annotation scopes, and the errors CPython's compiler finds after parsing
     - Built
   * - ``typy-types``
     - The type system: types, subtyping, generics, protocols, variance
     - Planned
   * - ``typy-check``
     - Type inference and checking, and the rules of the language TyPy accepts, giving a typed program
     - Planned
   * - ``typy-stdlib``
     - The supported standard library in typed Python, and pinned typeshed stubs
     - Planned
   * - ``typy-ir``
     - TyIR's types, builder, verifier and text form
     - Planned
   * - ``typy-lower``
     - The typed program to TyIR: generic instances, exceptions, generators, class layouts
     - Planned
   * - ``typy-optimize``
     - Reference-count elision, escape analysis, inlining, devirtualisation, bounds-check removal
     - Planned
   * - ``typy-codegen``
     - TyIR to LLVM IR and object code for a target
     - Planned
   * - ``typy-build``
     - Linking, artifacts written atomically, C headers for exported functions
     - Planned
   * - ``typy-runtime``
     - The run-time environment linked into every program: objects, memory, exceptions
     - Planned
   * - ``typy-bind``
     - C headers to ``ctypes`` declarations
     - Planned
   * - ``typy-diagnostics``
     - Codes, rules and rendering of the diagnostics of every phase
     - Planned
   * - ``typy-driver``
     - Runs the phases for a request, caches results, stops after a named phase
     - Planned
   * - ``typy-cli``
     - The ``typy`` command
     - Planned
   * - ``typy-conformance``
     - Runs each requirement's test programs against CPython
     - Planned

4.3 Layering rules
~~~~~~~~~~~~~~~~~~

- A crate depends only on crates of earlier phases, as the figure shows; no crate of
  the front end depends on one of the middle or the back end.
- Every compiler crate may depend on ``typy-diagnostics``.
- Only ``typy-codegen`` depends on LLVM.
- ``typy-runtime`` depends on nothing but Rust's ``core``. No compiler crate depends on
  it; ``typy-build`` links the archive built from it.
- Only ``typy-cli`` and ``typy-conformance`` depend on ``typy-driver``, and no crate
  depends on ``typy-cli``.
- Within a crate, code is organised by domain and kept under the limits of ADR-0008.

5. Runtime views
----------------

5.1 Building a program
~~~~~~~~~~~~~~~~~~~~~~

1. ``typy-cli`` reads the command and passes a build request to ``typy-driver``.
2. ``typy-source`` reads ``typy.toml`` once and finds the program's modules.
3. For each module, ``typy-lexer`` and ``typy-parser`` give a syntax tree.
4. ``typy-resolve`` builds the symbol table of every module, following imports.
5. ``typy-check`` infers and checks types and gives a typed program. When it reports
   an error, the driver stops here, so no later phase sees a program with errors.
6. ``typy-lower`` turns the typed program into TyIR, which the verifier of ``typy-ir``
   checks; ``typy-optimize`` improves it.
7. ``typy-codegen`` turns TyIR into LLVM IR and object code.
8. ``typy-build`` links the object code with the runtime archive and the C libraries
   the program names, and writes the program to its path atomically.

``typy check`` stops after step 5, and ``--emit`` stops after any step and writes the
representation of that phase.

6. Deployment
-------------

The ``typy`` command is one executable, with LLVM linked into it, the runtime archive
of each target it builds for, and the sources of the standard library it supports. A
compiled program is one native executable, linked statically where the target allows,
or a static or shared library with a C header. The targets of each release are part of
the release plan, section 8 of the requirements.

7. Cross-cutting concepts
-------------------------

7.1 Diagnostics
~~~~~~~~~~~~~~~

Each phase reports its diagnostics as values with a span, and goes on after an error
where it can, so one run finds many. Where CPython reports a problem, the diagnostic
has CPython's message and class; where TyPy refuses what CPython accepts, the
diagnostic names TyPy's rule. ``typy-diagnostics`` renders all of them, as text with
the source line or as JSON.

7.2 Correctness against CPython
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Each phase that CPython also has is compared with CPython's: tokens with
``tokenize``, syntax trees with ``ast``, errors with ``compile``, and a compiled
program's output and exit status with the same program run by CPython. The tests run
over CPython's standard library and its own test suite as well as TyPy's cases.

7.3 Determinism
~~~~~~~~~~~~~~~

The same source, settings, target and compiler give the same bytes (NFR-11): no phase
iterates in hash order where the order reaches the output, and symbol names come from
the program, not from addresses.

7.4 Security
~~~~~~~~~~~~

.. list-table::
   :header-rows: 1
   :widths: 35 65

   * - Threat
     - Mitigation
   * - Code runs while a program is compiled
     - TyPy runs no code of the program while compiling it: no build scripts, no macros, no ``eval``.
   * - Large or deeply nested input exhausts the compiler
     - Sources over 16 MiB are refused before lexing; nesting has CPython's limits; each phase is fuzzed (NFR-12).
   * - A wrong type reaches compiled code
     - The checker refuses what it cannot prove (TYP-02), and the TyIR verifier checks every function before code generation.
   * - A defect in generated code breaks memory safety
     - Bounds checks on every index, integers that do not overflow, and the conformance suite under AddressSanitizer (NFR-10).
   * - A foreign call breaks memory safety
     - Foreign calls go only through ``ctypes`` declarations, which the checker verifies; NFR-10 states the boundary.
   * - A dependency is compromised
     - Few dependencies, all pinned in ``Cargo.lock``; dependency review and code scanning run in CI; the compiler makes no network access.

7.5 Structure and size
~~~~~~~~~~~~~~~~~~~~~~

Every crate is organised by the domains of its phase, each module under 400 lines and
each folder under 20 modules (ADR-0008), and the tests of each crate cover at least
95 percent of its lines, functions, regions and branches (NFR-04).

8. Quality requirements
-----------------------

.. list-table::
   :header-rows: 1
   :widths: 25 75

   * - Goal
     - How the architecture meets it
   * - Python's readability
     - The parser reads the whole grammar as CPython does, and the checker refuses only by named rules, so a program is never rewritten into a dialect.
   * - Fully typed
     - Semantic analysis gives every expression a type before any code is generated, and the typed program is the only input of the middle phases.
   * - C's speed
     - Values whose type is known are held unboxed, and scalars, short strings and small tuples take no heap allocation of their own (ADR-0036); a small heap object lies within one cache line (ADR-0037); generics are compiled for each type they are used with; ``typy-optimize`` removes reference counting and heap allocation that analysis proves unneeded; LLVM optimises for the machine.
   * - Java's security and Rust's safety
     - Soundness is enforced at the type checker (TYP-01, TYP-02) and again by the TyIR verifier; the runtime is the only place with machine-level memory handling, tested under AddressSanitizer and Miri.

9. Risks
--------

.. list-table::
   :header-rows: 1
   :widths: 30 35 35

   * - Risk
     - Effect
     - Mitigation
   * - A hole in the type system lets a wrong type through
     - Memory corruption in compiled code
     - Refuse what cannot be proved (ADR-0012); verify TyIR; run the conformance suite under AddressSanitizer and fuzz each phase.
   * - Python's semantics cost speed: unbounded integers, reference counts, bounds checks
     - The speed target of 1.5 times C is missed
     - Inline small integers, elide counts and checks by analysis, and stage the target release by release (section 8 of the requirements), with CPython's speed as the floor.
   * - The whole language is a large scope
     - Releases slip
     - Vertical slices from type checking on, each with its requirements and release; every refused feature names the release that plans it.
   * - Matching CPython's syntax errors needs CPython's grammar-specific messages
     - Diagnostics read differently from CPython's
     - The parser's errors are compared with ``compile`` on a table of cases, as the lexer's are.
   * - Each CPython release changes the language (STD-04)
     - A new version is not supported in time
     - The oracle tests run against the new version's betas, so its changes are known before its final release.
   * - LLVM changes its API with each major version
     - Code generation breaks on an upgrade
     - One LLVM major version for each release (C-04), upgraded on purpose behind the full test suite.

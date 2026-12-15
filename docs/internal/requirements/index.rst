Software requirements specification
===================================

.. list-table::
   :widths: 25 75

   * - Document
     - Software requirements specification
   * - Version
     - 0.33
   * - Status
     - Draft
   * - Owner
     - TyPy contributors
   * - Last updated
     - 2026-12-15


1. Purpose and scope
--------------------

This document states what TyPy shall do, release by release. It is the first of
TyPy's engineering documents: the :doc:`architecture <../architecture>`, the
:doc:`decision records <../decisions/index>` and the :doc:`detailed design
<../design/index>` build on it.

TyPy is an ahead-of-time compiler for Python 3.15 and later versions. It accepts
every Python program whose types are known before it runs, and compiles it through
LLVM to a native program with the meaning CPython gives it: Python's syntax and
readability, with the speed of compiled code and safety that no program can break by
its types. It adds nothing to the language, so every program it compiles also runs
under CPython.

Section 4 states, area by area, the language TyPy accepts, the library it gives and
how it builds programs; section 5 states the qualities it keeps. They take in the
specification of typy-lang, TyPy's earlier implementation, changed where TyPy's
decisions differ; :doc:`appendix A <typy-lang>` maps each of typy-lang's requirements
to this document.

2. Definitions and references
-----------------------------

.. list-table::
   :header-rows: 1

   * - Term
     - Meaning
   * - Accepted program
     - A program that ``typy check`` reports no errors for
   * - CPython
     - The reference implementation of Python, release 3.15.2
   * - LR x.y
     - Section x.y of The Python Language Reference for Python 3.15
   * - Oracle
     - Each supported CPython version from the program's floor up, CPython 3.15.2 today, run on the same source with nothing else installed. For lexical analysis, its ``tokenize`` module gives the tokens, its compiler the errors, and ``ast.parse(..., type_comments=True)`` the type comments.
   * - Runs alike
     - Produces the same standard output, the same exit status and the same last line of standard error as the oracle
   * - Token stream
     - The tokens of a source in order, comments and non-logical newlines included, as ``tokenize`` gives them
   * - Logical line, physical line
     - As LR 2.1.1 and 2.1.2 define them
   * - f-string, t-string
     - A formatted string literal (PEP 701) and a template string literal (PEP 750)
   * - Type comment
     - A comment that starts ``# type:``, which annotates the line it ends (PEP 484)
   * - Diagnostic
     - An error or a warning about a program, with the bytes it is about
   * - Typeable program
     - A program in which the type of the value at each use can be known before the program runs
   * - Floor
     - The oldest CPython version a program targets: 3.15, or a later version its project names
   * - Foreign call
     - A call through ``ctypes`` into a C function
   * - Safe code
     - Code that makes no foreign call


References:

- A. V. Aho, M. S. Lam, R. Sethi and J. D. Ullman, *Compilers: Principles,
  Techniques, and Tools*, second edition: the phases of a compiler (section 1.2).
- The Python Language Reference 3.15, The Python Standard Library 3.15, and the
  specification of Python's type system at ``typing.python.org``.
- typy-lang's software requirements specification, version 1.187 of 2026-11-30, which
  this document takes in (appendix A).
- CPython 3.15.2 sources: ``Parser/lexer/lexer.c``, ``Parser/lexer/state.h``,
  ``Python/Python-tokenize.c``, ``Parser/pegen_errors.c`` and ``Grammar/Tokens``.
- PEP 484 (type comments), PEP 701 (f-strings), PEP 750 (t-strings), PEP 765
  (control flow in ``finally``), PEP 791 (``math.integer``), PEP 798 (unpacking in
  comprehensions), PEP 810 (``lazy`` imports) and PEP 814 (``frozendict``).
- typeshed's stubs ``stdlib/token.pyi`` and ``stdlib/tokenize.pyi``, which list the
  token types of each Python version, and ``stdlib/builtins.pyi`` (DOC-07).

3. Users, environment, constraints and assumptions
--------------------------------------------------

.. list-table::
   :header-rows: 1

   * - User
     - Goal
   * - Application developer
     - Ship a Python program as one fast, small native program
   * - Library binder
     - Call a C library from Python, or export Python code to C
   * - Tool integrator
     - Read TyPy's tokens, trees and diagnostics in an editor, a formatter or CI
   * - Compiler contributor
     - Change TyPy with each rule traced to a test

TyPy runs on, and builds programs for, the platforms below, in the releases section 8
gives them.

.. list-table::
   :header-rows: 1

   * - Platform
     - Host and target
   * - Linux x86_64
     - Host and target, with glibc or musl
   * - Linux AArch64
     - Host and target, with glibc
   * - macOS 11 or later on Apple silicon
     - Host and target; a macOS host builds programs for macOS (CLI-15)
   * - Windows 10 or later on x86_64
     - Host and target (CLI-18)
   * - WebAssembly with WASI 0.2
     - Target only (CLI-19)

Building needs a C linker driver for the target: musl's ``musl-gcc`` for a static
Linux program (ADR-0042), ``cc`` for the host's own target otherwise, and for another
target the cross toolchain a Linux distribution packages, such as Debian's
``gcc-aarch64-linux-gnu`` (A-04). On macOS, ``cc`` is the one of Xcode or
its Command Line Tools. A Linux host does not build for macOS, since linking for it
needs Apple's SDK, whose licence keeps it to Apple hardware. Running the oracle needs
CPython 3.15 or later (A-02).

.. list-table::
   :header-rows: 1

   * - ID
     - Constraint
   * - C-01
     - The compiler is written in Rust 1.99.1, edition 2024, without ``unsafe`` code.
   * - C-02
     - Tasks run with the pinned tools of ``make/common.mk``: in the development image this repository defines (ADR-0010), on a developer's machine, or on CI's runner (ADR-0007).
   * - C-03
     - TyPy follows Python 3.15 and every later version, with each released CPython version from 3.15 up as an oracle (ADR-0013).
   * - C-04
     - Code generation uses LLVM through ``inkwell``, one LLVM major version for each release (ADR-0011).
   * - C-05
     - The runtime and every dependency carry licences compatible with Apache-2.0 and MIT, since every program TyPy builds links the runtime.
   * - C-06
     - The compiler makes no network access, so a build works offline and gives the same output on every machine (NFR-11).


.. list-table::
   :header-rows: 1

   * - ID
     - Assumption
   * - A-01
     - The caller decodes a source file as UTF-8 and passes the text.
   * - A-02
     - CPython 3.15.2 is available wherever the oracle tests run, as ``python3.15`` or named by ``PYTHON``.
   * - A-03
     - Up to 1.0 a program runs on one thread (ADR-0014).
   * - A-04
     - The host has a C toolchain that can link for the target.
   * - A-05
     - Users type check with a standard checker, such as mypy, as well as with ``typy check``.


4. Functional requirements
--------------------------

Each requirement has a MoSCoW priority (M, S or C) and the release that first meets
it. A requirement of the language is M, since TyPy 1.0 accepts the whole typeable
language (STD-01). The release of each requirement is the one the release plan of
section 8 gives it. Where a requirement names a section of the Language Reference,
it keeps the meaning that section gives.

.. toctree::
   :maxdepth: 1

   language
   types
   lexical
   syntax
   names
   values
   expressions
   statements
   functions
   classes
   generics
   exceptions
   modules
   library
   memory
   interoperability
   diagnostics
   command-line
   documentation

5. Non-functional requirements
------------------------------

Measurements run on the development machine of NFR-01, an Intel Core i5-10310U with
Linux x86_64 and a warm file cache, unless a row says otherwise.

.. list-table::
   :header-rows: 1
   :widths: 10 48 22 10 10

   * - ID
     - Requirement
     - Verified by
     - Priority
     - Release
   * - NFR-01
     - Built in release mode, the lexer shall read at least 40 MiB of source a second on the development machine, an Intel Core i5-10310U.
     - ``make bench``
     - M
     - 0.1
   * - NFR-02
     - No input shall make the lexer panic or exhaust its stack.
     - Property tests over 8,000 generated inputs a run, and brackets and f-strings nested 100,000 deep
     - M
     - 0.1
   * - NFR-03
     - The memory one source claims shall be bounded by its length: 16 MiB of text, 200 brackets, 99 indentation levels and 149 nested f-strings or t-strings.
     - Unit tests of each limit
     - M
     - 0.1
   * - NFR-04
     - The tests of each crate together shall cover at least 95 percent of its lines, functions, code regions and branches.
     - ``make coverage``
     - M
     - 0.1
   * - NFR-05
     - The crate shall have no runtime dependencies and no ``unsafe`` code.
     - ``Cargo.toml`` and the ``unsafe_code = "forbid"`` lint
     - S
     - 0.1
   * - NFR-06
     - A fuzz target shall run the lexer on mutated inputs in CI, checking that no input makes it panic, that its tokens stay in order inside the source, and that every literal and name decodes.
     - ``make fuzz``, in the nightly gate for 300 seconds
     - S
     - 0.2
   * - NFR-07
     - No Rust or Python module shall have more than 400 lines, no test module more than 800, and no folder more than 20 modules, except the generated files ``make/layout.toml`` lists with their reasons.
     - ``make layout-check``, in the commit gate and CI
     - M
     - 0.1
   * - NFR-08
     - No program of the benchmark suite, built for release, shall run slower than CPython runs it.
     - The benchmark suite, weekly
     - M
     - 0.11
   * - NFR-09
     - The geometric mean run time of the benchmark suite, built for release, shall be within 1.5 times that of the same programs written in C; section 8 sets the targets of the releases before 1.0.
     - The benchmark suite, weekly
     - S
     - 1.0
   * - NFR-10
     - Safe code shall have no use after free, double free, null dereference, out-of-bounds access or read of uninitialised memory.
     - The conformance suite under AddressSanitizer; fuzzing
     - M
     - 0.5
   * - NFR-11
     - The same source, settings, target and compiler version shall give byte-identical output.
     - Building twice in CI and comparing
     - M
     - 0.5
   * - NFR-12
     - The compiler shall not crash on any input; an internal error shall be a diagnostic that asks to report it.
     - Fuzzing each phase for 30 minutes before each release, with no crash
     - M
     - 0.5
   * - NFR-13
     - A hello world program built with ``--release-small`` and linked statically with musl shall be smaller than 100 KB.
     - A size check in CI
     - M
     - 0.5
   * - NFR-14
     - The runtime code and data that a hello world built with ``--release-small`` links, without libc, shall be smaller than 48 KB, and smaller than 32 KB without its large-integer and cycle-collection parts.
     - A size check in CI, for both figures
     - M
     - 0.6
   * - NFR-15
     - A debug build of a 10,000-line project shall take less than 2 seconds.
     - A benchmark with a budget
     - M
     - 1.0
   * - NFR-16
     - A release build of a 10,000-line project shall take less than 20 seconds.
     - A benchmark with a budget
     - M
     - 1.0
   * - NFR-17
     - A program without reference cycles shall free all its memory before it exits.
     - A leak checker on every run test
     - M
     - 0.5
   * - NFR-18
     - Every requirement of section 4 shall have a run program and a refused program, or a credit in their place: none for the refused program of a requirement that refuses nothing, or the test that shows it for a requirement of the command, its diagnostics, its sources or the comparison with the oracle (ADR-0058); and every run program shall run alike on each oracle version from its floor up.
     - The conformance suite in CI, which fails while a requirement of the release lacks one
     - M
     - 0.5
   * - NFR-19
     - An object header shall take at most 8 bytes.
     - A layout test
     - M
     - 0.6
   * - NFR-20
     - A ``list[int]`` of one million small values shall use at most 8.5 MB.
     - A layout test of the runtime's list
     - M
     - 0.6
   * - NFR-21
     - The compiler shall use at most 1 GB of memory to build a 10,000-line project.
     - A benchmark with a budget
     - M
     - 1.0
   * - NFR-22
     - A debug build and a release build of a program shall run alike.
     - Differential tests in CI
     - M
     - 0.5
   * - NFR-23
     - Every run test of the conformance suite shall give the same output and exit status when built for each supported target and run on it.
     - The conformance suite on an AArch64 CI runner and under ``qemu-user``
     - M
     - 0.10
   * - NFR-24
     - Every conformance test shall give on macOS the output and exit status CPython gives on macOS.
     - The conformance suite on a macOS CI runner
     - M
     - 0.10
   * - NFR-25
     - An instance of a class shall take at most its 16-byte prefix and the sizes of its attributes, each tuple attribute at its own size, rounded up to a multiple of 8 bytes.
     - A layout test of each class's size and offsets against LLVM's
     - M
     - 1.0
   * - NFR-26
     - A value of type ``Callable[[A, ...], R]`` shall hold only a function that takes arguments of the types ``A, ...`` and returns an ``R``, so a call through it passes and returns the values its code expects.
     - Checker tests that refuse each assignment, argument and return that would break it; the sanitizer run of every conformance test
     - M
     - 0.9
   * - NFR-27
     - A generator object shall be one allocation that holds its frame and its position, with no machine stack of its own, and a step of a generator shall allocate nothing but the values it yields.
     - A test of the layout of a generator object in ``typy-codegen``; a runtime test that counts the allocations of a loop over a generator
     - M
     - 0.9
   * - NFR-28
     - Each release shall report the share of a fixed corpus of Python modules that pass ``mypy --strict`` which TyPy compiles unchanged and runs with CPython's output, and the share shall not fall from one release to the next.
     - A corpus run in the release workflow
     - S
     - 0.11
   * - NFR-29
     - Each release archive shall come with a software bill of materials, in CycloneDX or SPDX form, that lists every component the archive holds with its version and licence.
     - A check in the release workflow
     - M
     - 1.0
   * - NFR-30
     - Each release archive shall be signed with Sigstore's keyless signing and carry SLSA build provenance from the release workflow, so a user verifies it without a key the project keeps.
     - ``gh attestation verify`` in the release workflow
     - M
     - 1.0
   * - NFR-31
     - On one thread, biased reference counts (MEM-12) shall cost no more than 2 percent of the geometric mean run time of the benchmark suite, against plain counts.
     - A benchmark with a budget
     - S
     - 0.12
   * - NFR-32
     - Each release shall report the share of a fixed corpus of Python modules from widely used pure-Python packages, chosen without regard to their annotations, that TyPy compiles unchanged and runs with CPython's output, and the share shall not fall from one release to the next.
     - A corpus run in the release workflow
     - S
     - 1.0
   * - NFR-33
     - Each release shall report the share of CPython's standard library modules TyPy gives, each module weighted by how many modules of the NFR-32 corpus import it, and the share shall not fall from one release to the next.
     - The release report
     - S
     - 1.0
   * - NFR-34
     - Each release shall report the share of the language tests of CPython's regression suite that TyPy compiles and passes, and the share shall not fall from one release to the next.
     - The release report
     - S
     - 1.0
   * - NFR-35
     - Built in release mode, the parser shall read at least 4 MiB of source a second, lexing included, from the ``Lib`` directory of CPython 3.15.2's sources, each file a module of its own, on the development machine of NFR-01.
     - ``make bench``
     - S
     - 0.3
   * - NFR-36
     - A fuzz target shall run the parser on mutated inputs in CI, with type comments and without, checking that no input makes it panic and that every node and error it gives lies inside the source on character boundaries.
     - ``make fuzz``, in the nightly gate for 300 seconds
     - S
     - 0.3
   * - NFR-37
     - CI's checks of a change shall finish within 45 minutes of wall time, and none of its jobs shall run past 60, once every crate of 1.0 is built; a test too slow for that budget shall be marked slow and run in the nightly gate, which runs every check, the slow tests and the fuzz targets each night and whenever a maintainer starts it.
     - ``timeout-minutes`` on each job of ``ci.yml``, and ``nightly.yml``
     - M
     - 0.3
   * - NFR-38
     - Each module of a crate shall use only the modules its crate's layers in ``make/layout.toml`` allow, and the layers shall form no cycle, so a lower layer never depends on a higher one.
     - ``make layout-check``, in the commit gate and CI
     - M
     - 0.3
   * - NFR-39
     - A fuzz target shall run the resolver on the modules the parser builds from mutated inputs in CI, checking that no input makes it panic, that a module resolves to the same tables or error each time, and that every table and error it gives lies inside the source on character boundaries.
     - ``make fuzz``, in the nightly gate for 300 seconds
     - S
     - 0.4
   * - NFR-40
     - Built in release mode, the resolver shall resolve at least 20 MiB of source a second, parsing not included, from the ``Lib`` directory of CPython 3.15.2's sources, each file a module of its own, on the development machine of NFR-01.
     - ``make bench``
     - S
     - 0.4
   * - NFR-41
     - Each heap allocation of the runtime of 64 bytes or less shall lie within one 64-byte cache line, in a slot of 16, 32 or 64 bytes aligned to its size, and each larger one shall start at a cache-line boundary of the target (ADR-0037).
     - A layout test of the runtime's allocator
     - M
     - 0.5
   * - NFR-42
     - Each run test of the conformance suite shall, in each mode, make the allocations and reach the peak heap bytes committed beside it exactly, and execute the instructions and build to the program size of the machine's last recording within 5 percent either way, and reach its peak resident memory within 5 percent or 8 KiB, whichever is more (ADR-0047, ADR-0048).
     - The conformance suite in CI, with Valgrind's cachegrind
     - M
     - 0.5
   * - NFR-43
     - Each run test of the conformance suite, built for release, shall execute fewer instructions than CPython executes to run it, both counted on every run (ADR-0048).
     - The conformance suite in CI, with Valgrind's cachegrind
     - M
     - 0.5
   * - NFR-44
     - Each class the built-ins stub declares shall have a table in the conformance suite that lists every member CPython 3.15 gives the class, each run by a program of the suite, or used by a line of Python that CPython runs and TyPy refuses with ``TY7000``, or, for a member a later CPython removes, with the code that CPython's refusal gives (ADR-0057); each method the stub declares on the class shall be run (ADR-0050).
     - The conformance suite's ``tests/surfaces.rs``, in CI
     - M
     - 0.5


6. Out of scope
---------------

- Programs that are not typeable, which TyPy refuses by rule (STD-02): ``eval``,
  ``exec``, ``compile`` and ``__import__`` of text made while the program runs, a
  value whose type no annotation or inference gives, and a class made by ``type()``
  with three arguments (CLS-63).
- CPython's C extension modules and the packages built on them, such as NumPy, which
  need CPython's object layout and C API.
- CPython versions before 3.15 (C-03).
- Threads, until 1.1 (A-03, LIB-46, ADR-0020).
- Encoding declarations and encodings other than UTF-8: the caller decodes the file
  (A-01, SRC-05).
- A source CPython's compiler refuses only because its own stack overflows, with a
  ``RecursionError`` at a depth that depends on how CPython was built.
- Interactive input, IPython's escape commands, which are not Python, and
  ``from __future__ import barry_as_FLUFL``, under which ``<>`` is one operator.
- Names of TyPy's own: no fixed-width integer types, no ``unsafe`` blocks and no
  decorators (STD-03).
- The error codes inside ``# type: ignore[...]`` and mypy's ``# mypy:`` comments, which
  are conventions of type checkers rather than of Python (ADR-0005).

7. Open and resolved issues
---------------------------

.. list-table::
   :header-rows: 1

   * - ID
     - Open issue
   * - OI-12
     - Which host serves https://typy-lang.org, https://docs.typy-lang.org and https://packages.typy-lang.org, given that GitHub Pages gives one custom domain to a repository, and how are the apt and dnf repositories signed when the project keeps no long-lived key (NFR-30)? It is settled before 1.0, as nothing is published earlier.
   * - OI-20
     - What do ``breakpoint``, ``help``, ``copyright``, ``credits`` and ``license`` do in a compiled program, where no interactive session or debugger runs, and in which release; and which code refuses ``eval``, ``exec`` and ``compile``, which STD-02 refuses by rule? Until it is settled, a program that names one of them is refused as using a name TyPy does not define.


.. list-table::
   :header-rows: 1

   * - ID
     - Resolved issue
     - Answer
   * - OI-01
     - Does CI need the development image?
     - No: CI installs the pinned tools on its runner and runs the same ``make`` tasks (ADR-0007).
   * - OI-02
     - Do the tests compare the columns of diagnostics with CPython's?
     - Yes: each lexical diagnostic carries CPython's ``offset`` and ``end_offset`` (DIA-13).
   * - OI-03
     - Which Python versions does TyPy follow?
     - Python 3.15 and every later version, for every phase (ADR-0013, which extends ADR-0006).
   * - OI-04
     - Does TyPy write its own lexer or reuse Ruff's?
     - Its own, following CPython's tokenizer (ADR-0001).
   * - OI-05
     - Does the lexer read type comments?
     - It classifies them as CPython's tokenizer does; type checkers read what they hold (ADR-0005).
   * - OI-06
     - What does each release up to 1.0 deliver, and which speed target does each meet?
     - The release plan of section 8, which places every requirement in one release.
   * - OI-07
     - In which release after 1.0 do threads arrive, and how is memory safety under races verified?
     - In 1.1, with biased reference counts and a lock in each built-in container, verified under ThreadSanitizer in CI (ADR-0020).
   * - OI-08
     - How does this document take in the requirements of typy-lang's specification?
     - Every one at once, changed where ADR-0012 to ADR-0014 decide otherwise; appendix A maps each typy-lang ID to TyPy's.
   * - OI-09
     - Does the cycle collector trace what an exception keeps, such as the variables of the frames a generator left?
     - Yes: an exception is traced with its arguments, cause, context, notes and the frame variables kept with it (MEM-06).
   * - OI-10
     - How are objects laid out so that an attribute can be deleted, read through ``__getattr__`` and listed by ``vars()``, without slowing other classes?
     - A deleted attribute holds a marker in its slot, tested only in the classes that can have one (ADR-0019).
   * - OI-11
     - How does a class with several bases lay out its instances so that the methods of each base read their attributes?
     - The first base keeps its offsets; a method of another base reads them from a table of the instance's class (ADR-0018).
   * - OI-13
     - Does an annotation ``float`` accept an ``int``, and ``complex`` a ``float`` or an ``int``, as the typing specification lets them?
     - Yes, and the value stays an ``int``; only a place an ``int`` can reach carries a tag (TYP-11, ADR-0015).
   * - OI-14
     - How does the checker know the class that a metaclass, the keywords of a class statement or a class decorator make?
     - From their annotations, against which their bodies are checked (ADR-0016).
   * - OI-15
     - How does code compiled for a ``dict`` or a ``list`` call the methods a derived class defines again?
     - Through an exact-type check, emitted only where the program defines such a class (ADR-0017).
   * - OI-16
     - Which diagnostic code does a refusal of a feature planned for a later release carry?
     - One code for every such feature, whose message names the requirement and the release (DIA-12).
   * - OI-17
     - What throughput does the parser hold, in MiB of source a second, as NFR-01 sets the lexer's?
     - 4 MiB a second on CPython's ``Lib``, lexing included, below the 5.2 MiB its build in release mode first measured (NFR-35).
   * - OI-18
     - What throughput does the resolver hold, in MiB of source a second, as NFR-35 sets the parser's?
     - 20 MiB a second on CPython's ``Lib``, parsing not included, below the 26 MiB its build in release mode first measured (NFR-40).
   * - OI-19
     - How far does 0.5 hold ``complex`` values, which ``x ** 0.5`` of a ``float`` gives for a negative ``x``, while DAT-22 plans ``complex`` for 0.11?
     - Not at all. A value that may be a ``float`` or a ``complex`` needs a union of classes, which 0.5 does not hold, so 0.5 types ``x ** y`` a ``float`` where its result cannot be a ``complex`` (EXP-04) and refuses the rest as planned for 0.11 (EXP-31), with the ``complex`` values of DAT-23.

8. Release plan
---------------

TyPy follows the phases of a compiler: the front end is built phase by phase, each
compared with CPython, and from the first programs on each release is a slice from the
checker to a running program. Each requirement
belongs to exactly one release; a speed target is the geometric mean run time of the
benchmark suite, built for release, against the same programs written in C.

.. list-table::
   :header-rows: 1
   :widths: 8 40 18 34

   * - Release
     - Delivers
     - Speed target
     - Requirements
   * - 0.1
     - The lexer: CPython's tokens and lexical diagnostics.
     - The lexer reads 40 MiB a second (NFR-01).
     - SRC-01 to SRC-04, TOK-01 to TOK-04, LAY-01 to LAY-04, NAM-01 to NAM-03, NUM-01 to NUM-02, STR-01 to STR-02, FTS-01 to FTS-03, OPR-01, CMT-01 to CMT-02, DIA-01 to DIA-03, NFR-01 to NFR-05, NFR-07
   * - 0.2
     - Literal values and diagnostic columns: numbers, decoded strings with ``\N`` names and lone surrogates, names normalized to NFKC, and CPython's columns.
     - As 0.1.
     - NAM-04, NUM-03 to NUM-04, STR-03, STR-05 to STR-06, DIA-13 to DIA-14, NFR-06
   * - 0.3
     - The parser: the whole grammar, CPython's syntax errors, and the syntax tree of ``ast.parse``.
     - The parser reads 4 MiB a second (NFR-35).
     - SYN-01 to SYN-04, SYN-06, STR-04, NFR-35 to NFR-38
   * - 0.4
     - Names and scopes: the symbol table of ``symtable``, and the errors CPython's compiler finds once a module parses.
     - The resolver reads 20 MiB a second (NFR-40).
     - RES-01 to RES-06, NFR-39 to NFR-40
   * - 0.5
     - The first programs: functions, ``int``, ``float``, ``bool``, ``str`` and ``None``, ``if``, ``while``, ``for`` over ``range``, the operators; ``typy build``, ``run`` and ``check``; the runtime; Linux x86_64.
     - None; the benchmark suite is measured.
     - STD-05 to STD-08, TYP-01 to TYP-06, TYP-11 to TYP-14, TYP-45 to TYP-46, SRC-05 to SRC-06, DAT-01 to DAT-05, DAT-19, DAT-24 to DAT-25, EXP-01 to EXP-06, EXP-09 to EXP-11, EXP-16, EXP-30, SMT-01, SMT-03, CST-01 to CST-02, FUN-01 to FUN-02, LIB-01, MEM-01, CLI-01 to CLI-06, CLI-11, CLI-42, CLI-44 to CLI-45, DIA-04 to DIA-07, DIA-09, DIA-12, EXC-24, NFR-10 to NFR-13, NFR-17 to NFR-18, NFR-22, NFR-41 to NFR-44
   * - 0.6
     - Containers and classes: lists, tuples, dicts, sets, bytes, slicing, comprehensions, f-strings, classes without inheritance; the user documentation.
     - None.
     - TYP-07 to TYP-08, TYP-15, DAT-06 to DAT-12, DAT-14 to DAT-15, EXP-07, EXP-12, FTS-04, SMT-02, CST-03, CLS-01 to CLS-02, CLS-08, CLS-10, CLS-12, LIB-02 to LIB-03, LIB-62, MEM-02, MEM-04, MEM-09, MEM-13 to MEM-14, NFR-14, NFR-19 to NFR-20, DOC-01 to DOC-04
   * - 0.7
     - Exceptions and modules: ``try``, ``raise``, ``with``, ``assert``, ``del``, ``global``, modules and packages, lazy imports, ``typy.toml``, ``sys``, ``math`` and ``open``.
     - None.
     - EXC-01 to EXC-04, EXC-06 to EXC-11, EXC-13, EXC-25, SMT-04 to SMT-08, CST-04 to CST-05, CST-08 to CST-10, CLS-03, CLS-14, MOD-01 to MOD-13, DAT-13, DAT-16 to DAT-17, TYP-17, LIB-04 to LIB-05, LIB-08 to LIB-10, LIB-61, CLI-07, CLI-10, CLI-12, DIA-08, DIA-10 to DIA-11
   * - 0.8
     - Inheritance, generics and protocols: dataclasses, properties, operator methods, ``isinstance``, PEP 695 and ``TypeVar`` generics, protocols, narrowing, ``Final``, ``type`` aliases.
     - None.
     - CLS-04 to CLS-07, CLS-09, CLS-11, CLS-13, CLS-15 to CLS-26, GEN-01 to GEN-21, TYP-09 to TYP-10, TYP-16, TYP-18, SMT-10, SMT-12, EXC-14 to EXC-16, LIB-06, LIB-11 to LIB-17
   * - 0.9
     - Functions as values and generators: closures, ``lambda``, ``nonlocal``, decorators, ``*args`` and ``**kwargs``, ``yield``, generator expressions, ``match`` and ``:=``.
     - Within 5 times C.
     - FUN-03 to FUN-20, EXP-13 to EXP-15, EXP-17 to EXP-24, SMT-09, SMT-11, SMT-13 to SMT-15, CST-06 to CST-07, CST-11, TYP-19 to TYP-23, MEM-11, NFR-26 to NFR-27
   * - 0.10
     - C interoperability and more platforms: ``ctypes``, libraries with C headers, Linux AArch64, cross-compilation and macOS.
     - Within 5 times C.
     - FFI-01 to FFI-16, CLI-08 to CLI-09, CLI-13 to CLI-16, CLI-43, EXC-05, EXC-19, MEM-03, MEM-08, LIB-22, NFR-23 to NFR-24
   * - 0.11
     - The standard library and the rest of typing and classes: the typed standard library modules, ``Literal``, ``overload``, ``Self``, ``TypedDict``, enums, named tuples, the remaining special methods; the command-line options.
     - Within 3 times C; no program slower than CPython (NFR-08).
     - TYP-24 to TYP-26, TYP-28 to TYP-41, TYP-43 to TYP-44, CLS-27 to CLS-58, CLS-60, CLS-64 to CLS-65, DAT-18, DAT-20 to DAT-23, EXP-25 to EXP-29, EXP-31, EXC-17 to EXC-18, EXC-20 to EXC-23, MOD-14 to MOD-15, MOD-17 to MOD-19, LIB-07, LIB-18 to LIB-21, LIB-23 to LIB-45, LIB-49 to LIB-60, LIB-64, CLI-17, CLI-20 to CLI-39, DOC-05, DOC-07, NFR-08, NFR-28
   * - 0.12
     - The dynamic language: ``async`` and ``await``, several bases, ``__getattr__`` and deleted attributes, metaclasses, ``globals()`` and ``vars()``; cycle collection and ``weakref``; Windows and WebAssembly.
     - Within 2 times C.
     - FUN-21, CLS-59, CLS-61 to CLS-63, LIB-47, LIB-63, MEM-05 to MEM-07, MEM-10, MEM-12, CLI-18 to CLI-19, NFR-31
   * - 1.0
     - The whole typeable language (STD-01), the stable ABI between libraries, the installer and package repositories, and every budget.
     - Within 1.5 times C (NFR-09).
     - STD-01 to STD-04, STD-09, SYN-05, MOD-16, CLI-40 to CLI-41, DOC-06, NFR-09, NFR-15 to NFR-16, NFR-21, NFR-25, NFR-29 to NFR-30, NFR-32 to NFR-34
   * - 1.1
     - Threads, memory-safe under races (ADR-0020).
     - As 1.0.
     - LIB-46
   * - 2.0
     - ``doctest``.
     - As 1.0.
     - LIB-48

.. toctree::
   :hidden:

   typy-lang

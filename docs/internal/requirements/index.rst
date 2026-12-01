Software requirements specification
===================================

.. list-table::
   :widths: 25 75

   * - Document
     - Software requirements specification
   * - Version
     - 0.4
   * - Status
     - Draft
   * - Owner
     - TyPy contributors
   * - Last updated
     - 2026-12-01


1. Purpose and scope
--------------------

This document states what TyPy shall do, release by release. It is the first of
TyPy's engineering documents: the :doc:`architecture <../architecture>`, the
:doc:`decision records <../decisions/index>` and the :doc:`detailed design
<../design>` build on it.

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

TyPy runs on, and builds programs for, the platforms below. The release plan orders
them before 1.0 (OI-06).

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

Building needs a C linker driver for the target: ``cc`` for the host's own target,
and for another target the cross toolchain a Linux distribution packages, such as
Debian's ``gcc-aarch64-linux-gnu`` (A-04). On macOS, ``cc`` is the one of Xcode or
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
language (STD-01). A requirement planned for 1.0 may be met earlier, as the release
plan settles (OI-06). Where a requirement names a section of the Language Reference,
it keeps the meaning that section gives.

.. toctree::
   :maxdepth: 1

   language
   types
   lexical
   syntax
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
     - Every test together shall cover every line, function, code region and branch.
     - ``make coverage``
     - M
     - 0.1
   * - NFR-05
     - The crate shall have no runtime dependencies and no ``unsafe`` code.
     - ``Cargo.toml`` and the ``unsafe_code = "forbid"`` lint
     - S
     - 0.1
   * - NFR-06
     - A fuzz target shall run the lexer on mutated inputs in CI. Planned for 0.2.
     - ``make fuzz``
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
     - 1.0
   * - NFR-09
     - The geometric mean run time of the benchmark suite, built for release, shall be within 1.5 times that of the same programs written in C; the release plan sets the targets of the releases before 1.0 (OI-06).
     - The benchmark suite, weekly
     - S
     - 1.0
   * - NFR-10
     - Safe code shall have no use after free, double free, null dereference, out-of-bounds access or read of uninitialised memory.
     - The conformance suite under AddressSanitizer; fuzzing
     - M
     - 1.0
   * - NFR-11
     - The same source, settings, target and compiler version shall give byte-identical output.
     - Building twice in CI and comparing
     - M
     - 1.0
   * - NFR-12
     - The compiler shall not crash on any input; an internal error shall be a diagnostic that asks to report it.
     - Fuzzing each phase for 30 minutes before each release, with no crash
     - M
     - 1.0
   * - NFR-13
     - A hello world program built with ``--release-small`` and linked statically with musl shall be smaller than 100 KB.
     - A size check in CI
     - M
     - 1.0
   * - NFR-14
     - The runtime code and data that a hello world built with ``--release-small`` links, without libc, shall be smaller than 48 KB, and smaller than 32 KB without its large-integer and cycle-collection parts.
     - A size check in CI, for both figures
     - M
     - 1.0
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
     - 1.0
   * - NFR-18
     - Every requirement of section 4 shall have at least one accepted and one refused test program, and every run test shall run alike on each oracle version from its floor up.
     - The conformance suite in CI
     - M
     - 1.0
   * - NFR-19
     - An object header shall take at most 8 bytes.
     - A layout test
     - M
     - 1.0
   * - NFR-20
     - A ``list[int]`` of one million small values shall use at most 8.5 MB.
     - A layout test of the runtime's list
     - M
     - 1.0
   * - NFR-21
     - The compiler shall use at most 1 GB of memory to build a 10,000-line project.
     - A benchmark with a budget
     - M
     - 1.0
   * - NFR-22
     - A debug build and a release build of a program shall run alike.
     - Differential tests in CI
     - M
     - 1.0
   * - NFR-23
     - Every run test of the conformance suite shall give the same output and exit status when built for each supported target and run on it.
     - The conformance suite on an AArch64 CI runner and under ``qemu-user``
     - M
     - 1.0
   * - NFR-24
     - Every conformance test shall give on macOS the output and exit status CPython gives on macOS.
     - The conformance suite on a macOS CI runner
     - M
     - 1.0
   * - NFR-25
     - An instance of a class shall take at most its 16-byte prefix and the sizes of its attributes, each tuple attribute at its own size, rounded up to a multiple of 8 bytes.
     - A layout test of each class's size and offsets against LLVM's
     - M
     - 1.0
   * - NFR-26
     - A value of type ``Callable[[A, ...], R]`` shall hold only a function that takes arguments of the types ``A, ...`` and returns an ``R``, so a call through it passes and returns the values its code expects.
     - Checker tests that refuse each assignment, argument and return that would break it; the sanitizer run of every conformance test
     - M
     - 1.0
   * - NFR-27
     - A generator object shall be one allocation that holds its frame and its position, with no machine stack of its own, and a step of a generator shall allocate nothing but the values it yields.
     - A test of the layout of a generator object in ``typy-codegen``; a runtime test that counts the allocations of a loop over a generator
     - M
     - 1.0
   * - NFR-28
     - Each release shall report the share of a fixed corpus of Python modules that pass ``mypy --strict`` which TyPy compiles unchanged and runs with CPython's output, and the share shall not fall from one release to the next.
     - A corpus run in the release workflow
     - S
     - 1.0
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
     - 1.0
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


6. Out of scope
---------------

- Programs that are not typeable, which TyPy refuses by rule (STD-02): ``eval``,
  ``exec``, ``compile`` and ``__import__`` of text made while the program runs, a
  value whose type no annotation or inference gives, and a class made by ``type()``
  with three arguments (CLS-63).
- CPython's C extension modules and the packages built on them, such as NumPy, which
  need CPython's object layout and C API.
- CPython versions before 3.15 (C-03).
- Threads, until 1.1 (A-03, LIB-46, OI-07).
- Encoding declarations and encodings other than UTF-8: the caller decodes the file
  (A-01, SRC-05).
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
   * - OI-02
     - The columns of diagnostics follow no oracle yet; the tests compare the message, the class and the line with CPython's.
   * - OI-06
     - What does each release up to 1.0 deliver, and which speed target (NFR-09) does each meet? typy-lang's plan reached 5 times the run time of C, then 3 times, before 1.0.
   * - OI-07
     - Do threads arrive in 1.1, as LIB-46 plans, and how is memory safety under races verified?
   * - OI-09
     - Does the cycle collector trace what an exception keeps, such as the variables of the frames a generator left, so that ``raise holder.error``, with ``holder`` a variable of such a frame, frees the cycle of the exception and ``holder`` (MEM-06)?
   * - OI-10
     - How are objects laid out so that an attribute can be deleted (CLS-62), read through ``__getattr__`` (CLS-61) and listed by ``vars()`` (LIB-47), without slowing the typed code of classes that never do so?
   * - OI-11
     - How does a class with several bases lay out its instances and find its methods, so that the methods of each base, compiled once for that base, read their attributes (CLS-59)? CPython keeps attributes in a dictionary and refuses bases whose layouts in C conflict; C++ places a part of the instance for each base and moves ``self`` to it.
   * - OI-12
     - Which host serves https://typy-lang.org, https://docs.typy-lang.org and https://packages.typy-lang.org, given that GitHub Pages gives one custom domain to a repository, and how are the apt and dnf repositories signed when the project keeps no long-lived key (NFR-30)?
   * - OI-14
     - How does the checker know the class that a metaclass, the keywords of a class statement or a class decorator make (CLS-63)? The compiler could run their code while it compiles, or read what their annotations promise, as mypy reads a decorator's.
   * - OI-15
     - How does code compiled for a ``dict`` or a ``list`` call the methods a derived class defines again, when an instance of that class is held where its base is declared (CLS-49), without slowing code that only ever sees the base?
   * - OI-16
     - Does a refusal of a feature planned for a later release carry one diagnostic code that names the release, or the code of the check that refuses it?


.. list-table::
   :header-rows: 1

   * - ID
     - Resolved issue
     - Answer
   * - OI-01
     - Does CI need the development image?
     - No: CI installs the pinned tools on its runner and runs the same ``make`` tasks (ADR-0007).
   * - OI-03
     - Which Python versions does TyPy follow?
     - Python 3.15 and every later version, for every phase (ADR-0013, which extends ADR-0006).
   * - OI-04
     - Does TyPy write its own lexer or reuse Ruff's?
     - Its own, following CPython's tokenizer (ADR-0001).
   * - OI-05
     - Does the lexer read type comments?
     - It classifies them as CPython's tokenizer does; type checkers read what they hold (ADR-0005).
   * - OI-08
     - How does this document take in the requirements of typy-lang's specification?
     - Every one at once, changed where ADR-0012 to ADR-0014 decide otherwise; appendix A maps each typy-lang ID to TyPy's.
   * - OI-13
     - Does an annotation ``float`` accept an ``int``, and ``complex`` a ``float`` or an ``int``, as the typing specification lets them?
     - Yes, and the value stays an ``int``; only a place an ``int`` can reach carries a tag (TYP-11, ADR-0015).

.. toctree::
   :hidden:

   typy-lang

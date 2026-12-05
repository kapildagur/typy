Detailed design of the command and its driver
=============================================

.. list-table::
   :widths: 25 75

   * - Document
     - Detailed design of the command and its driver
   * - Version
     - 0.4
   * - Status
     - Draft
   * - Owner
     - TyPy contributors
   * - Last updated
     - 2026-12-05

1. Purpose and scope
--------------------

This document describes the crates ``typy-driver``, ``typy-cli`` and
``typy-conformance`` in release 0.5: the run of the phases for a request, the
``typy`` command, and the suite that builds programs and runs them against CPython. It
builds on the design of every phase before it, and follows
:doc:`ADR-0040 <../decisions/0040-give-each-rule-one-diagnostic-code>` and
:doc:`ADR-0044 <../decisions/0044-parse-the-command-line-with-clap>`.

Its requirements are CLI-01 to CLI-06, CLI-11, CLI-44, CLI-45, SRC-05, SRC-06,
STD-05 to STD-08, NFR-12,
NFR-17, NFR-18 and NFR-22.

2. Package layout
-----------------

.. list-table::
   :header-rows: 1
   :widths: 35 65

   * - Path
     - Holds
   * - ``crates/typy-driver/src/request.rs``
     - ``Request`` and ``Stage``: the source, the stage to stop after, the mode, the
       output and the TyPy home
   * - ``crates/typy-driver/src/outcome.rs``
     - ``Outcome`` and ``Status``: the source as read, every diagnostic, and the exit
       status they make
   * - ``crates/typy-driver/src/source.rs``
     - The source read as UTF-8, and its refusals: ``TY1001``, ``TY1002`` and
       CPython's ``SyntaxError`` for bytes that are not UTF-8
   * - ``crates/typy-driver/src/phases.rs``
     - The phases in order, each stopping the run at its first error, the form each
       stage writes (CLI-04), and the guard that turns a panic into ``TY9000``
   * - ``crates/typy-driver/src/diagnostics.rs``
     - The errors of the parser, the resolver and the link as ``Diagnostic``\ s, each
       with its code
   * - ``crates/typy-driver/src/outputs.rs``
     - The atomic write of each file a run makes (CLI-45)
   * - ``crates/typy-cli/src/main.rs``, ``src/args.rs``, ``src/commands.rs``
     - The ``typy`` command, its arguments, and each command run with the driver
   * - ``crates/typy-conformance/programs/``
     - The programs of the suite, one folder for each area of the requirements
   * - ``crates/typy-conformance/tests/``
     - The suite: each program run by CPython and by TyPy

``typy-cli`` and ``typy-conformance`` depend on ``typy-driver``, and nothing depends
on ``typy-cli`` (architecture, section 4.3).

3. The driver
-------------

``run(request)`` reads the source and runs the phases in order: lexing, parsing,
resolving, checking, lowering, verifying TyIR, generating code and linking. It stops
after the stage the request names, writing that stage's form, or at the first phase
that reports an error, and returns an ``Outcome``: the source as read, for
``render``, and every diagnostic, the lexer's warnings first. ``Outcome::status``
gives the exit status of CLI-06: ``Internal`` when a diagnostic is ``TY9000``, else
``Failure`` when one is an error, else ``Success``.

A ``Request`` names the source and a ``Stage``: ``Check``, which writes nothing,
``TypedAst``, ``Tyir``, ``LlvmIr``, ``Assembly``, ``Object`` or ``Program``. Its output
is the path given, or else the source's name without ``.py``, with the stage's suffix,
in the current folder. ``with_home`` names the TyPy home, which the conformance suite
and the tests use; otherwise ``Home::locate`` finds it. The stages ``tokens`` and
``ast`` of CLI-04 need the text forms of the lexer and the parser, which those crates
gain later in 0.5.

- **Source.** A source is a file whose name ends with ``.py``, read as UTF-8 (SRC-05).
  Another name is refused with ``TY1001``, and bytes that are not UTF-8 with
  ``TY0001`` and CPython's message for a source it cannot decode. A source that cannot
  be read is ``TY1002``, with its path and the system's reason (SRC-06).
- **Outputs.** A file the run cannot write, an ``--emit`` form or a program, is
  ``TY1003``, with its path and the system's reason, and a file already at that path
  stays as it was (CLI-45).
- **Installation.** The TyPy home is found when the run reaches linking, so ``check``
  and the text stages need none. A home that cannot be found or holds no runtime
  archive is ``TY8001``, and a linker driver that does not start ``TY8002``; each
  message says what to install or to set (CLI-44, ADR-0045). A linker driver that
  fails on the object file TyPy made is ``TY9000``, with the driver's standard
  error.
- **Diagnostics.** The lexer's and the parser's errors become ``Diagnostic``\ s with
  the code of their CPython class, ``TY0001`` for ``SyntaxError`` and so on; the
  lexer's warnings are reported and do not stop the run. The checker's diagnostics are
  ``Diagnostic``\ s already. An error of TyIR's verifier is an internal error.
- **Internal errors.** The driver runs the phases inside ``catch_unwind``: a panic in
  any phase becomes ``TY9000``, "internal error: ...; please report it", with the
  panic's message, and the command exits with status 101 (NFR-12, CLI-06).

4. The command
--------------

.. list-table::
   :header-rows: 1
   :widths: 40 60

   * - Command
     - Effect
   * - ``typy build FILE [-o PATH]``
     - The program, by default ``FILE`` without ``.py`` in the current folder
       (CLI-01)
   * - ``typy build FILE --emit=STAGE``
     - The form of one stage, in a file named after ``FILE`` with the stage's
       extension: ``.tokens``, ``.ast``, ``.typed-ast``, ``.tyir``, ``.ll``, ``.s``
       or ``.o`` (CLI-04)
   * - ``--release``, ``--release-small``
     - The modes of CLI-05; the default is ``debug``
   * - ``typy run FILE [-- ARGS]``
     - Builds the program into a temporary folder, runs it with ``ARGS``, removes
       it, and exits with the program's status (CLI-02)
   * - ``typy check FILE``
     - Every diagnostic, without generating code (CLI-03)

Diagnostics go to standard error in the text form of the diagnostics' design, each
followed by an empty line. The exit status is 0 on success, 1 when the program has
errors or cannot be built, 2 for a wrong use of the command, which clap reports, and
101 for an internal error (CLI-06). Help and usage errors are coloured when standard
output and standard error are both terminals and ``NO_COLOR`` is unset or empty, so
no escape reaches a pipe; TyPy makes the choice and clap reads no variable itself
(ADR-0044). Diagnostics are coloured from 0.11 (CLI-26).

``typy run`` exits with its program's status, or 128 and the signal's number for a
program a signal ended, as a shell does. A temporary folder that cannot be made is
``TY1003``, and a program that cannot be started, as from a temporary folder on a file
system mounted ``noexec``, ends the command with status 126, as a shell gives for a
command it cannot execute.

An internal error is first reported by Rust's own report of the panic, which says
where TyPy failed and which a bug report needs, then as ``TY9000``. ``typy`` reads no
variable that changes its output but ``TYPY_HOME``, ``NO_COLOR`` and
``RUST_BACKTRACE``, which adds a backtrace to that report (CLI-11).

``make -C crates/typy-cli home`` builds ``typy`` in release mode into
``build/home/bin``, beside the runtime's archive in ``build/home/lib/typy``, so the
``typy`` there finds its home by itself.

5. Conformance
--------------

Each program of ``programs/`` is a Python file whose first lines say what it tests:

.. code-block:: python

   # requirement: EXP-03
   # expect: runs

The suite runs each program with CPython 3.15, then builds it with TyPy in the debug
and release modes, with the runtime that counts leaks, and runs each build with the
same input. It compares:

- standard output, byte for byte (STD-05);
- the exit status;
- standard error: for an uncaught exception, the ``Traceback`` line, each ``File``
  line and the exception's line, leaving out the source lines and markers CPython adds
  (STD-07, EXC-24); otherwise all of it;
- no leak reported (NFR-17).

A program marked ``# expect: refused CODE`` is one TyPy refuses: the suite checks that
``typy check`` reports that code, and these are the refused programs of the checker's
table. Each requirement of 0.5 has at least one program of each kind (NFR-18); a test
lists the requirements without one. ``make test-int`` runs the suite.

6. Verification
---------------

.. list-table::
   :header-rows: 1
   :widths: 20 35 45

   * - Level
     - Where
     - What it proves
   * - Unit
     - ``typy-driver/src/**/tests.rs``
     - Each phase's errors as diagnostics with their codes, the stop after each
       stage, and a panic turned into ``TY9000``
   * - Command
     - ``typy-cli/tests/``
     - Each command, run as a subprocess: its output, its files and its exit status,
       for success, a program with errors, a wrong use and an internal error
   * - Conformance
     - ``typy-conformance/tests/``
     - Section 5

7. Risks
--------

.. list-table::
   :header-rows: 1
   :widths: 40 60

   * - Risk
     - Answer
   * - A program's output depends on the machine, so the suite fails at random
     - Programs read no clock, address or hash order (STD-06); the suite runs each
       twice in CI.
   * - The suite grows slow as programs are added
     - It builds programs in parallel, and the slow ones run in the nightly gate
       (NFR-37).

Detailed design of the command and its driver
=============================================

.. list-table::
   :widths: 25 75

   * - Document
     - Detailed design of the command and its driver
   * - Version
     - 0.14
   * - Status
     - Draft
   * - Owner
     - TyPy contributors
   * - Last updated
     - 2026-12-15

1. Purpose and scope
--------------------

This document describes the crates ``typy-driver``, ``typy-cli`` and
``typy-conformance`` in release 0.5: the run of the phases for a request, the
``typy`` command, and the suite that builds programs and runs them against CPython. It
builds on the design of every phase before it, and follows
:doc:`ADR-0040 <../decisions/0040-give-each-rule-one-diagnostic-code>` and
:doc:`ADR-0044 <../decisions/0044-parse-the-command-line-with-clap>`.

Its requirements are CLI-01 to CLI-06, CLI-11, CLI-44, CLI-45, SRC-05, SRC-06,
STD-05 to STD-08, NFR-11, NFR-12, NFR-13, NFR-14, NFR-42, NFR-43,
NFR-44, NFR-17, NFR-18 and NFR-22.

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
   * - ``crates/typy-conformance/surfaces/``
     - The table of each built-in class's members, one file a class
   * - ``crates/typy-conformance/src/surface.rs``
     - ``Surface``, a table read, and ``check_surface``, its check against CPython,
       the suite's programs, the built-ins stub and TyPy
   * - ``crates/typy-conformance/tests/``
     - The suite: each program run by CPython and by TyPy, and each table checked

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
``Tokens``, ``Ast``, ``TypedAst``, ``Tyir``, ``LlvmIr``, ``Assembly``, ``Object`` or
``Program``. Its output is the path given, or else the source's name without ``.py``,
with the stage's suffix, in the current folder. ``with_home`` names the TyPy home,
which the conformance suite and the tests use; otherwise ``Home::locate`` finds it.

``Tokens`` writes ``Tokens::text``: a token a line, the name of its type in CPython's
``tokenize``, its byte offsets and its text quoted, ``NAME 0..5 "print"``, once the
lexer refuses nothing; a source it refuses goes on to the parser, which reports it as
for every other stage. ``Ast`` writes ``typy_parser::dump``, the dump of the tree that
``tests/oracle/cpython_ast.py --full`` writes of CPython's ``ast`` (ADR-0027), so the
two compare line by line; it is written once the source parses, before names are
resolved, as ``ast.parse`` gives a tree of a source whose names would not resolve.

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

5.1 Programs
~~~~~~~~~~~~

The suite holds the programs of each language object in a folder of its own, under
the area of the requirements it belongs to: ``programs/library/print/``,
``programs/values/int/``, ``programs/expressions/addition/``, and a folder for each
function, class, data structure and type as the releases add them (ADR-0046). Each
program is a Python file whose first lines say what it tests:

.. code-block:: python

   # requirement: EXP-02
   # expect: runs

A program marked ``# expect: refused CODE`` is one TyPy refuses: the suite checks
that ``typy check`` reports that code with status 1. Each functional requirement of
0.5 has at least one program of each kind, or a credit in ``credits.txt`` beside the
programs (NFR-18, ADR-0058):

.. code-block:: text

   DAT-02 runs-only
   SRC-06 test PATH::NAME

``runs-only`` marks a requirement that refuses nothing, which needs no refused program.
``test`` names a test function, from the repository's root, such as
``crates/typy-driver/src/tests.rs::a_source_that_cannot_be_read_is_named_with_the_reason``, that shows a requirement of the command, its diagnostics, its
sources or the comparison with the oracle in place of both programs; the suite fails
when the file does not hold that test function, when the requirement is of another
area, and when a refused program tests a requirement marked ``runs-only``. The suite
writes each requirement that lacks a program and a credit to
``build/conformance/requirements.txt`` and fails.

5.2 What is checked
~~~~~~~~~~~~~~~~~~~

The suite runs each program that runs with CPython 3.15, then builds it with TyPy in
the modes ``Debug``, ``Release`` and ``ReleaseSmall``, twice with the TyPy home of
``build/home``, and once with the home of ``build/conformance/home``, whose runtime is
built with ``leak-check``. For each mode it checks:

.. list-table::
   :header-rows: 1
   :widths: 25 50 25

   * - Dimension
     - Check
     - Requirements
   * - Behaviour
     - Standard output byte for byte, the exit status, and standard error: for an
       uncaught exception the ``Traceback`` line, each ``File`` line and the
       exception's line, leaving out the source lines and markers CPython adds;
       otherwise all of it
     - STD-05, STD-07, EXC-24, NFR-22
   * - Leaks
     - The build with ``leak-check`` runs alike and does not end with status 3
     - NFR-17
   * - Memory
     - Its allocations and peak heap bytes, equal in every mode and to the recorded
       figures; its peak resident memory within 5 percent or 8 KiB of the recorded
       figure, the least of three runs of the build in ``/`` with no environment, as
       the environment's size and where the stack and the mappings fall add whole pages
       (ADR-0056)
     - NFR-42
   * - Work
     - The instructions cachegrind counts, within 5 percent of the recorded figure,
       and for ``Release`` fewer than CPython's
     - NFR-42, NFR-43
   * - Size
     - The program's size within 5 percent of the recorded figure
     - NFR-42
   * - Reproducibility
     - The two builds are the same bytes
     - NFR-11

The runtime built with ``leak-check`` writes its figures to file descriptor 3 when the
program ends (the runtime's design, section 5), and the suite starts each program
through ``sh -c 'exec "$0" 3>"$1"'``, so it reads them without a byte of the
program's own output changed. Cachegrind runs each normal build with
``--cache-sim=no`` and its log in a file of its own, so the program's standard error
is untouched.

5.3 Recorded figures
~~~~~~~~~~~~~~~~~~~~

Each run program has two files of figures, one a line, a name and a number, with the
mode first where it differs by mode (ADR-0048), and a kept count of CPython's:

- ``NAME.figures``, committed beside the program, holds its memory figures, which the
  runtime counts the same on every machine:

  .. code-block:: text

     allocations 4
     peak-heap-bytes 640

- ``build/conformance/figures/AREA/OBJECT/NAME.figures`` holds the figures of this
  machine: the instructions, the size and the peak resident memory in each mode, and
  CPython's instructions. A run that finds none writes them, as a machine's first run
  or CI's does; a later run checks against them.

- ``build/conformance/figures/AREA/OBJECT/NAME.cpython`` keeps CPython's instructions
  on the program, the interpreter they were counted with, and the program's whole
  text. A run reuses the count while the interpreter and the text are the same byte
  for byte, and counts again otherwise (ADR-0054), as cachegrind takes about 2.8
  seconds a program on CPython, three quarters of what checking it took.

``make -C crates/typy-conformance record`` builds and measures every program and
writes both files again; a change of the committed files is reviewed as part of the
change that makes it. A figure that moves more than 5 percent either way, or the peak
resident memory more than 8 KiB when that is more (ADR-0047), fails with the figure and
the recorded one, so the figures follow each improvement and leave no room for a
regression. Every machine, CI's included, holds the release build below CPython's
instructions on that machine (NFR-43).

5.4 Surfaces of the built-in classes
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A program tests what its author chose; the table of a class tests that nothing of the
class is left out (ADR-0050). ``surfaces/CLASS.txt`` lists each member CPython 3.15
gives ``CLASS``, one a row, with how the suite uses it:

.. code-block:: text

   # The members of int in CPython 3.15. ...
   __add__ runs expressions/addition/inline.py
   __and__ planned print(7 & 3)
   bit_length planned print((7).bit_length())

A ``runs`` row names a program under ``programs/`` that runs the member; the suite
checks that program as section 5.2 describes. A ``planned`` row gives a line of Python
that uses the member as a program would. A ``refused`` row, ``__invert__ refused TY2002
print(~True)``, gives the code TyPy refuses a member with that a later CPython removes,
and a line CPython 3.15 still runs, which TyPy refuses with that code alone
(ADR-0057). ``tests/surfaces.rs`` checks each table with
``check_surface``:

.. list-table::
   :header-rows: 1
   :widths: 30 70

   * - Check
     - Fails when
   * - Members
     - The rows differ from the names CPython's ``dir()`` gives the class, found
       among the built-ins or in ``types``, as ``NoneType`` is
   * - Programs
     - A ``runs`` row names a file that is not a program of the suite marked
       ``# expect: runs``
   * - Stub
     - A method the built-ins stub declares on the class itself is ``planned``
   * - CPython
     - A ``planned`` line raises an exception. CPython runs every line of a table in
       one process, each in a namespace of its own with its output dropped
   * - TyPy
     - ``typy check`` accepts a ``planned`` line, or reports a code other than
       ``TY7000``

A further test checks that each class the stub declares, among CPython's built-ins
and ``NoneType``, has a table. The count of members each class runs is written to
``build/conformance/surfaces.txt``, such as ``int: 3 of 74 members run``.

5.5 Size of a hello world
~~~~~~~~~~~~~~~~~~~~~~~~~

``tests/size.rs`` builds the hello world with ``--release-small`` and checks it is
under 100 KB (NFR-13), and that it is less than 48 KB larger than an empty C program
linked statically with musl and stripped, which bounds the runtime's code and data
and the program's (NFR-14).

``make test-int`` runs the suite, building the programs in parallel.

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
   * - The figures of instructions and size differ between the development image and
       CI's Ubuntu runner, whose musl, GCC and Valgrind are other versions
     - Only the memory figures, which do not depend on the toolchain, are committed;
       each machine keeps its own baseline of the rest (ADR-0048).

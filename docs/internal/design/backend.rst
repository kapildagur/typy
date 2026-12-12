Detailed design of the back end
===============================

.. list-table::
   :widths: 25 75

   * - Document
     - Detailed design of the back end
   * - Version
     - 0.13
   * - Status
     - Draft
   * - Owner
     - TyPy contributors
   * - Last updated
     - 2026-12-10

1. Purpose and scope
--------------------

This document describes the crates ``typy-codegen`` and ``typy-build`` in release
0.5: the translation of TyIR into LLVM IR and object code for the host, and the link
of that code with the runtime into a program. It builds on :doc:`TyIR's design <ir>`
and :doc:`the runtime's design <runtime>`, whose layouts and functions the generated
code uses, under ADR-0011, which reaches LLVM through inkwell,
:doc:`ADR-0041 <../decisions/0041-carry-exceptions-by-error-return>` and
:doc:`ADR-0042 <../decisions/0042-link-programs-statically-with-musl-by-default>`.

Its requirements are CLI-01, the ``llvm-ir``, ``asm`` and ``obj`` stages of CLI-04,
the modes of CLI-05, CLI-42, FUN-02, the sites of EXC-24, NFR-11, NFR-13 and NFR-22.

2. Package layout
-----------------

.. list-table::
   :header-rows: 1
   :widths: 35 65

   * - Path
     - Holds
   * - ``crates/typy-codegen/src/options.rs``
     - ``Mode`` and ``Emit``, what a compilation is asked for
   * - ``crates/typy-codegen/src/target.rs``
     - The host's triple, its baseline processor and LLVM's target machine
   * - ``crates/typy-codegen/src/layout.rs``
     - The LLVM type of each TyIR type and of each object compiled into a program, as
       the runtime lays it out, and the alignment of such an object
   * - ``crates/typy-codegen/src/runtime.rs``
     - The signatures of the runtime's ``typy_`` functions, each declared at its first
       call
   * - ``crates/typy-codegen/src/generator.rs``
     - The state of a compilation: LLVM's module and builder, the LLVM value of each
       TyIR value, and the objects compiled into the program
   * - ``crates/typy-codegen/src/functions.rs``, ``src/instructions/``
     - Each function, and each TyIR instruction and terminator, one module for each
       family: ``constants``, ``integers``, ``strings``, ``calls`` and ``ownership``
   * - ``crates/typy-codegen/src/sites.rs``
     - The constants of each raising site: path, line and function (EXC-24)
   * - ``crates/typy-codegen/src/entry.rs``
     - The program's ``main``
   * - ``crates/typy-codegen/src/emit.rs``
     - LLVM's pipeline for the mode, and the object file, assembly or LLVM IR
   * - ``crates/typy-build/src/error.rs``
     - ``BuildError``, which names the path or the tool that stopped a build
   * - ``crates/typy-build/src/home.rs``
     - The TyPy home and the runtime archive of a target in it
   * - ``crates/typy-build/src/link.rs``
     - The linker driver's arguments, and the atomic write of the program

``typy-codegen`` depends on ``typy-ir`` and on inkwell 0.11 with the feature
``llvm19-1-force-static``, LLVM 19 linked statically, so ``typy`` runs where LLVM is
not installed. It is the only crate that depends on LLVM (architecture, section 4.3).
``typy-build`` depends on no crate of TyPy, only on ``tempfile`` for the folder a link
happens in, and runs the linker as a subprocess with an argument list.

3. Public API
-------------

.. list-table::
   :header-rows: 1
   :widths: 40 60

   * - Name
     - What it is
   * - ``typy_codegen::compile(&Module, Mode, Emit)``
     - The bytes of the object file of a TyIR module, or of its LLVM IR or assembly
       as text
   * - ``Mode``
     - ``Debug``, ``Release`` or ``ReleaseSmall``: LLVM's pipelines ``O0``, ``O2``
       and ``Oz`` (CLI-05)
   * - ``Emit``
     - ``Object``, ``Assembly`` or ``LlvmIr`` (CLI-04)
   * - ``typy_build::Home::locate()``
     - The TyPy home: ``TYPY_HOME`` when set and not empty (CLI-11), else the folder
       above the one that holds the running ``typy``; ``Home::at(root)`` takes it from
       a path. Either fails when the home holds no runtime archive, so a broken
       installation stops the build before any code is generated
   * - ``typy_build::link(&Home, object, output, Symbols)``
     - The program of the object file's bytes, linked and written to ``output``
       atomically, keeping its symbols or dropping them
   * - ``Symbols``
     - ``Keep`` or ``Strip``; the driver strips a ``ReleaseSmall`` build
   * - ``BuildError``
     - What stopped a build: the running executable's unknown path, a missing runtime
       archive, a linker driver that did not start or failed, or a folder or file that
       could not be written

4. Code generation
------------------

4.1 Types and functions
~~~~~~~~~~~~~~~~~~~~~~~

Each TyIR type takes the runtime's layout: ``Int`` an ``i64``, ``Float`` a
``double``, ``Bool`` an ``i1``, which LLVM stores in a byte, ``Str`` and
``Complex`` a pair of ``i64`` or of ``double``, a union a tag byte and the widest
member, and ``None`` no value. A ``str`` or a ``complex`` passed to the runtime goes
as its two fields, one register each, as C's calling convention passes the runtime's
16-byte structure. A function of the program is an internal LLVM function
named ``typy.`` and its name, which takes each parameter whole, a ``str`` as one
aggregate that LLVM passes in two registers. Every function can raise, so each returns
a flag of one bit that is set when it raised (ADR-0041): an ``i1`` alone for a function
that returns ``None``, else ``{ value, i1 }``, which LLVM returns in registers.
Every function is declared before any is defined, so a call may name a function the
module defines after it, as Python allows.

A module variable is two internal LLVM globals, zero until the program sets them:
``typy.global.NAME``, its value, and ``typy.global.NAME.set``, an ``i1`` that tells
whether it is set. ``global.store`` loads the flag and, when it is set, releases the
old value; it then stores the new value and sets the flag. ``global.clear`` releases
the value the same way and clears the flag. ``retain`` calls ``typy_int_retain`` or
``typy_str_retain`` only for a value that holds a reference, as ``release`` does.
``str.from_bool`` is a ``select`` between the inline texts ``True`` and ``False``, so
writing a ``bool`` calls nothing and allocates nothing.

4.2 Instructions
~~~~~~~~~~~~~~~~

The fast paths are inline: ``int.add``, ``int.sub`` and ``int.mul`` of two inline
ints use LLVM's overflow intrinsics on the shifted values and call the runtime only on
overflow or a big operand; ``int.floordiv`` and ``int.mod`` of two inline ints, which
may raise, divide the words with ``sdiv`` and ``srem`` when the divisor is not zero
and round the quotient and the remainder towards negative infinity, as the words'
quotient is the values' and their remainder the word of the values', and call the
runtime for a divisor of zero, a big operand, or the quotient of ``-2**62 // -1``,
which overflows 63 bits; ``int`` comparisons compare words when both are inline;
a ``float`` is a ``double``, ``float.neg`` LLVM's ``fneg`` and ``float.abs``
``llvm.fabs``, and its text the runtime's ``typy_str_from_float``; ``float.from_int``
of an inline ``int`` is ``sitofp`` and calls the runtime for a big one, and
``int.truediv`` of two inline ``int`` values of 53 bits or fewer and a divisor not
zero divides their doubles with ``fdiv``, which rounds as the exact quotient would,
and calls the runtime otherwise; ``float.COMPARISON_int`` compares doubles when the ``int`` is inline and of 53 bits or
fewer, which convert exactly, and tests the runtime's order otherwise; ``float``
arithmetic is LLVM's, with the division by zero tested before. Every other
operation calls its runtime function. One that may raise, such as ``int.lshift``,
passes the address of a slot of the frame, made at the start of the function's entry
block so a loop does not grow the stack, for its result, and tests the flag it
returns as a ``call`` does. ``retain`` and ``release`` test the
representation and touch the count only of a reference.

Each TyIR block is an LLVM block, the entry the function's own, and each block
parameter a phi at its start. A ``jump`` or a ``branch`` gives each phi of its target
the value of its argument from the LLVM block it ends, which is not the TyIR block's
own when an operation's fast path split it: ``int.add`` ends in ``int.add.done``.
``instructions/flow.rs`` makes the blocks and the phis before any instruction, so a
jump back to a loop's header finds its phis.

A ``call`` or a raising operation tests the flag and branches. On the way to its error
successor, a block of its own calls ``typy_traceback_add`` with the address of the
call's site, a private constant of the program that holds the module's source path,
the function's name, ``<module>`` for ``__main__``, and the line; each text is one
constant however many sites name it. The error successor then releases what the frame
owns and ``propagate`` returns with the flag set (EXC-24).

4.3 Entry and recursion
~~~~~~~~~~~~~~~~~~~~~~~

``main`` calls ``typy_start``, then ``typy.__main__``, then
``typy_report_uncaught`` when ``__main__`` raised, then ``typy_finish``, and returns
``typy_finish``'s status, 1 after an exception nothing caught. Each function's entry
compares ``llvm.frameaddress`` with the word ``typy_stack_limit`` the runtime exports,
and when it is below calls ``typy_raise_recursion`` and returns with the flag set
(FUN-02); its body starts in the block after, ``body``. Nothing in the frame is owned
yet, so the guard releases nothing, and the caller's error path adds the call's line,
as for any exception.

4.4 Modes and determinism
~~~~~~~~~~~~~~~~~~~~~~~~~

``Debug`` runs no optimisation; ``Release`` and ``ReleaseSmall`` run LLVM's default
pipelines for ``O2`` and ``Oz``, and ``ReleaseSmall`` marks each function ``optsize``
and ``minsize``, as ``clang -Oz`` does, so code generation chooses small code too. Code is built for the target's baseline processor,
never the build machine's, each function in a section of its own so the linker drops
what no one calls. Symbol names come from the program, constants are laid out in the
order TyIR gives them, and LLVM's output for one module and one mode is the same on
every run (NFR-11). A debug build and a release build of a program run alike (NFR-22),
which the conformance suite checks by building each program in both modes.

The code is position-independent, so the same object links into the static program
of ADR-0042 and into the dynamic one CLI-43 plans. LLVM's verifier checks each module before the pipeline runs, so a defect of the
code generator stops the build with LLVM's message, an internal error, rather than
reaching the optimiser.

4.5 Constants
~~~~~~~~~~~~~

A constant the value holds itself is an LLVM constant: an ``int`` that fits in 63
bits is its value shifted left by one, and a ``str`` of 15 bytes or fewer is its two
words, the bytes and then a last byte that holds the inline flag, the ASCII flag and
the length.

A larger ``int`` and a longer ``str`` refer to an object compiled into the program: a
private constant named ``typy.object.N``, numbered in the order TyIR gives them, laid
out as the runtime lays out a big integer or a text, with the immortal count
``u32::MAX``. ``retain`` and ``release`` never change that count, so the object is
never written and lies in read-only memory. Each object is aligned as the allocator
aligns one of its size (ADR-0037), to 16 bytes or more, so the word of a big integer
is its address plus one. LLVM 19 has no constant ``or``; the sum sets the same bit.

5. Linking
----------

The TyPy home holds, for each target, the runtime's archive:
``lib/typy/<target>/libtypy_runtime.a``, such as
``lib/typy/x86_64-unknown-linux-musl/``. ``make`` builds the archive and lays out a
home in the build folder for the tests; an installed ``typy`` finds its home beside
its ``bin`` folder.

``link`` makes a new folder beside ``OUTPUT``, named ``.typy-`` and random letters,
writes the object file into it, and runs musl's linker driver there:

.. code-block:: sh

   musl-gcc -static -o FOLDER/program FOLDER/program.o \
       HOME/lib/typy/TARGET/libtypy_runtime.a -Wl,--gc-sections

adding ``-s`` after ``-static`` to strip the symbols, which keeps a hello world under
100 KB (NFR-13). It then renames the program to ``OUTPUT``, which it replaces, and
removes the folder. The folder is on the file system of ``OUTPUT``, so the rename is
atomic: a reader of ``OUTPUT`` never sees half a program, and a failed link leaves
``OUTPUT`` as it was. Two links into one folder never share a file.

The linker driver gets ``PATH`` alone from the environment. Debian's ``musl-gcc`` runs
the compiler ``REALGCC`` names, and GCC reads ``LIBRARY_PATH`` and others, so any
other variable could change the program (CLI-11). A program linked twice from one
object file has the same bytes.

When the linker driver fails, ``BuildError::LinkerFailed`` carries its standard
error, which the driver reports as ``TY9000``: a failed link is an error of TyPy's,
not the program's. A missing linker driver or runtime archive is an error of the
installation, and its message says what to install or to set.

6. Verification
---------------

.. list-table::
   :header-rows: 1
   :widths: 20 35 45

   * - Level
     - Where
     - What it proves
   * - Unit
     - ``typy-codegen/src/**/tests.rs``
     - The LLVM IR of each TyIR instruction and terminator, as text; the layout of
       each type against the runtime's sizes and offsets
   * - Unit
     - ``typy-build/src/**/tests.rs``
     - The linker's arguments with and without symbols, the home found from
       ``TYPY_HOME`` and from the executable's place, the atomic write, the linker's
       environment, and each error, against a home whose runtime archive is empty
   * - Integration
     - ``typy-build/tests/link.rs``
     - A C program that calls the runtime links with the archive ``make`` lays out in
       ``build/home``, writes through it, and links to the same bytes twice
   * - Conformance
     - ``typy-conformance``
     - Every accepted program built in each mode runs as CPython runs it (NFR-22)
   * - Determinism
     - ``typy-conformance/tests/programs.rs``
     - Each program built twice gives the same bytes (NFR-11)
   * - Cost
     - ``typy-conformance/tests/programs.rs``
     - Each program's instructions and size within 5 percent of the recorded
       figures, and fewer instructions than CPython's (NFR-42, NFR-43)
   * - Size
     - ``typy-conformance/tests/size.rs``
     - A hello world built with ``--release-small`` is under 100 KB (NFR-13)

7. Risks
--------

.. list-table::
   :header-rows: 1
   :widths: 40 60

   * - Risk
     - Answer
   * - LLVM 19's API changes with a later LLVM
     - One major version for each release (ADR-0011), and only this crate depends on
       it; the unit tests of each instruction show what an upgrade changes.
   * - Static LLVM makes ``typy`` large and slow to link
     - A debug test executable of ``typy-codegen`` is 73 MB and links in under two
       seconds; the programs ``typy`` builds carry none of it.
   * - A static LLVM needs libraries beside LLVM's own
     - Debian's ``llvm-config`` lists Polly among LLVM's libraries, so the development
       image and CI install its static libraries too. At run time ``typy`` needs only
       the C and C++ standard libraries, zlib, zstd and libffi, which every Linux
       distribution carries; the linker drops the others LLVM lists, such as z3.
   * - The linker embeds a path or a time, and builds differ
     - The reproducibility test builds each program twice; musl's static link with
       ``--gc-sections`` embeds neither.

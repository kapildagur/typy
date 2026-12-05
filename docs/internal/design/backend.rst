Detailed design of the back end
===============================

.. list-table::
   :widths: 25 75

   * - Document
     - Detailed design of the back end
   * - Version
     - 0.1
   * - Status
     - Draft
   * - Owner
     - TyPy contributors
   * - Last updated
     - 2026-12-05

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
   * - ``crates/typy-codegen/src/target.rs``
     - The host's triple, its baseline processor and LLVM's target machine
   * - ``crates/typy-codegen/src/layout.rs``
     - The LLVM type of each TyIR type, as the runtime lays it out
   * - ``crates/typy-codegen/src/runtime.rs``
     - The declarations of the runtime's ``typy_`` functions
   * - ``crates/typy-codegen/src/functions.rs``, ``src/instructions/``
     - Each function, and each TyIR instruction and terminator, one module for each
       family
   * - ``crates/typy-codegen/src/sites.rs``
     - The constants of each raising site: path, line and function (EXC-24)
   * - ``crates/typy-codegen/src/entry.rs``
     - The program's ``main``
   * - ``crates/typy-codegen/src/emit.rs``
     - LLVM's pipeline for the mode, and the object file, assembly or LLVM IR
   * - ``crates/typy-build/src/home.rs``
     - The TyPy home and the runtime archive of a target in it
   * - ``crates/typy-build/src/link.rs``
     - The linker driver's arguments, and the atomic write of the program

``typy-codegen`` depends on ``typy-ir`` and on inkwell 0.11 with the feature
``llvm19-1``, LLVM 19 linked statically, so ``typy`` stays one executable. It is the
only crate that depends on LLVM (architecture, section 4.3). ``typy-build`` depends
on no crate of TyPy and runs the linker as a subprocess with an argument list.

3. Public API
-------------

.. list-table::
   :header-rows: 1
   :widths: 40 60

   * - Name
     - What it is
   * - ``typy_codegen::compile(&Module, Mode, Emit)``
     - The object file of a TyIR module, or its LLVM IR or assembly as text
   * - ``Mode``
     - ``Debug``, ``Release`` or ``ReleaseSmall``: LLVM's pipelines ``O0``, ``O2``
       and ``Oz`` (CLI-05)
   * - ``typy_build::Home::locate()``
     - The TyPy home: ``TYPY_HOME`` when set (CLI-11), else the folder above the one
       that holds the running ``typy``
   * - ``typy_build::link(&Home, object, output, Mode)``
     - The program, linked and written to ``output`` atomically

4. Code generation
------------------

4.1 Types and functions
~~~~~~~~~~~~~~~~~~~~~~~

Each TyIR type takes the runtime's layout: ``Int`` an ``i64``, ``Float`` a
``double``, ``Bool`` an ``i1`` in a register and an ``i8`` in memory, ``Str`` and
``Complex`` a pair of ``i64`` or of ``double``, a union a tag byte and the widest
member, and ``None`` no value. A function of the program is an internal LLVM function
named ``typy.`` and its name; it returns its result and a flag of one bit that is set
when it raised (ADR-0041), which LLVM returns in registers.

4.2 Instructions
~~~~~~~~~~~~~~~~

The fast paths are inline: ``int.add``, ``int.sub`` and ``int.mul`` of two inline
ints use LLVM's overflow intrinsics on the shifted values and call the runtime only on
overflow or a big operand; ``int`` comparisons compare words when both are inline;
``float`` arithmetic is LLVM's, with the division by zero tested before. Every other
operation calls its runtime function. ``retain`` and ``release`` test the
representation and touch the count only of a reference.

A ``call`` or a raising operation tests the flag and branches. Its error successor
first calls ``typy_traceback_add`` with the site's path, line and function, then
releases what the frame owns and returns with the flag set (EXC-24).

4.3 Entry and recursion
~~~~~~~~~~~~~~~~~~~~~~~

``main`` calls ``typy_start``, ``typy.__main__`` and ``typy_finish``, and returns
``typy_finish``'s status. Each function's entry compares ``llvm.frameaddress`` with
the runtime's stack limit and raises ``RecursionError`` when it is below (FUN-02).

4.4 Modes and determinism
~~~~~~~~~~~~~~~~~~~~~~~~~

``Debug`` runs no optimisation; ``Release`` and ``ReleaseSmall`` run LLVM's default
pipelines for ``O2`` and ``Oz``. Code is built for the target's baseline processor,
never the build machine's, each function in a section of its own so the linker drops
what no one calls. Symbol names come from the program, constants are laid out in the
order TyIR gives them, and LLVM's output for one module and one mode is the same on
every run (NFR-11). A debug build and a release build of a program run alike (NFR-22),
which the conformance suite checks by building each program in both modes.

5. Linking
----------

The TyPy home holds, for each target, the runtime's archive:
``lib/typy/<target>/libtypy_runtime.a``, such as
``lib/typy/x86_64-unknown-linux-musl/``. ``make`` builds the archive and lays out a
home in the build folder for the tests; an installed ``typy`` finds its home beside
its ``bin`` folder.

``link`` runs musl's linker driver:

.. code-block:: sh

   musl-gcc -static -o OUTPUT.partial OBJECT HOME/lib/typy/TARGET/libtypy_runtime.a \
       -Wl,--gc-sections

adding ``-s`` for ``ReleaseSmall``, which drops the symbols so a hello world stays
under 100 KB (NFR-13), then renames ``OUTPUT.partial`` to ``OUTPUT``, so a reader of
``OUTPUT`` never sees half a program. When the linker fails, its standard error is
the diagnostic ``TY9000``, as a failed link is an error of TyPy's, not the program's.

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
     - The linker's arguments for each mode, the home found from ``TYPY_HOME`` and
       from the executable's place, and the atomic write
   * - Conformance
     - ``typy-conformance``
     - Every accepted program built in each mode runs as CPython runs it (NFR-22)
   * - Determinism
     - ``typy-conformance/tests/reproducible.rs``
     - Each program built twice gives the same bytes (NFR-11)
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
     - Measured once the crate builds; LLVM is linked once into the executable, and
       the programs it builds carry none of it.
   * - The linker embeds a path or a time, and builds differ
     - The reproducibility test builds each program twice; musl's static link with
       ``--gc-sections`` embeds neither.

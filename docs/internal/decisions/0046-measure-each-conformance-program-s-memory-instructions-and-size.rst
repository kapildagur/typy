ADR-0046: Measure each conformance program's memory, instructions and size
==========================================================================

Status
------

Superseded by ADR-0048

Date
----

2026-12-05

Context
-------

The conformance suite checks that a program TyPy builds behaves as CPython runs it
(STD-05) and frees what it allocates (NFR-17). A general-purpose language is also
judged by what its programs cost: the memory each object takes (DAT-01, NFR-19,
NFR-20, NFR-27, NFR-41), the work each operation does (NFR-08), and the size of the
program (NFR-13, NFR-14). Each language object, a function, a class, a data structure
or a type, arrives with its own programs, so a change that makes one object slower or
larger should fail the suite at that object, not wait for the weekly benchmarks.

The programs are small, so their wall-clock time is mostly process start-up and
varies from run to run by more than a regression would add. The runtime knows exactly
how many allocations a program makes and how many bytes it holds at its peak.

Options considered
------------------

For the work a program does:

1. **Instructions executed, counted by Valgrind's cachegrind:** the same count on
   every run and every machine, so a change of a few percent shows; Valgrind joins the
   development image and CI, a 14.7 MB download.
2. **Wall-clock time against CPython's:** no new tool, but only a program slower than
   CPython fails, so TyPy's own regressions pass while it stays faster.

For how strictly each figure is held:

1. **Memory exactly, the rest within 5 percent:** the allocations and the peak heap
   bytes are deterministic, so any change is a change of behaviour; instructions,
   sizes and the peak resident memory move a little with LLVM and the linker.
2. **Upper budgets only:** fewer updates, but small regressions and improvements pass
   unseen.
3. **Everything exactly:** every change of LLVM or of code generation touches many
   recorded figures.

Decision
--------

Option 1 for each. Every run program of the suite is built in each mode and measured:

- its allocations and peak heap bytes, which the runtime built with ``leak-check``
  reports, held exactly and equal in every mode;
- its peak resident memory, the instructions cachegrind counts and the size of the
  program, each mode's held within 5 percent;
- the instructions CPython executes to run it, recorded with the figures, which the
  release build shall stay below (NFR-43).

The figures are recorded in a file beside each program, which
``make -C crates/typy-conformance record`` writes, and a change is reviewed as a
change of the file. A figure that falls by more than 5 percent fails too, so the
recorded figures follow each improvement and never leave room for a regression.

Consequences
------------

- A regression in one object's memory, work or size fails the programs of that
  object, with the figure and the recorded one.
- The development image and CI carry Valgrind.
- An LLVM upgrade or a change of code generation that moves many figures is recorded
  in one command and reviewed in one diff.
- The weekly benchmarks keep NFR-08 and NFR-09, which compare run time on larger
  programs.

Related requirements
--------------------

NFR-08, NFR-13, NFR-14, NFR-17, NFR-18, NFR-22, NFR-42, NFR-43.

ADR-0048: Commit each program's memory figures and keep its machine figures in the build
========================================================================================

Status
------

Accepted

Date
----

2026-12-05

Context
-------

ADR-0046 measures each conformance program's allocations, peak heap bytes, executed
instructions, peak resident memory and size, and commits all of them in a file beside
the program. Two kinds of figure are mixed in that file:

- The allocations and the peak heap bytes are counted by the runtime. They are exact,
  and the same on every machine and with every toolchain.
- The instructions, the sizes and the peak resident memory depend on LLVM, GCC, musl
  and Valgrind. They move when any of them changes, and CI's Ubuntu runner has other
  versions of them than the development image that records the figures.

Committing the second kind makes every change of code generation touch many files, and
puts CI at risk of failing on a toolchain difference rather than a regression.

Options considered
------------------

1. **Commit the memory figures, and keep the machine's figures in the build folder:**
   CI and every reviewer see a change of memory; each machine keeps its own baseline of
   the rest, recorded on its first run.
2. **Commit no figure:** no churn, but no change of memory is seen from one commit to
   the next.
3. **Commit every figure, as ADR-0046 does:** every change is seen, at the cost of churn
   and of CI's toolchain.

Decision
--------

Option 1. Each run program is measured as ADR-0046 and ADR-0047 describe:

- its allocations and peak heap bytes, held exactly, are committed in ``NAME.figures``
  beside the program;
- its instructions, sizes and peak resident memory in each mode, held within 5 percent
  (peak resident memory within 5 percent or 8 KiB), are kept in
  ``build/conformance/figures/``, at the program's place under ``programs/``. A run
  that finds none writes them, as a machine's first run or CI's does, and a later run
  checks against them;
- the instructions CPython executes to run the program are counted on every run, so
  the release build is held below them (NFR-43) on every machine, CI's included.

``make -C crates/typy-conformance record`` writes both again.

Consequences
------------

- A change of what an object allocates or holds shows in the diff and fails CI until
  it is recorded.
- A slowdown or growth shows on the machine that made it, against that machine's last
  recording; CI checks the release build against CPython.
- The suite runs CPython under Valgrind for every program on every run, about a second
  each, in parallel.

Related requirements
--------------------

NFR-17, NFR-42, NFR-43.

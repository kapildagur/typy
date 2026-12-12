ADR-0054: Reuse CPython's instruction count while the program and the interpreter are unchanged
================================================================================================

Status
------

Accepted

Date
----

2026-12-12

Context
-------

The conformance suite holds each program built for release below the instructions
CPython runs it in (NFR-43), and counts both with Valgrind's cachegrind (ADR-0046).
Cachegrind runs CPython about 150 times slower than it runs alone: CPython's start-up
alone is some 65 million instructions, so counting one program takes about 2.8
seconds. All the rest of a program's check, nine builds, nine runs and three counts of
TyPy's own program, takes about 0.85 seconds. Counting CPython was three quarters of
the suite's time, about 250 of the 4 minutes 15 seconds of a full run on the
development machine.

That count depends on the program's text and on the interpreter alone. A change to
TyPy, which is what each run of the suite checks, cannot change it.

Options considered
------------------

1. **Count CPython on every run.** What the suite did. Each check costs the same, and
   most of it measures something that did not change.
2. **Keep the count in the committed figures.** Every machine would compare with one
   machine's count, though instructions differ between machines, which is why they
   are kept apart from the memory figures (ADR-0048).
3. **Keep the count on this machine, beside its figures, and reuse it while the
   program's text and the interpreter are the same.** Each count is still made by
   cachegrind on this machine, once.
4. **Check fewer modes, or skip the reproducibility builds, for each program.** Saves
   less than option 3, and leaves a requirement unchecked (NFR-11, NFR-42).

Decision
--------

Option 3. ``build/conformance/figures/AREA/OBJECT/NAME.cpython`` keeps the count, the
interpreter it was counted with, and the program's whole text. The interpreter is
named by its version and build, ``sys.version``, and by the path, size and modification
time of its executable, read once each run. A count is reused only when both match
byte for byte; comparing the whole text rather than a hash leaves no two programs that
could share a count. Otherwise cachegrind counts CPython again and the file is
rewritten. Nothing else in a program's check changes: each mode is still built twice
and once against the counting runtime, run, compared with CPython's run, and measured.

Consequences
------------

- A full run of the suite takes about 54 seconds instead of about 4 minutes 15
  seconds; one that checks a few programs with ``ONLY`` takes a few seconds.
- The first run on a machine, a run after ``make clean``, and a run after the
  interpreter is rebuilt or replaced count every program, as before.
- CPython's count no longer moves from run to run with its hash seed, as it is one
  measurement; the release build is compared with that measurement.
- Behaviour is still compared with a run of CPython on every check, as that run takes
  about 18 milliseconds.

Related requirements
--------------------

NFR-42, NFR-43.

ADR-0056: Take a program's peak resident memory as the least of three runs
==========================================================================

Status
------

Accepted

Date
----

2026-12-13

Context
-------

The conformance suite holds a program's peak resident memory within 5 percent or 8 KiB
of the figure this machine recorded (ADR-0047), and measures it with one run of the
build whose runtime counts. ADR-0047 took the noise to be two pages: where the stack
and the mappings fall moves the peak by that much from run to run.

The noise is wider. With the environment fixed, one program of the suite peaks at 56,
60 or 64 KiB, in 38, 52 and 10 percent of 2,000 runs, and inside the suite a run lands
a page further at times. A run 12 KiB from the recorded one failed a check on placement
alone in about one full run of the suite in two, each time in other programs. The noise
only adds pages, as a run whose stack or mappings straddle one more page touches it,
and never takes them.

Options considered
------------------

1. **Widen the slack to 12 KiB.** Hides the noise, and a change of three pages in a
   small program would pass unseen.
2. **Record a range of runs and accept any figure within it.** Needs many runs at each
   recording to find the range, and the range itself moves with the machine's load.
3. **Take the least peak of three runs, both when recording and when checking.** As
   the noise only adds, the least of a few runs falls on the lowest pages. Of three runs
   of the program above, the least is 56 or 60 KiB but for about one time in a thousand,
   within the slack of ADR-0047.

Decision
--------

Option 3. The counting build of each program runs three times in each mode; its output
is compared with CPython's on the first, and its peak resident memory is the least of
the three. The slack of ADR-0047 stands.

Consequences
------------

- The check of the peak resident memory fails on placement about once in a thousand
  programs instead of about once a run, and a change of more than two pages still
  fails.
- Each program takes two more runs of its counting build in each mode, a few
  milliseconds each; a full run of the suite takes as long as before, within its
  noise.
- The machine's figures are recorded again once, as the least of three runs is lower
  than one run's figure.

Related requirements
--------------------

NFR-42.

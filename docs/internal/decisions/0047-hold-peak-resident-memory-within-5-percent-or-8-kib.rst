ADR-0047: Hold peak resident memory within 5 percent or 8 KiB
=============================================================

Status
------

Accepted

Date
----

2026-12-05

Context
-------

ADR-0046 holds each conformance program's peak resident memory within 5 percent of
its recorded figure. Measured over 30 runs in the development container, the peak of
one program built once moves between 60 and 68 KiB, and of another between 92 and
100 KiB: where the kernel places the stack and the mappings changes from run to run,
and with it the pages the program touches. Five percent of 64 KiB is less than one
4 KiB page, so the check would fail at random.

Turning off the randomisation, with ``setarch -R``, would make the figure exact, but
Docker's default security profile refuses the system call it needs, so the suite
would measure differently in the container and on a CI runner.

Options considered
------------------

1. **5 percent or two pages, whichever is more:** the figure stays a check on the
   memory each object takes, and the spread of placement passes.
2. **The least of several runs:** less spread, but more runs, and still no bound.
3. **No check of the peak resident memory:** the runtime's exact allocations and peak
   heap bytes remain, but the memory of the program's code, data and stack goes
   unwatched.

Decision
--------

Option 1. The peak resident memory of a program may move 5 percent or 8 KiB either
way, whichever is more; every other figure keeps the rule of ADR-0046.

Consequences
------------

- The check of the peak resident memory never fails on placement alone, and a change
  of more than two pages, or 5 percent of a large program, still fails.
- The allocations and the peak heap bytes stay exact, so a change in what an object
  allocates still shows at once.

Related requirements
--------------------

NFR-42.

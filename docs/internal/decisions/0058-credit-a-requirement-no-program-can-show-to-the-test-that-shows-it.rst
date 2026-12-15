ADR-0058: Credit a requirement no program can show to the test that shows it
============================================================================

Status
------

Accepted

Date
----

2026-12-15

Context
-------

NFR-18, as version 0.32 of the specification words it, asks every requirement of
section 4 for a run program and a refused program of the conformance suite. Two kinds
of requirement cannot meet it.

- A requirement that refuses nothing has no refused program to give. ``float`` is an
  IEEE 754 double (DAT-02), division by zero raises ``ZeroDivisionError`` (EXP-03),
  and an object is freed with its last reference (MEM-01): a program that breaks
  none of them is refused for another requirement.
- A requirement of the command, of its diagnostics, of its source files or of the
  comparison with the oracle is not a property of one program. ``typy build
  --emit=STAGE`` (CLI-04), a status of 2 for a wrong use (CLI-06), a stable code for
  each diagnostic (DIA-09) and a source that cannot be read (SRC-06) are shown by the
  command's tests, which run ``typy`` as a subprocess or call the driver, and what
  the comparison leaves out, such as the recursion limit (STD-06), by the tests of
  the suite's own comparison. A program of the suite is one Python file.

The suite only wrote the requirements that lacked a program to a report, so the gap
went unseen.

Options considered
------------------

1. **A program for each, however contrived.** A refused program tagged DAT-02 tests
   something else, and the format of a program would need command arguments and
   expected output for CLI-06.
2. **Move NFR-18 to a later release.** Leaves 0.5 without the rule that every
   requirement it meets is tested.
3. **Credits beside the programs.** A file of the suite marks a requirement that
   refuses nothing, and names the test that shows a requirement of the command, its
   diagnostics, its sources or the oracle in place of its programs. The suite checks each credit
   and fails while a requirement of the release lacks a program or a credit.

Decision
--------

Option 3. ``crates/typy-conformance/credits.txt`` holds one credit a line:

- ``ID runs-only`` says the requirement refuses nothing, so it needs no refused
  program.
- ``ID test PATH::NAME`` names the test function ``NAME`` in the file ``PATH``, from
  the repository's root, that stands for both programs of a requirement of the
  command (``CLI``), its diagnostics (``DIA``), its sources (``SRC``) or the
  comparison with the oracle (``STD``). Such a requirement is about what the command
  or the suite does with a source, not about a program that runs or is refused, so
  one kind of credit serves both; a requirement often
  names several tests, one for the case that succeeds and one for each way it fails.

The suite refuses a credit for a requirement the release does not plan, a test
credited for a requirement of another area, a file that does not hold ``fn NAME(``,
and ``runs-only`` for a requirement a refused program tests. NFR-18 is reworded to
say what the credits allow.

Consequences
------------

- The suite fails while a requirement of the release has neither a program nor a
  credit, so a release cannot be cut with an untested requirement.
- A test that is renamed or removed fails the suite until its credit follows.
- A credit says which test shows a requirement but not that the test shows it all;
  review of the change that adds it judges that, as it judges a program's tags.

Related requirements
--------------------

NFR-18.

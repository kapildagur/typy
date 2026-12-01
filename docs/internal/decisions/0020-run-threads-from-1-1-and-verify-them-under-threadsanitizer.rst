ADR-0020: Run threads from 1.1 and verify them under ThreadSanitizer
====================================================================

Status
------

Accepted

Date
----

2026-12-01

Context
-------

ADR-0014 keeps programs on one thread until 1.0, with threads in a later release that
are memory-safe under races, and leaves open which release and how that safety is
shown. Free-threaded CPython keeps its objects safe under races with biased reference
counts and a lock in each built-in container, and tests itself under
ThreadSanitizer.

Options considered
------------------

1. **Threads in 1.1,** with biased reference counts (MEM-12) and a lock in each
   built-in container, as free-threaded CPython does; verified by running the
   conformance suite and thread stress tests under ThreadSanitizer in CI.
2. **Threads in a later 1.x release,** chosen when 1.0 ships, with the same design and
   verification.

Decision
--------

Option 1. Threads arrive in 1.1. Each object header holds its owning thread and a
shared count from 1.0 (MEM-12), so 1.1 changes no layout. Built-in containers take a
lock of their own for each operation, as free-threaded CPython's do. CI runs the
conformance suite and stress tests of shared lists, dicts, sets and reference counts
under ThreadSanitizer, and a report of a data race in the runtime fails the build.

Consequences
------------

- ``threading``, ``queue`` and ``concurrent.futures`` stay refused until 1.1, with a
  diagnostic that names it (DIA-12).
- The cost of biased counts on one thread is held to 2 percent (NFR-31) from 1.0.
- A race in a program's own logic stays the program's, as in Python; the runtime
  promises that no race corrupts memory.

Related requirements
--------------------

A-03, LIB-46, MEM-12, NFR-31.

ADR-0014: Run programs on one thread until 1.0
==============================================

Status
------

Accepted

Date
----

2026-12-01

Context
-------

Rust's safety includes freedom from data races, proved at compile time. Python lets
threads share mutable objects, so no Python implementation can prove the absence of
races in a program's logic; what it can promise is that a race never corrupts memory,
as free-threaded CPython does. Threads also cost the runtime: reference counts and
object headers that two threads may change at once. typy-lang assumed one thread up
to 1.0 while already shaping its object header for threads.

Options considered
------------------

1. **Threads in 1.0, memory-safe under races.** More runtime work before the first
   release.
2. **One thread until 1.0; threads in a later release, memory-safe under races.**

Decision
--------

Option 2. Up to 1.0 a program runs on one thread, and ``threading`` is refused with a
diagnostic that names its planned release. Threads come in a release after 1.0, with
memory safety under races; a race in the program's own logic stays the program's, as
in Python. The runtime's object header leaves room for an owning thread, so threads
do not change its layout.

Consequences
------------

- The runtime counts references with plain instructions until threads arrive.
- The release of threads and how memory safety under races is verified are open
  (OI-07).

Related requirements
--------------------

A-03.

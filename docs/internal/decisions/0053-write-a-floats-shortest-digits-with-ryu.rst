ADR-0053: Write a float's shortest digits with Ryu
==================================================

Status
------

Accepted

Date
----

2026-12-10

Context
-------

``repr()`` and ``str()`` of a ``float`` give the shortest decimal digits that read back
as the same double, and of those the closest to its exact value; when two are equally
close, the one whose last digit is even (DAT-02). CPython takes them from David Gay's
``dtoa.c`` in mode 0, then lays them out in ``format_float_short``: an exponent from
``1e+16`` up and from ``1e-05`` down, and ``.0`` after an integral value.

The runtime depends on nothing but ``core`` and the C library (architecture, section
4.3). ``core`` formats a ``float`` with ``{:e}`` in its shortest digits, but breaks a
tie upward: of a million random doubles, 256 came out with a last digit one above
CPython's, each an exact tie, such as ``-118860293375883.62``, which ``core`` writes
``-1.1886029337588363e14``. Its formatting also adds about 16 KB to a program.

Options considered
------------------

1. **``core``'s formatter.** No code of TyPy's, but its digits differ from CPython's on
   ties, so it does not meet DAT-02.
2. **Ryu (Ulf Adams, PLDI 2018) in the runtime.** The shortest and closest digits, a tie
   to the even digit, in 64-bit and 128-bit arithmetic, with two tables of 128-bit
   multipliers, powers of five and their inverses, about 10.7 KB.
3. **Schubfach (Raffaello Giulietti), as Java's ``Double.toString`` has since 19.** The
   same digits from one table of 617 powers of ten, with a simpler proof but fewer
   versions to compare with.
4. **A port of CPython's ``dtoa.c``.** CPython's digits by construction, from about
   2,500 lines of big-number C, and slower.
5. **The ``ryu`` crate.** The least code, but the runtime's first dependency, and its
   text read back to lay it out as Python does.

Decision
--------

Option 2, which the maintainers chose. The runtime's ``float`` module finds the
shortest digits with Ryu's algorithm, written for TyPy from the paper, and
``str::from_float`` lays them out as ``format_float_short`` does in mode ``'r'``.
``crates/typy-runtime/scripts/generate-float-tables.py`` writes the two tables of
multipliers from Python's exact integers, and, for the tests, checksums of CPython's
``repr()`` of a fixed sequence of pseudo-random doubles and of the doubles near
powers of two, powers of ten and ties; ``make tables-check`` fails when either file
differs from what CPython 3.15 gives.

Consequences
------------

- ``repr()`` of a ``float`` gives CPython's text, ties included, and the tests compare
  it with CPython's on several hundred thousand doubles in a second.
- The runtime keeps no dependency.
- The tables take about 10.7 KB, in a program that writes a ``float`` only. Ryu's
  smaller tables, which compute most multipliers as they go, take about 1 KB at some
  speed; a later decision record may weigh them if programs' size calls for it.
- The algorithm is TyPy's own code, under the same tests and coverage as the rest of
  the runtime.

Related requirements
--------------------

DAT-02, LIB-01.

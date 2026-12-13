ADR-0055: Raise a float to a power as glibc does on the same CPU
================================================================

Status
------

Accepted

Date
----

2026-12-13

Context
-------

CPython's ``float.__pow__`` handles zeros, infinities, NaNs and negative bases itself,
then calls the C library's ``pow`` (EXP-02). On Linux that is glibc's, which since
glibc 2.28 is Arm's double-precision ``pow`` of 2018: a logarithm from a table of 128
entries, a product with the exponent, and an exponential from a table of 128 entries,
within 0.52 units in the last place but not always correctly rounded.

glibc builds that ``pow`` twice for x86_64 and picks one when a program starts: one
compiled with FMA, used when the CPU has FMA and AVX2 (or FMA4), and one without. In
the FMA build the compiler fuses each product into the addition that uses it, 21
places in all, so the two builds round some results differently. Of 1,000,000 random
pairs of the regions where rounding is hardest, glibc's two builds differ in 721 by one
unit in the last place, so CPython's last digit of ``x ** y`` depends on the CPU.

The runtime is linked against musl (ADR-0042), whose ``pow`` is Arm's code compiled
without FMA. It gives glibc's plain build's answers in all of those 1,000,000 pairs,
and differs from CPython on an FMA machine in about one result of 2,250, as in
``0.5814600201410829 ** 1.3544717859608664``.

Options considered
------------------

1. **Call musl's ``pow``.** No code of TyPy's own, and the answer of CPython on a
   CPU without FMA, but one result in about 2,250 differs from CPython's on the
   CPUs of the last ten years.
2. **A correctly rounded ``pow``, such as CORE-MATH's.** The best answer by its own
   measure, but neither of glibc's, so it differs from CPython on every CPU.
3. **Arm's ``pow`` in the runtime, built both ways, chosen as glibc chooses.** The
   plain variant is musl's code; the fused variant fuses exactly the 21 operations
   glibc 2.41's FMA build fuses, read from its machine code. The runtime reads the
   CPU's features once, as glibc's resolver does, so a program and CPython on one
   machine give the same bits.

Decision
--------

Option 3. ``float/power.rs`` holds CPython's ``float_pow`` and ``float/power/`` holds
Arm's ``pow``: the logarithm, the exponential and their tables. One generic body
serves both variants, which differ only in the multiply-adds: two roundings in the
plain variant, the ``vfmadd`` instruction in the fused one, which is compiled for FMA
and called only on a CPU that has it. The fused variant is chosen as glibc's
``ifunc-fma4.h`` chooses its FMA and FMA4 builds, which fuse the same operations: when
the system enables the AVX state and the CPU has FMA and AVX2, or FMA4 and FMA, as
AMD's CPUs from Piledriver on have.

``scripts/generate-pow-tables.py`` derives the tables from their definitions with
Python's ``decimal``, as Arm's comments define them: the inverse of each interval's
center rounded to a few bits, its logarithm rounded to a multiple of 2^-43 and the
rest of it, and 2^(k/128) with its rounding error. ``make tables-check`` regenerates
them. The polynomials' coefficients are constants of Arm's fit, kept as written.

Consequences
------------

- ``x ** y`` gives CPython's bits on the machine the program runs on, with glibc 2.28
  or later on either kind of CPU; the tests compare both variants with CPython run
  each way, and the variant this machine chooses with its C library.
- A CPU with FMA4 but not FMA, AMD's Bulldozer of 2011, takes the plain variant, as it
  cannot run the fused one, where glibc takes its FMA4 build; CPython built against
  musl, as on Alpine, takes the plain variant on every CPU. Either may differ from TyPy
  in the last digit of one result in about 2,250.
- The fused variant takes one test of a cached choice per call; the cost is measured
  with the other programs (NFR-42).
- Arm's code is MIT licensed; its notice is kept in the module that ports it.

Related requirements
--------------------

EXP-02, NFR-42.

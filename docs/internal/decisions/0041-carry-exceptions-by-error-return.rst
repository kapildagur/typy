ADR-0041: Carry exceptions by error return
==========================================

Status
------

Accepted

Date
----

2026-12-05

Context
-------

Compiled programs raise exceptions from 0.5: ``ZeroDivisionError`` (EXP-03),
``ValueError`` for a negative shift (EXP-05), ``RecursionError`` when the stack runs
out (FUN-02), and an uncaught exception ends the program with its type and message on
standard error and exit status 1 (STD-07). ``try`` and ``except`` arrive in 0.7.
Python programs raise often, not only in errors: a ``for`` loop over an iterator ends
on ``StopIteration``, and a ``dict`` lookup in a ``try`` raises ``KeyError`` as a
matter of course. Reference counts must be released on every path out of a frame
(MEM-01), and a hello world built small shall stay under 100 KB (NFR-13).

Options considered
------------------

1. **Error return:** a call or an operation that can raise returns a flag beside its
   value, with the exception in the runtime's state; the caller branches on it, to a
   handler or to blocks that release what the frame holds and return the error to its
   own caller. CPython's interpreter and mypyc work so.
2. **Native unwinding:** LLVM's ``invoke`` and landing pads with the platform's
   unwinder, as C++ and Rust unwind: no cost while nothing is raised, but a raise costs
   thousands of cycles, every program links the unwinder, and the cleanup of each
   frame lives in landing pads.
3. **``setjmp`` and ``longjmp``:** a jump to the nearest handler, which skips the
   frames between, so their reference counts are never released.

Decision
--------

Option 1. In TyIR an operation that can raise ends its block with two successors, one
for its result and one for its error; the error successor releases what the frame
owns and passes the error up, or runs a handler from 0.7. The runtime keeps the
exception being raised in its state, and a program's entry prints an uncaught one and
exits with status 1.

Consequences
------------

- A raise and a handler cost a few branches, so exceptions used for control flow stay
  cheap.
- Programs link no unwinder, which keeps a small build small (NFR-13).
- Each call that can raise costs a test of its flag, which the processor predicts; the
  optimiser removes the test after calls it proves cannot raise.
- Every cleanup is explicit TyIR, which the verifier checks and the optimiser sees.
- Calls into C (FFI, 0.10) need a shim that turns a C error into a raised exception,
  as C cannot unwind through TyPy's frames anyway.

Related requirements
--------------------

EXP-03, EXP-05, FUN-02, STD-07, MEM-01, NFR-13.

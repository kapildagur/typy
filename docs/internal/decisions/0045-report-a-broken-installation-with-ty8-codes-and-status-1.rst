ADR-0045: Report a broken installation with TY8 codes and status 1
==================================================================

Status
------

Accepted

Date
----

2026-12-05

Context
-------

``typy build`` needs two things from where it is installed: the runtime's archive in
the TyPy home, and musl's linker driver, ``musl-gcc`` (ADR-0042). Either can be
missing: a home moved without its ``lib`` folder, a ``TYPY_HOME`` that names the wrong
folder, or a host without musl's tools. The program is not at fault, and neither is
TyPy's code.

ADR-0040 gives codes to CPython's errors (``TY0``), TyPy's rules on files, names and
modules (``TY1``), its rules on types (``TY2``), planned features (``TY7000``) and
internal errors (``TY9000``). CLI-06 gives the exit statuses 0 for success, 1 for a
program with errors, 2 for a wrong use and 101 for an internal error. A broken
installation fits none of them, and ``TY9000`` asks the reader to report a defect of
TyPy's, which this is not.

Options considered
------------------

1. **A family of its own, ``TY8``,** one code for each thing missing, with status 1:
   the message says what to install or to set, and the code names the problem in the
   public reference of codes.
2. **``TY9000`` and status 101:** no new codes, but the message asks the reader to
   report a problem that is theirs to fix.
3. **A message without a code and status 1,** as ``rustc`` writes "linker ``cc`` not
   found": simple, but the only diagnostics without a code.

Decision
--------

Option 1. ``TY8`` is the family of problems of TyPy's installation: ``TY8001`` for a
TyPy home that cannot be found or holds no runtime archive, and ``TY8002`` for a
linker driver that does not start. Each message names the path or the tool and says
what to install or to set. ``typy`` exits with status 1, which CLI-06 now gives to a
program that has errors or cannot be built. A linker driver that starts and fails on
an object file TyPy made stays ``TY9000`` with status 101, as that is TyPy's defect.

Consequences
------------

- Every diagnostic has a code, and a reader can look up each one.
- Status 1 means the build did not happen for a reason the user can fix; status 101
  stays the one that asks for a report.
- A tool or file TyPy needs in a later release, such as a cross linker for another
  target (CLI-14), takes the next ``TY8`` code.

Related requirements
--------------------

CLI-06, CLI-44, DIA-06, DIA-09.

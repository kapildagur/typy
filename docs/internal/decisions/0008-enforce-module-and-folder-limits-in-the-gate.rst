ADR-0008: Enforce module and folder limits in the gate
======================================================

Status
------

Accepted

Date
----

2026-12-01

Context
-------

typy-lang, the earlier TyPy, wrote down that a module stays under about 400 lines,
and nothing checked it. After 13 releases in 24 days one folder held 166 modules,
one module 2,933 lines, and one enum named the methods of every built-in type, so a
change to one type touched files that held all the others. A rule that only a
reviewer enforces gives way as soon as a deadline is close.

Options considered
------------------

1. **A written rule, kept by review.** What typy-lang had.
2. **A check in the commit gate and CI, with listed exceptions.** A module or a
   folder over its limit stops the commit, and names itself and the fix.
3. **Limits on functions only, through Clippy's ``too_many_lines``.** Already on, as
   part of the pedantic lints; it keeps functions short and says nothing of modules
   or folders.

Decision
--------

Option 2, with option 3 kept. ``make layout-check``, part of ``make check`` and of
CI's static checks, reads ``make/layout.toml``: a Rust or Python module has at most
400 lines, a test module at most 800, and a folder at most 20 modules. A file past a
limit is listed in the file's exceptions with its reason; the only one is the
generated table of name characters.

Consequences
------------

- A module grows to 400 lines at most, then is split by responsibility, as
  ``lexer.rs`` was split into ``lines``, ``quoted``, ``brackets`` and ``tokens``.
- A folder of more than 20 modules is grouped into sub-folders by domain.
- An exception is visible in review, with its reason, in one file.

Related requirements
--------------------

NFR-07.

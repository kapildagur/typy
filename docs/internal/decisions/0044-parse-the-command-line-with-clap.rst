ADR-0044: Parse the command line with clap
==========================================

Status
------

Accepted

Date
----

2026-12-05

Context
-------

``typy`` has the commands ``build``, ``run`` and ``check`` in 0.5 (CLI-01 to CLI-05),
exits with status 2 on wrong usage (CLI-06), and grows about thirty options by 0.11:
optimisation levels, ``-C KEY=VALUE``, lists of ``--emit`` stages, ``-W``, ``-A`` and
``-D``, ``--color``, ``-v`` and commands found on ``PATH`` (CLI-20 to CLI-39). It
reads no environment variable that changes its output but ``TYPY_HOME`` and
``NO_COLOR`` (CLI-11). The project keeps its dependencies few.

Options considered
------------------

1. **clap,** with its derive: help, usage errors with status 2, external subcommands
   and coloured help on a terminal come with it; a well-known dependency of a few
   crates.
2. **lexopt,** a parser of a few hundred lines without dependencies: TyPy writes its
   help, its usage errors and its dispatch.
3. **A parser of TyPy's own,** with no dependency at all.

Decision
--------

Option 1. ``typy-cli`` parses its arguments with clap 4 and its derive. TyPy chooses
the colour itself, from whether the stream is a terminal and from ``NO_COLOR``, and
passes the choice to clap, so clap reads no other variable (CLI-11); ``--color``
(CLI-26) sets the same choice from 0.11.

Consequences
------------

- Help and usage errors read like those of other Rust tools, coloured on a terminal,
  with exit status 2.
- clap's crates join ``Cargo.lock``, pinned and reviewed as every dependency is
  (architecture, section 7.4), and only ``typy-cli`` depends on them.
- The styles of help and of diagnostics are set together, so ``typy`` colours both
  alike.

Related requirements
--------------------

CLI-01 to CLI-06, CLI-11, CLI-26, CLI-32.

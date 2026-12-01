Contributing
============

Set up
------

You need Docker with Compose v2, GNU Make and Git. Every task runs in the development
container, which ``make`` builds from ``docker/dev/Dockerfile`` the first time:

.. code-block:: sh

   make hooks
   make check

``make hooks`` runs ``make check`` before each commit.

The image holds only the tools the tasks use, at the versions ``make versions``
lists, and is built again when one of them or the Dockerfile changes. ``make shell``
opens a shell in the container; an editor can attach to the running container,
``typy-dev-1``. Settings of your own, such as a ``.devcontainer`` folder, stay out of
the repository: Git ignores it.

To work without Docker, install those versions, with Rust from ``rust-toolchain.toml``
and CPython as ``python3.15`` or named by ``PYTHON``, and add ``HOST=1`` to each
command: ``make HOST=1 check``. CI works this way.

Everyday commands
-----------------

The root ``Makefile`` holds the workspace's tasks, and runs the shared ones in
every crate. A crate's own tasks are in its ``Makefile``: run
``make -C crates/typy-lexer help`` to list the lexer's.

.. list-table::
   :header-rows: 1
   :widths: 30 70

   * - Command
     - Does
   * - ``make check``
     - The gate of a commit: formatting, lints, module and folder sizes, documents,
       ASCII, each crate's tests and generated tables
   * - ``make fmt``
     - Formats the Rust code
   * - ``make test``
     - The fast tests of every crate, the examples and their output
   * - ``make test-int``
     - The tests against CPython 3.15, which fetch CPython's sources once
   * - ``make coverage``
     - Every test with coverage; fails under 95 percent of lines, functions,
       regions or branches, ``COVERAGE_FLOOR`` in ``make/common.mk``
   * - ``make bench``
     - The benchmarks, against their budgets
   * - ``make fuzz``
     - The fuzz targets on mutated inputs, for ``FUZZ_SECONDS`` seconds, 60 unless
       given; CI runs them for 300 and keeps the corpus they grow
   * - ``make docs``
     - The published documentation, in strict mode, into ``build/docs``
   * - ``make docs-internal``
     - The engineering documents, into ``build/internal``
   * - ``make shell``
     - A shell in the development container
   * - ``make image``
     - Builds the development image again

Repository layout
-----------------

.. list-table::
   :header-rows: 1
   :widths: 30 70

   * - Path
     - Holds
   * - ``crates/typy-lexer/``
     - The lexer: ``src/`` by section of the Language Reference, ``tests/``,
       ``examples/``, ``benches/``, ``scripts/`` and its ``Makefile``
   * - ``docs/``
     - The published documentation, in reStructuredText for Sphinx
   * - ``docs/internal/``
     - The engineering documents: requirements, decision records and design; not
       published
   * - ``make/common.mk``
     - How every ``Makefile`` runs tasks, in the container or on the host, and the
       pinned tool versions
   * - ``docker/dev/``
     - The development image and the compose file that runs it
   * - ``.github/``
     - The CI workflows and the action that installs the pinned tools

Changes
-------

- Read the requirements and the decision records in ``docs/internal`` before
  changing behaviour. A change of behaviour updates the requirement, the design,
  the tests, the published documentation and ``CHANGELOG.rst`` together.
- Put code in the module of its domain. A module stays under 400 lines and a folder
  under 20 modules; ``make layout-check`` names one that grows past, so split it by
  responsibility before adding to it.
- A test name is a sentence about the behaviour it checks.
- A commit's subject says what the change does, in the imperative and in ASCII:
  "Read t-strings in format specifications".
- ``make check`` passes before every commit.

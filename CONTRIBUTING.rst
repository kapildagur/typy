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
lists, and is built again when one of them or the Dockerfile changes. The container
may use all of the host's CPUs but two, so a build or a test run that fills every CPU
it is given leaves the host room to run; ``make DEV_CPUS=4 dev`` gives it another
number. ``make shell``
opens a shell in the container; an editor can attach to the running container,
``typy-dev-1``. Settings of your own, such as a ``.devcontainer`` folder, stay out of
the repository: Git ignores it.

Build output lives in the container's volume ``target``, never in the repository.
Each crate builds in place, without incremental caches, so the volume grows only when
a build changes how a crate is compiled, such as a new dependency or new flags.

To work without Docker, install those versions, with Rust from ``rust-toolchain.toml``,
CPython as ``python3.15`` or named by ``PYTHON``, the development libraries of the
LLVM major version ``LLVM_MAJOR`` gives with Polly's, such as Debian's ``llvm-19-dev``
and ``libpolly-19-dev``, and musl with its ``musl-gcc``. Then add ``HOST=1`` to each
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
     - The tests against CPython 3.15, which fetch CPython's sources once, but the
       slow ones
   * - ``make test-slow``
     - The slow tests, marked ``#[ignore]`` with their reason: the oracle over every
       file of CPython's sources, and over every snippet its files compile
   * - ``make test-all``
     - The fast, the integration and the slow tests
   * - ``make coverage``
     - Every test with coverage; fails under 95 percent of lines, functions,
       regions or branches, ``COVERAGE_FLOOR`` in ``make/common.mk``, which a
       crate's Makefile may raise, as the lexer's and the resolver's raise it to 100.
       Each crate is measured by its own tests alone: its run first removes the
       profiles and the workspace's builds earlier runs left, so neither another
       crate's tests that run its code nor an earlier build of it counts
   * - ``make bench``
     - The benchmarks, against their budgets
   * - ``make fuzz``
     - The fuzz targets on mutated inputs, for ``FUZZ_SECONDS`` seconds, 60 unless
       given; the nightly gate runs them for 300 and keeps the corpus they grow
   * - ``make docs``
     - The published documentation, in strict mode, into ``build/docs``
   * - ``make docs-internal``
     - The engineering documents, into ``build/internal``
   * - ``make shell``
     - A shell in the development container
   * - ``make -C crates/typy-conformance record``
     - Measures every conformance program and writes its figures again, after a
       change that moves them on purpose: the memory figures beside each program,
       which you commit and review as part of your change, and this machine's figures
       in ``build/conformance/figures``
   * - ``make -C crates/typy-cli home``
     - ``typy`` in release mode, with the runtime, in the TyPy home ``build/home``;
       run it in the container as ``build/home/bin/typy``
   * - ``make dist TAG=vX.Y.Z``
     - The TyPy home packed into ``build/dist`` as a tarball with its SHA-256, the
       same bytes from the same build
   * - ``make release-check TAG=vX.Y.Z``
     - Fails unless the tag names the workspace's version and ``CHANGELOG.rst``
       dates its section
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
     - The CI workflows and the action that installs the pinned tools: ``ci.yml``,
       the checks of each change, and ``nightly.yml``, the full gate with the slow
       tests and the fuzz targets, which a maintainer can also start by hand

Changes
-------

- Read the requirements and the decision records in ``docs/internal`` before
  changing behaviour. A change of behaviour updates the requirement, the design,
  the tests, the published documentation and ``CHANGELOG.rst`` together.
- Put code in the module of its domain. A module stays under 400 lines and a folder
  under 20 modules; ``make layout-check`` names one that grows past, so split it by
  responsibility before adding to it.
- A module uses only the modules its crate's layers allow, the table ``[layers]`` of
  ``make/layout.toml``: in the parser, ``engine`` knows nothing of ``actions``, and
  ``actions`` nothing of the driver. ``make layout-check`` names a use that crosses
  a layer, and refuses a table that forms a cycle.
- A change that implements a member of a built-in class, such as ``int.__sub__``,
  adds programs that run it under ``crates/typy-conformance/programs/`` and changes
  the member's row in ``crates/typy-conformance/surfaces/CLASS.txt`` from ``planned``
  to ``runs``, naming one of them. ``make test-int`` fails until it does.
- A test name is a sentence about the behaviour it checks.
- A commit's subject says what the change does, in the imperative and in ASCII:
  "Read t-strings in format specifications".
- ``make check`` passes before every commit.

Releasing
---------

A release is a tag on ``main`` that names its version, and the release workflow,
``.github/workflows/release.yml``, publishes it:

1. A commit "Prepare X.Y.Z" sets ``version`` in the workspace's ``Cargo.toml`` and
   turns the changelog's ``Unreleased`` section into ``X.Y.Z - YYYY-MM-DD``. A
   version that breaks compatibility goes out first as a release candidate, such as
   ``X.Y.Z-rc.1``.
2. Once CI passes on that commit, tag it and push the tag:
   ``git tag -a vX.Y.Z -m "TyPy X.Y.Z"`` and ``git push origin vX.Y.Z``.
3. The workflow checks the tag against the version and the changelog
   (``make release-check``) and packs the TyPy home for x86-64 Linux
   (``make dist``). Its publish job waits for a maintainer to approve the
   ``release`` environment; give that environment required reviewers in the
   repository's settings so it waits.
4. On approval it signs the archive's provenance through Sigstore, creates the
   GitHub release from the changelog's section with the archive and its SHA-256, and
   downloads the archive back to verify it and run a program with it. A version with
   a suffix, such as ``-rc.1``, is published as a pre-release.

Check a downloaded archive with ``sha256sum --check`` and its provenance with
``gh attestation verify ARCHIVE --repo kapildagur/typy``.


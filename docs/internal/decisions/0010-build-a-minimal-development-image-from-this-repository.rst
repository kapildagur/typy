ADR-0010: Build a minimal development image from this repository
=================================================================

Status
------

Accepted

Date
----

2026-12-01

Context
-------

ADR-0003 ran typy-lang's development image by name. That image is 6.6 GB, holds
LLVM, cross toolchains and four CPython releases the lexer does not use, and exists
only on a machine that builds typy-lang. ADR-0009 took the container out of the
repository, which left a contributor with no defined environment at all. The tasks
need few tools: the Rust toolchain, a nightly and cargo-llvm-cov for coverage,
CPython 3.15.2 as the oracle, uv, and the usual developer tools.

Options considered
------------------

1. **Each developer's own container, as ADR-0009 has it.** Nothing to maintain; no
   two environments alike.
2. **Publish typy-lang's image.** One image for both projects; every contributor
   pulls 6.6 GB of tools the lexer does not use.
3. **A Dockerfile in this repository, holding only the pinned tools.** Small, built
   anywhere Docker runs, and changed in the same commit as the versions it pins.

Decision
--------

Option 3. ``docker/dev/Dockerfile`` builds on the official ``rust`` slim image and
copies ``uv`` from its official image, both pinned by digest. It installs the
toolchain of ``rust-toolchain.toml``, the nightly with ``llvm-tools-preview``,
cargo-llvm-cov, CPython through uv, and git, make, curl, gdb, less and ssh. It runs
as a user with the developer's ids, keeps Cargo's registry and build output in
volumes, and is built from a context that holds only ``rust-toolchain.toml``.

``make/common.mk`` passes every version as a build argument and names the image after
a hash of the Dockerfile and the versions, so a change to either builds a new image on
the next task. ``docker/dev/compose.yaml`` runs it; ``make`` runs every task there
unless ``HOST=1``, and CI keeps installing the same versions on its runner
(ADR-0007). ``.devcontainer`` stays out of the repository, for each developer's own
editor settings. This supersedes ADR-0009.

Consequences
------------

- A clone on any machine with Docker builds the image with its first ``make`` task.
- The image is 2.2 GB, against typy-lang's 6.6 GB, and builds in about five
  minutes. The two Rust toolchains are 1.5 GB of it: the pinned stable one, and the
  nightly that alone measures branch coverage.
- A version changes in ``make/common.mk``, and the image, a developer's machine and CI
  follow it.

Related requirements
--------------------

C-02, A-02.

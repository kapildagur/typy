ADR-0007: Run CI on the runner without the development image
=============================================================

Status
------

Accepted

Date
----

2026-12-01

Context
-------

Development runs in typy-lang's development image (ADR-0003). The image is 6.6 GB:
it holds LLVM, cross toolchains and four CPython releases that the lexer does not
need, and it is not published to a registry (OI-01). CI needs far less: the Rust
toolchain of ``rust-toolchain.toml``, a nightly toolchain and cargo-llvm-cov for
coverage, CPython 3.15.2 as the oracle, and uv to install Sphinx. Pulling the image
for every job would cost minutes before the first check runs.

Options considered
------------------

1. **Publish the development image and run each job in it.** One environment
   everywhere; every job pulls 6.6 GB, and the image has to be published first.
2. **Build a slim image for CI.** Smaller; a second image to build, publish and keep
   in step with the first.
3. **Install the pinned tools on the runner, and run the same ``make`` tasks there.**
   Each job installs only what it uses, from caches after the first run.

Decision
--------

Option 3. ``make/common.mk`` pins the versions of the tools, and ``HOST=1`` runs a
task on the machine itself instead of in the container. The composite action
``.github/actions/setup`` reads the pins with ``make versions`` and installs what a
job needs; Cargo's output, uv's downloads and the CPython sources are cached. CI runs
``make`` tasks, so it checks exactly what a developer checks.

Consequences
------------

- No CI job pulls the development image; ``.devcontainer`` serves local development
  only.
- The pins in ``make/common.mk`` and ``rust-toolchain.toml`` must match the image's
  versions; a change to the image changes them in the same commit.
- A developer with the tools installed can work without Docker, with ``HOST=1``.
- The benchmark runs on CI's runner, not on the machine NFR-01 names, so a slower
  runner can fail it; the budget leaves a margin of about 40 percent.

Related requirements
--------------------

C-02, A-02, NFR-01, NFR-04.

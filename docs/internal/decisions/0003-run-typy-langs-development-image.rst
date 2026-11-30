ADR-0003: Run typy-lang's development image
===========================================

Status
------

Superseded by ADR-0009

Date
----

2026-11-30

Context
-------

The lexer is tested against CPython 3.15.2, needs a pinned Rust toolchain, and uses
cargo-llvm-cov for coverage, and uv to install the pinned Sphinx that builds the
documents. typy-lang's development
image, ``typy-lang-dev:1.99.1``, holds all of them, with CPython 3.12 to 3.15 built
by uv, and is already built on the development machine. It also holds LLVM, which
the lexer does not need, and is 6.6 GB.

Options considered
------------------

1. **Run typy-lang's image by name, with this project's own volumes.** Nothing to
   build; the toolchain matches typy-lang's exactly.
2. **Copy typy-lang's Dockerfile without LLVM.** Self-contained and smaller; the
   first build takes minutes, and the two images drift apart.

Decision
--------

Option 1. ``.devcontainer/compose.yaml`` runs ``typy-lang-dev:1.99.1`` with
``pull_policy: never``, and gives this project its own named volumes for the cargo
registry and the build output, so builds of the two projects never overwrite each
other.

Consequences
------------

- A machine needs typy-lang's image before ``make dev`` works; a missing image stops
  with its name.
- CI cannot run the gate until the image is published to a registry or this project
  builds its own (OI-01).
- ``rust-toolchain.toml`` pins the same Rust version as the image, so no command
  downloads another toolchain.

Related requirements
--------------------

C-02, A-02.

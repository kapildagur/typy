ADR-0042: Link programs statically with musl by default
=======================================================

Status
------

Accepted

Date
----

2026-12-05

Context
-------

``typy build`` produces a native executable for the host (CLI-01), linked by the C
linker driver with the runtime's archive. A hello world built with ``--release-small``
and linked statically with musl shall be under 100 KB (NFR-13). A program linked
dynamically against glibc runs only where a glibc at least as new as the build
machine's is installed. Some programs need dynamic linking: those that load C
libraries of the system, or that a distribution packages against its own libraries,
and a library build chooses static or dynamic linking in ``typy.toml`` (FFI-04,
CLI-09).

Options considered
------------------

1. **Static with musl by default:** one file that runs on any Linux of its
   architecture, small, with NFR-13 met by the default build; dynamic linking a
   setting of a later release.
2. **Dynamic with glibc by default:** linked as a C program is, with nothing more to
   install, but tied to the glibc of the machine it runs on, and NFR-13 met only by a
   separate build.

Decision
--------

Option 1. On Linux, ``typy build`` links a program statically against musl, through
musl's linker driver, ``musl-gcc``, with the runtime's archive (CLI-42). Linking
dynamically against the host's C library stays a supported mode, planned as a setting
for 0.10 with the libraries of C interoperability (CLI-43); nothing in the runtime or
the code generator assumes a static link.

Consequences
------------

- A built program runs on any x86-64 Linux, without a C library to match.
- musl is needed where TyPy builds: the development image installs it, and so will
  TyPy's install archive.
- The runtime calls only C functions musl and glibc both provide, so the dynamic mode
  of 0.10 links the same archive.
- AddressSanitizer does not support static musl programs, so the memory checks of the
  conformance suite build dynamically against glibc.

Related requirements
--------------------

CLI-01, CLI-42, CLI-43, NFR-13, FFI-04.

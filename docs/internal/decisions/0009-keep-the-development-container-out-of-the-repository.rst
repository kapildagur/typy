ADR-0009: Keep the development container out of the repository
===============================================================

Status
------

Superseded by ADR-0010

Date
----

2026-12-01

Context
-------

ADR-0003 put a ``.devcontainer`` folder in the repository that runs typy-lang's
development image by name. The image is built only in typy-lang, on the machine that
builds it, so the folder works on that machine and on no other: a clone elsewhere
gets a configuration that cannot start. CI already runs without it (ADR-0007).

Options considered
------------------

1. **Keep the folder in the repository.** Works for whoever has the image; misleads
   everyone else.
2. **Keep it out of the repository; ``make`` uses it when a developer has one.** The
   repository holds only what works everywhere, and the container stays a choice of
   each developer.

Decision
--------

Option 2. ``.devcontainer`` is ignored by Git. ``make/common.mk`` runs a task in the
dev service of a local ``.devcontainer/compose.yaml`` when the file exists, and on
the machine itself otherwise; ``HOST=1`` or ``HOST=0`` chooses explicitly. The
container that runs typy-lang's image by name, with this project's own volumes, is
described in CONTRIBUTING for whoever wants it. This supersedes ADR-0003, whose
choice of image still describes that local container.

Consequences
------------

- A fresh clone works on a machine with the tools ``make versions`` lists, with no
  configuration.
- A developer who uses the container recreates ``.devcontainer/compose.yaml`` from
  CONTRIBUTING; ``make`` finds it.
- The versions in ``make/common.mk`` remain the contract between the container, the
  host and CI.

Related requirements
--------------------

C-02.

TyPy engineering documents
==========================

.. list-table::
   :widths: 25 75

   * - Document
     - Index of the engineering documents
   * - Version
     - 0.4
   * - Status
     - Draft
   * - Owner
     - TyPy contributors
   * - Last updated
     - 2026-12-01

These documents describe how TyPy is built and why. They are for the people who
work on TyPy and are not part of the published documentation, which is built from
the folder above this one. Each document builds on the one before it.

.. list-table::
   :header-rows: 1
   :widths: 10 40 15 35

   * - Order
     - Document
     - Status
     - Holds
   * - 1
     - :doc:`requirements/index`
     - Draft
     - What TyPy shall do, release by release
   * - 2
     - :doc:`architecture`
     - Draft
     - The phases, the crates, their rules, and how the requirements are met
   * - 3
     - :doc:`decisions/index`
     - Draft
     - One decision a record, with the options weighed
   * - 4
     - :doc:`design/index`
     - Draft
     - Each crate's modules, types and states, and how each requirement is tested

.. list-table::
   :header-rows: 1
   :widths: 35 25 40

   * - Diagram
     - UML type
     - Used by
   * - ``diagrams/component-crates.puml``
     - Component diagram
     - :doc:`architecture`, section 4.2

.. toctree::
   :hidden:

   requirements/index
   architecture
   decisions/index
   design/index

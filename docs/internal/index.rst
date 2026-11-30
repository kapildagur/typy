TyPy engineering documents
==========================

.. list-table::
   :widths: 25 75

   * - Document
     - Index of the engineering documents
   * - Version
     - 0.2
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
   :widths: 10 50 15 25

   * - Order
     - Document
     - Status
     - Holds
   * - 1
     - :doc:`requirements`
     - Draft
     - What the lexer shall do, release by release
   * - 2
     - :doc:`decisions/index`
     - Draft
     - One decision a record, with the options weighed
   * - 3
     - :doc:`design`
     - Draft
     - Modules, types, the lexer's states, and how each requirement is tested

The documents hold no diagrams yet; the lexer's states are a table in the design.

.. toctree::
   :hidden:

   requirements
   decisions/index
   design

Detailed design
===============

Each crate has one detailed design: its modules, its types, its algorithms, and how
each of its requirements is tested, under the names used in its code.

.. list-table::
   :header-rows: 1
   :widths: 30 15 55

   * - Document
     - Status
     - Crate
   * - :doc:`lexer`
     - Draft
     - ``typy-lexer``: tokens, literal values and normalized names (release 0.2)
   * - :doc:`parser`
     - Draft
     - ``typy-parser``: the syntax tree of CPython's ``ast`` module (release 0.3)

.. toctree::
   :hidden:

   lexer
   parser

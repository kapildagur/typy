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
   * - :doc:`resolve`
     - Draft
     - ``typy-resolve``: CPython's symbol table, and the errors its compiler finds
       after parsing (release 0.4)
   * - :doc:`diagnostics`
     - Draft
     - ``typy-diagnostics``: the codes and the text form of every phase's
       diagnostics (release 0.5)
   * - :doc:`check`
     - Draft
     - ``typy-types``, ``typy-stdlib`` and ``typy-check``: types, the built-ins and
       the type checker (release 0.5)
   * - :doc:`ir`
     - Draft
     - ``typy-ir`` and ``typy-lower``: TyIR, its verifier and text form, and the
       lowering of the typed tree (release 0.5)
   * - :doc:`runtime`
     - Draft
     - ``typy-runtime``: the layout of values, memory, numbers, strings, output and
       exceptions of a compiled program (release 0.5)
   * - :doc:`backend`
     - Draft
     - ``typy-codegen`` and ``typy-build``: LLVM code and the link with the runtime
       (release 0.5)
   * - :doc:`command`
     - Draft
     - ``typy-driver``, ``typy-cli`` and ``typy-conformance``: the phases run for a
       request, the ``typy`` command, and the suite against CPython (release 0.5)

.. toctree::
   :hidden:

   lexer
   parser
   resolve
   diagnostics
   check
   ir
   runtime
   backend
   command

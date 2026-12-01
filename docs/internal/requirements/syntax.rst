4.4 Syntax analysis
===================

.. list-table::
   :header-rows: 1
   :widths: 11 69 10 10

   * - ID
     - Requirement
     - Priority
     - Release
   * - SYN-01
     - TyPy shall accept only source that every oracle version, from the program's floor up, parses without a syntax error, and shall report the first syntax error with CPython's message and line (LR 10).
     - M
     - 0.3
   * - SYN-02
     - Expressions and statements nested deeper than CPython's parser accepts shall be refused with CPython's message, and the compiler shall handle every depth up to that limit without exhausting its stack.
     - M
     - 0.3
   * - SYN-03
     - The syntax tree of a source shall hold what CPython's ``ast.parse`` gives for it: the same nodes, fields, values and positions.
     - M
     - 0.3

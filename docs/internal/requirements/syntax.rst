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
     - TyPy shall accept only source that every oracle version, from the program's floor up, parses without a syntax error, and shall stop at the first syntax error, reporting it with CPython's message, class and place (LR 10, ADR-0026, ADR-0028).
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
   * - SYN-04
     - Of several errors in a source, the parser shall report the one CPython reports: the lexer's first error, unless the parser fails before it and CPython keeps the parser's error, as for a lexical error inside an f-string or a bracket left open on a line no earlier than the parser's error; else an error found while building a literal's value or raised by one of CPython's ``invalid_`` rules; else ``invalid syntax`` at the furthest token CPython's first pass reaches (ADR-0028).
     - M
     - 0.3
   * - SYN-05
     - After a syntax error, the parser shall go on and report the errors after it, so an editor or a tool sees every error of a source at once.
     - C
     - 1.0
   * - SYN-06
     - Type comments shall be parsed where ``ast.parse(..., type_comments=True)`` parses them, as the ``type_comment`` of an assignment, a ``for`` or ``with`` statement, a function and its arguments, and the ``type: ignore`` comments of the module (PEP 484).
     - S
     - 0.3

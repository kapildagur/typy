4.1 The language
================

.. list-table::
   :header-rows: 1
   :widths: 11 69 10 10

   * - ID
     - Requirement
     - Priority
     - Release
   * - STD-01
     - TyPy shall accept every typeable Python program and compile it with the meaning CPython gives it (ADR-0012).
     - M
     - 1.0
   * - STD-02
     - TyPy shall refuse every other program with a diagnostic that names the rule it breaks, and shall never compile a program with a meaning other than CPython's.
     - M
     - 1.0
   * - STD-03
     - TyPy shall add no names, types, decorators or syntax of its own, so a program TyPy accepts runs under CPython with the same output and exit status.
     - M
     - 1.0
   * - STD-04
     - TyPy shall accept a program only where every supported CPython version from the program's floor up gives it the same meaning, and the first minor release of TyPy after a CPython version's final release shall support that version (ADR-0013).
     - M
     - 1.0
   * - STD-05
     - An accepted program shall run alike under TyPy and under the oracle, for every input on which the oracle finishes without an uncaught exception (LR 9.1).
     - M
     - 0.5
   * - STD-06
     - STD-05 shall cover only behaviour the Language Reference or the library documentation defines. It shall not cover ``id()`` values, ``hash()`` values, set iteration order, memory addresses in default ``repr()`` output, or the recursion limit (LR 3.1).
     - M
     - 0.5
   * - STD-07
     - When the oracle ends with an uncaught exception, the program TyPy builds shall end with the same exception type on the last line of standard error, with the same message where every oracle version words it alike and otherwise with the wording of the newest, and exit status 1 (LR 4.3).
     - M
     - 0.5
   * - STD-08
     - A program shall run its module-level statements in order, as ``python file.py`` does, with ``__name__`` equal to ``"__main__"`` in the main module (LR 9.1).
     - M
     - 0.5
   * - STD-09
     - The first minor release of TyPy after a CPython version's end of life shall stop accepting that version as a floor.
     - S
     - 1.0

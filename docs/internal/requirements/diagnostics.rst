4.17 Diagnostics
================

The lexical diagnostics are DIA-01 to DIA-03 and DIA-13 (section 4.3.10). The
requirements below hold for every phase.

.. list-table::
   :header-rows: 1
   :widths: 11 69 10 10

   * - ID
     - Requirement
     - Priority
     - Release
   * - DIA-04
     - Every diagnostic shall have a stable code, a ``file:line:column`` location with columns counted in code points, and one sentence that says what is wrong.
     - M
     - 0.5
   * - DIA-05
     - A diagnostic shall show a corrected line under ``help:`` when the fix is certain.
     - S
     - 0.5
   * - DIA-06
     - A diagnostic that refuses valid Python shall carry the code of the TyPy rule the program falls outside, one code for each rule (ADR-0040).
     - M
     - 0.5
   * - DIA-07
     - One root cause shall give one error, and errors that follow from it shall be suppressed.
     - M
     - 0.5
   * - DIA-08
     - ``--error-format=json`` shall write the same diagnostics as JSON, one object per line.
     - S
     - 0.7
   * - DIA-09
     - A code shall never be reused, and a retired code shall stay reserved.
     - M
     - 0.5
   * - DIA-10
     - Warnings shall not fail a build unless ``--deny-warnings``, or ``-D`` for their code, is given (CLI-27).
     - M
     - 0.7
   * - DIA-11
     - Where CPython gives a ``SyntaxWarning`` while compiling a program TyPy accepts, such as for an invalid escape sequence or an assertion that is always true, TyPy shall give a warning with CPython's message.
     - S
     - 0.7
   * - DIA-12
     - A program shall be refused for a feature that a later release plans with one diagnostic code, the same for every such feature, whose message names the feature and the release that plans it.
     - M
     - 0.5

Diagnostic codes are grouped by area: ``E01xx`` lexical, ``E02xx`` declarations,
``E03xx`` expressions and statements, ``E04xx`` types, ``E05xx`` exceptions and control
flow, ``E06xx`` memory, ``E07xx`` C interoperability, ``E08xx`` modules, ``E9xxx``
internal errors, and ``Wxxxx`` warnings in the same ranges.

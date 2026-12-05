Detailed design of the diagnostics
==================================

.. list-table::
   :widths: 25 75

   * - Document
     - Detailed design of the diagnostics
   * - Version
     - 0.4
   * - Status
     - Draft
   * - Owner
     - TyPy contributors
   * - Last updated
     - 2026-12-05

1. Purpose and scope
--------------------

This document describes the crate ``typy-diagnostics``, which every phase of the
compiler uses to report what is wrong with a program, in release 0.5: the codes of
DIA-04, DIA-06, DIA-07, DIA-09 and DIA-12, the help of DIA-05, and the text form a
terminal shows, under :doc:`ADR-0040 <../decisions/0040-give-each-rule-one-diagnostic-code>`.
The JSON form of DIA-08, warnings that a flag allows or denies (DIA-10) and
``typy explain`` (CLI-10) are planned for 0.7, and colour (CLI-26) for 0.11; the
types here leave room for them.

The lexer, the parser and the resolver keep their own error types, which follow
CPython's (ADR-0033). The driver turns each into a ``Diagnostic`` with the code of its
CPython class, so ``typy-diagnostics`` depends on no other crate of TyPy and every
crate may depend on it (architecture, section 4.3).

2. Package layout
-----------------

.. list-table::
   :header-rows: 1
   :widths: 30 70

   * - Path
     - Holds
   * - ``src/code.rs``, ``src/code/``
     - ``Code`` and ``Family``, and ``registry``, the table of every code with its
       one-line summary
   * - ``src/diagnostic.rs``
     - ``Diagnostic``, ``Severity``, ``Label`` and ``Help``
   * - ``src/render.rs``, ``src/render/``
     - The text form: the header, the location, the source lines with their
       underlines, and the help
   * - ``src/lib.rs``
     - The public API of section 3
   * - ``tests/codes.txt``
     - Every code ever given, one a line, which the registry must keep (DIA-09)

3. Public API
-------------

.. list-table::
   :header-rows: 1
   :widths: 30 70

   * - Name
     - What it is
   * - ``Code``
     - A stable code, written ``TY`` and four digits, such as ``TY2003``, with its
       ``family()`` and ``summary()``; ``Code::all()`` gives every code of the
       registry
   * - ``Family``
     - What a code's first digit says: ``CPython``, ``Names``, ``Types``,
       ``Planned`` or ``Internal``; non-exhaustive
   * - ``Severity``
     - ``Error`` or ``Warning``; non-exhaustive
   * - ``Diagnostic``
     - A code, a severity, a message of one sentence, the bytes of the source it
       points at, what those bytes show, further ``Label`` values, and an optional
       ``Help``
   * - ``Label``
     - Another span with a short message, such as the first assignment that fixed a
       variable's type
   * - ``Help``
     - A sentence, and, when the fix is certain, the span to replace and its
       replacement, from which the corrected line is written (DIA-05)
   * - ``render(diagnostic, path, text)``
     - The diagnostic as text, for the file at ``path`` whose source is ``text``

A ``Diagnostic`` is built with ``Diagnostic::error(code, message, span)`` and the
methods ``with_span_label``, ``with_label`` and ``with_help``, so a phase writes one
expression per error. A span is a ``Range<u32>`` of byte offsets, the form of the
lexer's ``Span``, so this crate needs no other crate's type.
Diagnostics are values: a phase returns them, sorted by their span's start, then their
code, so the output of a run is the same on every machine (NFR-11).

4. Codes
--------

A code is ``TY`` and four digits. The first digit is the family, which tells a reader
where the diagnostic comes from:

.. list-table::
   :header-rows: 1
   :widths: 15 85

   * - Family
     - Diagnostics
   * - ``TY0``
     - CPython's errors and warnings, with CPython's class and message: one code for
       each class, such as ``TY0001`` for a ``SyntaxError``, ``TY0002`` for an
       ``IndentationError`` and ``TY0101`` for a ``SyntaxWarning``
   * - ``TY1``
     - TyPy's rules on files, names and modules, such as ``TY1001``, a source whose
       name does not end with ``.py`` (SRC-05), ``TY1002``, a source that cannot be
       read (SRC-06), and ``TY1003``, an output that cannot be written (CLI-45)
   * - ``TY2``
     - TyPy's rules on types: one code for each rule the checker applies, such as
       ``TY2003``, a parameter without an annotation (TYP-03)
   * - ``TY7``
     - ``TY7000``, the one code of every feature a later release plans (DIA-12)
   * - ``TY8``
     - Problems of TyPy's installation, whose message says what to install or to set
       (CLI-44, ADR-0045): ``TY8001``, a TyPy home that cannot be found or holds no
       runtime archive, and ``TY8002``, a linker driver that does not start
   * - ``TY9``
     - ``TY9000``, an internal error of the compiler, whose message asks to report it
       (NFR-12)

A rule's code is the rule's ID (DIA-06): one code for each rule, so a reader who meets
a code meets the rule, and the public reference lists each code with the rule it
stands for. The requirement IDs behind the rules stay in the engineering documents.

The registry holds each code once, in order, with its summary. A code stays in the
registry once given, also when no phase gives it any more, so it is never given a
second meaning (DIA-09). ``tests/codes.txt`` lists every code ever given with its
summary: a test fails when the registry drops one or changes what one stands for.

5. Text form
------------

.. code-block:: text

   error[TY2005]: 'total' is an int here, and is assigned a str
    --> sum.py:4:17
     |
   2 |     total = 0
     |     ----- its type is fixed here
   3 |     for index in range(count):
   4 |         total = "none"
     |                 ^^^^^^ a str
     |
     = help: TyPy fixes a variable's type at its first assignment

The header is the severity, the code and the message. The location is the path, the
line and the column, the column counted in code points from 1 (DIA-04). Each line a
span starts on is shown once, numbered, with the diagnostic's own span underlined by
``^`` and each label's by ``-``, each with what it shows; a single line between two
shown lines is shown too, and a longer gap is written ``...``. A span over several
lines is underlined to the end of its first. A help with a replacement within one line
shows the line as it reads once the fix is made, under ``help:`` (DIA-05). A tab in a
shown line is written as four spaces, and the underline counts it so, which keeps the
underline under its text. A span outside the source, or inside a character, is moved
to the nearest character before it, so a phase's mistake is shown rather than lost.

A diagnostic about no place in the source, made by ``Diagnostic::error_without_place``,
is its header and its help alone. Such a diagnostic is about a file that cannot be
read or written, or about TyPy's installation, and its message names the file or the
tool:

.. code-block:: text

   error[TY8002]: the linker driver musl-gcc did not start: No such file or directory
   (os error 2); install musl's tools, such as Debian's musl-tools

6. One error for one cause
--------------------------

A phase reports the cause, not what follows from it (DIA-07). The checker gives an
expression whose type it could not find the type ``Error``, and reports nothing about
an expression one of whose parts has that type; a variable whose assignment was
refused keeps the type of its first assignment, so later uses are checked against it
and not reported again. A read of a variable that may be unassigned is reported once
for each variable in each function. Each of these is a rule of the phase's design;
this crate gives the codes and the form.

7. Verification
---------------

.. list-table::
   :header-rows: 1
   :widths: 20 35 45

   * - Level
     - Where
     - What it proves
   * - Unit
     - ``src/**/tests.rs``
     - Each code's text form and family; the rendering of one span, of labels on
       other lines, of a span over several lines, of tabs and of characters outside
       ASCII, whose columns count code points; the corrected line of a help
   * - Registry
     - ``tests/codes.rs``
     - Every code of ``tests/codes.txt`` is in the registry with the same summary, no
       code is given twice, and a retired code is never given (DIA-09)

The crate is covered to 100 percent of its lines, functions, regions and branches, as
the lexer and the resolver are.

8. Risks
--------

.. list-table::
   :header-rows: 1
   :widths: 40 60

   * - Risk
     - Answer
   * - A code is reused for a new meaning
     - The registry test against ``tests/codes.txt`` fails, so a code's meaning is
       changed only by retiring it and giving a new one.
   * - A message of CPython's errors changes in a new CPython
     - The code stands for CPython's class, not its words, so the code stays and the
       oracle tests show the new message.

Report errors and warnings
==========================

Each lexical error and warning is a ``Diagnostic``. Its kind gives CPython's
message, and the class CPython raises: ``SyntaxError``, ``IndentationError``,
``TabError``, or ``SyntaxWarning`` for a warning. Its span starts where CPython
places the caret, so ``LineIndex`` gives the line and the column CPython's
``SyntaxError`` reports; add 1 to the column, as CPython counts columns from 1.

.. literalinclude:: /../crates/typy-lexer/examples/diagnostics.rs
   :language: rust

It prints:

.. literalinclude:: /../crates/typy-lexer/examples/diagnostics.out
   :language: text

``Tokens::has_errors`` is true when CPython would refuse the source. A warning,
such as a number followed at once by a keyword, does not refuse it.

Order of diagnostics
--------------------

CPython stops at its first error; the lexer goes on to the end. The diagnostics
come in the order they were found, so the first one is the error CPython reports.

What the lexer does after an error
----------------------------------

.. list-table::
   :header-rows: 1
   :widths: 45 55

   * - Error
     - The tokens that follow
   * - A character that starts no token, such as ``$``
     - An ``Unknown`` token for the character, then the next token
   * - A malformed number, such as ``0b12``
     - One ``Number`` token for the whole literal
   * - An unterminated string
     - The string ends before its newline
   * - A missing ``}`` before an f-string's closing quote
     - The quote ends the f-string
   * - A bracket that closes nothing, or the wrong bracket
     - The bracket is a token, and lexing goes on
   * - Bad indentation
     - The blocks the line closes are closed, and lexing goes on
   * - A bracket still open at the end
     - The line ends and the blocks close, then ``EndOfFile``

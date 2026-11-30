API reference
=============

The public API of ``typy-lexer`` is exactly the names its crate root exports;
everything else is internal and may change in any release. Versions follow
semantic versioning: before 1.0 a minor release may change the API, and the
:doc:`changelog </changelog>` says what to use instead. A replaced name keeps
working for one minor release, marked deprecated with its replacement.

The reference for every type, method and constant is generated from the code:

- `typy_lexer API reference <../api/typy_lexer/index.html>`_

.. list-table::
   :header-rows: 1
   :widths: 35 65

   * - Name
     - Use
   * - ``Source``, ``SourceError``, ``MAX_SOURCE_LENGTH``
     - Check text before lexing it
   * - ``tokenize``, ``Tokens``, ``Lexer``
     - Read all tokens, or one at a time
   * - ``Token``, ``TokenKind``, ``Span``
     - A token, its kind and its bytes
   * - ``LineIndex``, ``Position``
     - The line and column of an offset
   * - ``Keyword``, ``SoftKeyword``
     - Keywords, and the names that are keywords in some places
   * - ``NumberKind``, ``StringPrefix``, ``Quotes``, ``InterpolatedKind``
     - What a literal is
   * - ``Operator``, ``OperatorGroup``
     - Operators and delimiters, and their groups
   * - ``CommentKind``
     - Plain comments, type comments and type ignores
   * - ``Diagnostic``, ``DiagnosticKind``, ``DiagnosticClass``, ``Severity``,
       ``LiteralForm``
     - Errors and warnings

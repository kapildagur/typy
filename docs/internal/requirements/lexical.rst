4.3 Lexical analysis
====================

4.3.1 Source text
-----------------

.. list-table::
   :header-rows: 1
   :widths: 11 69 10 10

   * - ID
     - Requirement
     - Priority
     - Release
   * - SRC-01
     - The lexer shall accept text of up to 16 MiB and refuse longer text, naming its length and the limit.
     - M
     - 0.1
   * - SRC-02
     - Text that holds a NUL character shall be refused with CPython's message, "source code cannot contain null bytes", and the offset of the NUL.
     - M
     - 0.1
   * - SRC-03
     - A byte-order mark at the start of the text shall be skipped, as CPython skips it in a UTF-8 file (LR 2.1.4).
     - M
     - 0.1
   * - SRC-04
     - LF, CR LF and a lone CR shall each end a physical line, and text that does not end with a newline shall end with an implicit one of zero width (LR 2.1.2).
     - M
     - 0.1
   * - SRC-05
     - A source file shall have the ``.py`` extension and be read as UTF-8 (LR 2.1.4).
     - M
     - 0.5
   * - SRC-06
     - A source file that cannot be read shall be reported with ``TY1002``, naming its path and the system's reason.
     - M
     - 0.5

4.3.2 Token stream
------------------

.. list-table::
   :header-rows: 1
   :widths: 11 69 10 10

   * - ID
     - Requirement
     - Priority
     - Release
   * - TOK-01
     - For every source CPython 3.15 parses, the token types and byte spans shall equal those of CPython 3.15's ``tokenize``, except for the two differences ADR-0002 states.
     - M
     - 0.1
   * - TOK-02
     - Every byte of the source after a byte-order mark shall belong to exactly one token, except the spaces, tabs and form feeds between tokens and backslash line joins.
     - M
     - 0.1
   * - TOK-03
     - The lexer shall give tokens one at a time on demand, and all at once together with the diagnostics.
     - S
     - 0.1
   * - TOK-04
     - A byte offset shall convert to the line, and the column in characters, that ``tokenize`` reports.
     - M
     - 0.1

4.3.3 Line structure
--------------------

.. list-table::
   :header-rows: 1
   :widths: 11 69 10 10

   * - ID
     - Requirement
     - Priority
     - Release
   * - LAY-01
     - A newline shall end a logical line, except inside brackets and on a line that holds only whitespace and a comment, where it shall be a non-logical newline (LR 2.1.1, 2.1.7).
     - M
     - 0.1
   * - LAY-02
     - Indentation shall open and close blocks by CPython's rules, a tab advancing to the next multiple of 8, with a ``TabError`` where the meaning depends on the worth of a tab and an ``IndentationError`` for a dedent to an unknown column (LR 2.1.8).
     - M
     - 0.1
   * - LAY-03
     - A backslash before a newline shall join two lines, and brackets shall join lines implicitly; a backslash before anything else, and one at the end of the input, shall be reported as CPython reports them (LR 2.1.5, 2.1.6).
     - M
     - 0.1
   * - LAY-04
     - More than 200 open brackets and more than 99 levels of indentation shall be refused with CPython's messages.
     - M
     - 0.1

4.3.4 Names
-----------

.. list-table::
   :header-rows: 1
   :widths: 11 69 10 10

   * - ID
     - Requirement
     - Priority
     - Release
   * - NAM-01
     - A name shall start and continue with exactly the characters CPython 3.15 allows, Unicode 17.0.0, and a character CPython refuses shall be reported with CPython's message (LR 2.3.4).
     - M
     - 0.1
   * - NAM-02
     - The 35 keywords of LR 2.3.1 shall be keyword tokens.
     - M
     - 0.1
   * - NAM-03
     - The soft keywords ``match``, ``case``, ``_``, ``type`` and ``lazy`` shall be name tokens, as in CPython, and the API shall say whether a name is a soft keyword (LR 2.3.2).
     - M
     - 0.1
   * - NAM-04
     - A name shall be normalized to NFKC, so two spellings of one name compare equal (LR 2.3.4). Planned for 0.2.
     - S
     - 0.2

4.3.5 Numeric literals
----------------------

.. list-table::
   :header-rows: 1
   :widths: 11 69 10 10

   * - ID
     - Requirement
     - Priority
     - Release
   * - NUM-01
     - Integer, floating-point and imaginary literals shall be read in every form of LR 2.6, underscores included.
     - M
     - 0.1
   * - NUM-02
     - A malformed literal shall be one token with CPython's error, and a literal followed at once by a keyword, as in ``1if``, shall give CPython's ``SyntaxWarning``.
     - M
     - 0.1
   * - NUM-03
     - The lexer shall give the value of a numeric literal: an integer of any size in the layout of ADR-0021, a float rounded as CPython rounds it, or an imaginary number (LR 2.6, ADR-0024).
     - M
     - 0.2
   * - NUM-04
     - A decimal integer literal of more than 4300 digits shall be refused with CPython's message, which names the limit and the number of digits, as CPython refuses it before the program runs (ADR-0021).
     - M
     - 0.2

4.3.6 String literals
---------------------

.. list-table::
   :header-rows: 1
   :widths: 11 69 10 10

   * - ID
     - Requirement
     - Priority
     - Release
   * - STR-01
     - A string or bytes literal shall be one token that keeps its prefix, any of ``b``, ``r``, ``u``, ``f`` and ``t`` at most once in any case, and its single or triple quotes (LR 2.5).
     - M
     - 0.1
   * - STR-02
     - Incompatible prefixes and unterminated literals shall be reported with CPython's messages, including the line where the literal ended.
     - M
     - 0.1
   * - STR-03
     - The lexer shall decode the escape sequences of string and bytes literals and of the literal text of f-strings and t-strings, ``\N{...}`` taking every name and alias of Unicode 17.0.0 that CPython 3.15 takes, and shall report an invalid escape with CPython's ``SyntaxWarning`` at the escape (LR 2.5.4, ADR-0024, ADR-0025).
     - M
     - 0.2
   * - STR-04
     - Adjacent string literals shall be joined into one string, and adjacent bytes literals into one bytes object, and a string literal beside a bytes literal shall be refused with CPython's message (LR 6.2.3.2).
     - M
     - 0.3
   * - STR-05
     - A ``\u`` or ``\U`` escape of a surrogate code point, U+D800 to U+DFFF, in a ``str`` literal shall give that code point, as CPython keeps it, and two such escapes shall stay two code points, a high surrogate before a low one included (LR 2.5.4, ADR-0022).
     - S
     - 0.2
   * - STR-06
     - A truncated ``\x``, ``\u`` or ``\U`` escape, an escape of a code point past U+10FFFF, a ``\N`` without a name in braces, an unknown ``\N{...}`` name, and a non-ASCII character in a bytes literal shall be refused with CPython's message, at the literal (ADR-0024).
     - M
     - 0.2

4.3.7 f-strings and t-strings
-----------------------------

.. list-table::
   :header-rows: 1
   :widths: 11 69 10 10

   * - ID
     - Requirement
     - Priority
     - Release
   * - FTS-01
     - An f-string or t-string shall give a start token, middle tokens for its literal text and the tokens of each replacement field, its conversion and its format specification, and an end token (LR 2.5.7, 2.5.8, PEP 701, PEP 750).
     - M
     - 0.1
   * - FTS-02
     - The errors of f-strings and t-strings shall be reported with CPython's messages: a single ``}``, a missing ``}``, an unmatched bracket, fields nested too deeply, a newline in a single-quoted format specification and unterminated strings.
     - M
     - 0.1
   * - FTS-03
     - A backslash before a brace in an f-string or t-string that is not raw shall give CPython's ``SyntaxWarning``.
     - M
     - 0.1
   * - FTS-04
     - An f-string shall evaluate to CPython's text, with its conversions, its format specifications and the ``=`` of a self-documenting field (LR 2.5.7).
     - M
     - 0.6

4.3.8 Operators and delimiters
------------------------------

.. list-table::
   :header-rows: 1
   :widths: 11 69 10 10

   * - ID
     - Requirement
     - Priority
     - Release
   * - OPR-01
     - The 48 operators and delimiters of LR 2.7 shall be read by the longest match, each in the group the reference puts it in.
     - M
     - 0.1

4.3.9 Comments
--------------

.. list-table::
   :header-rows: 1
   :widths: 11 69 10 10

   * - ID
     - Requirement
     - Priority
     - Release
   * - CMT-01
     - A comment shall be a token from ``#`` to the end of its physical line (LR 2.1.3).
     - M
     - 0.1
   * - CMT-02
     - A comment shall be classified as a type comment, a type ignore or a plain comment exactly as CPython's tokenizer does with type comments enabled, and the API shall give the text CPython's token holds (ADR-0005).
     - M
     - 0.1

4.3.10 Diagnostics
------------------

.. list-table::
   :header-rows: 1
   :widths: 11 69 10 10

   * - ID
     - Requirement
     - Priority
     - Release
   * - DIA-01
     - Each lexical error and warning shall carry CPython 3.15's message, exception class and line.
     - M
     - 0.1
   * - DIA-02
     - Lexing shall go on after an error to the end of the input, each malformed construct giving one token and one diagnostic.
     - M
     - 0.1
   * - DIA-03
     - Diagnostics shall be given in the order they are found, errors in literal values after the others (DIA-14), so the first is the one CPython reports, as CPython stops at its first.
     - M
     - 0.1
   * - DIA-13
     - Each lexical error and warning shall start at the line CPython's ``SyntaxError`` gives as ``lineno`` and, where it gives one, the column it gives as ``offset``, and shall end at its ``end_lineno`` and ``end_offset`` where CPython gives an end after the start; a warning, which carries no place, shall take the place CPython gives it raised as an error, except that a warning about an invalid escape shall span its escape, since CPython's column for it can fall outside the literal.
     - M
     - 0.2
   * - DIA-14
     - An error in a literal's value, such as a decimal integer of more than 4300 digits or a truncated ``\x`` escape, shall follow every other lexical error, as CPython reports the errors of its tokenizer before those it finds while it builds values.
     - M
     - 0.2

Software requirements specification
===================================

.. list-table::
   :widths: 25 75

   * - Document
     - Software requirements specification
   * - Version
     - 0.2
   * - Status
     - Draft
   * - Owner
     - TyPy contributors
   * - Last updated
     - 2026-12-01


1. Purpose and scope
--------------------

This document states what the TyPy lexer, the Rust crate ``typy-lexer``, shall do in
its first release, 0.1.0. It is the first of TyPy's engineering documents: the
:doc:`decision records <decisions/index>` and the :doc:`detailed design <design>`
build on it.

The lexer turns Python 3.15 source text into the tokens CPython 3.15's tokenizer
produces, and reports each lexical error with the message and the exception class
CPython gives. Type annotations add no tokens of their own, so typed Python is
ordinary Python to the lexer; the one exception is that it tells type comments
apart from other comments. Parsing, type checking and decoding the values of
literals are later stages.

2. Definitions and references
-----------------------------

.. list-table::
   :header-rows: 1

   * - Term
     - Meaning
   * - CPython
     - The reference implementation of Python, release 3.15.2
   * - LR x.y
     - Section x.y of The Python Language Reference for Python 3.15, chapter 2, "Lexical analysis"
   * - Oracle
     - CPython 3.15.2 run on the same input: its ``tokenize`` module for tokens, its compiler for errors, and ``ast.parse(..., type_comments=True)`` for type comments
   * - Token stream
     - The tokens of a source in order, comments and non-logical newlines included, as ``tokenize`` gives them
   * - Logical line, physical line
     - As LR 2.1.1 and 2.1.2 define them
   * - f-string, t-string
     - A formatted string literal (PEP 701) and a template string literal (PEP 750)
   * - Type comment
     - A comment that starts ``# type:``, which annotates the line it ends (PEP 484)
   * - Diagnostic
     - A lexical error or warning, with the bytes it is about


References:

- The Python Language Reference 3.15, chapter 2, "Lexical analysis".
- CPython 3.15.2 sources: ``Parser/lexer/lexer.c``, ``Parser/lexer/state.h``,
  ``Python/Python-tokenize.c``, ``Parser/pegen_errors.c`` and ``Grammar/Tokens``.
- PEP 484 (type comments), PEP 701 (f-strings), PEP 750 (t-strings) and PEP 810
  (``lazy`` imports).
- typeshed's stubs ``stdlib/token.pyi`` and ``stdlib/tokenize.pyi``, which list the
  token types of each Python version.

3. Users, environment, constraints and assumptions
--------------------------------------------------

The users are TyPy's parser, which is planned, and any tool that reads Python
source: a formatter, a linter or an editor. The lexer is a Rust library with no
input or output of its own; the caller reads the file.

.. list-table::
   :header-rows: 1

   * - ID
     - Constraint
   * - C-01
     - The crate is written in Rust 1.99.1, edition 2024, without ``unsafe`` code.
   * - C-02
     - Tasks run with the pinned tools of ``make/common.mk``: in the development image this repository defines (ADR-0010), on a developer's machine, or on CI's runner (ADR-0007).


.. list-table::
   :header-rows: 1

   * - ID
     - Assumption
   * - A-01
     - The caller decodes a source file as UTF-8 and passes the text.
   * - A-02
     - CPython 3.15.2 is available wherever the oracle tests run, as ``python3.15`` or named by ``PYTHON``.


4. Functional requirements
--------------------------

Each requirement has a MoSCoW priority (M, S or C) and the release that first
meets it.

4.1 Source text
~~~~~~~~~~~~~~~

.. list-table::
   :header-rows: 1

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


4.2 Token stream
~~~~~~~~~~~~~~~~

.. list-table::
   :header-rows: 1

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


4.3 Line structure
~~~~~~~~~~~~~~~~~~

.. list-table::
   :header-rows: 1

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


4.4 Names
~~~~~~~~~

.. list-table::
   :header-rows: 1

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


4.5 Numeric literals
~~~~~~~~~~~~~~~~~~~~

.. list-table::
   :header-rows: 1

   * - ID
     - Requirement
     - Priority
     - Release
   * - NUM-01
     - Integer, floating-point and imaginary literals shall be read in every form of LR 2.4.5 to 2.4.7, underscores included.
     - M
     - 0.1
   * - NUM-02
     - A malformed literal shall be one token with CPython's error, and a literal followed at once by a keyword, as in ``1if``, shall give CPython's ``SyntaxWarning``.
     - M
     - 0.1
   * - NUM-03
     - The lexer shall give the value of a numeric literal. Planned for 0.2.
     - S
     - 0.2


4.6 String literals
~~~~~~~~~~~~~~~~~~~

.. list-table::
   :header-rows: 1

   * - ID
     - Requirement
     - Priority
     - Release
   * - STR-01
     - A string or bytes literal shall be one token that keeps its prefix, any of ``b``, ``r``, ``u``, ``f`` and ``t`` at most once in any case, and its single or triple quotes (LR 2.4.1).
     - M
     - 0.1
   * - STR-02
     - Incompatible prefixes and unterminated literals shall be reported with CPython's messages, including the line where the literal ended.
     - M
     - 0.1
   * - STR-03
     - The lexer shall decode escape sequences and report invalid ones with CPython's warnings. Planned for 0.2.
     - S
     - 0.2


4.7 f-strings and t-strings
~~~~~~~~~~~~~~~~~~~~~~~~~~~

.. list-table::
   :header-rows: 1

   * - ID
     - Requirement
     - Priority
     - Release
   * - FTS-01
     - An f-string or t-string shall give a start token, middle tokens for its literal text and the tokens of each replacement field, its conversion and its format specification, and an end token (LR 2.4.3, PEP 701, PEP 750).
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


4.8 Operators and delimiters
~~~~~~~~~~~~~~~~~~~~~~~~~~~~

.. list-table::
   :header-rows: 1

   * - ID
     - Requirement
     - Priority
     - Release
   * - OPR-01
     - The 48 operators and delimiters of LR 2.5 and 2.6 shall be read by the longest match, each in the group the reference puts it in.
     - M
     - 0.1


4.9 Comments
~~~~~~~~~~~~

.. list-table::
   :header-rows: 1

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


4.10 Diagnostics
~~~~~~~~~~~~~~~~

.. list-table::
   :header-rows: 1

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
     - Diagnostics shall be given in the order they are found, so the first is the one CPython reports, as CPython stops at its first.
     - M
     - 0.1


5. Non-functional requirements
------------------------------

.. list-table::
   :header-rows: 1

   * - ID
     - Requirement
     - Verified by
     - Priority
     - Release
   * - NFR-01
     - Built in release mode, the lexer shall read at least 40 MiB of source a second on the development machine, an Intel Core i5-10310U.
     - ``make bench``
     - M
     - 0.1
   * - NFR-02
     - No input shall make the lexer panic or exhaust its stack.
     - Property tests over 8,000 generated inputs a run, and brackets and f-strings nested 100,000 deep
     - M
     - 0.1
   * - NFR-03
     - The memory one source claims shall be bounded by its length: 16 MiB of text, 200 brackets, 99 indentation levels and 149 nested f-strings or t-strings.
     - Unit tests of each limit
     - M
     - 0.1
   * - NFR-04
     - Every test together shall cover every line, function, code region and branch.
     - ``make coverage``
     - M
     - 0.1
   * - NFR-05
     - The crate shall have no runtime dependencies and no ``unsafe`` code.
     - ``Cargo.toml`` and the ``unsafe_code = "forbid"`` lint
     - S
     - 0.1
   * - NFR-06
     - A fuzz target shall run the lexer on mutated inputs in CI. Planned for 0.2.
     - ``make fuzz``
     - S
     - 0.2
   * - NFR-07
     - No Rust or Python module shall have more than 400 lines, no test module more than 800, and no folder more than 20 modules, except the generated files ``make/layout.toml`` lists with their reasons.
     - ``make layout-check``, in the commit gate and CI
     - M
     - 0.1


6. Out of scope
---------------

- Encoding declarations and encodings other than UTF-8: the caller decodes the file
  (A-01).
- Python versions other than 3.15 (ADR-0006).
- Interactive input, and ``from __future__ import barry_as_FLUFL``, under which ``<>``
  is one operator.
- The error codes inside ``# type: ignore[...]`` and mypy's ``# mypy:`` comments, which
  are conventions of type checkers rather than of Python (ADR-0005).
- Parsing and type checking.

7. Open and resolved issues
---------------------------

.. list-table::
   :header-rows: 1

   * - ID
     - Open issue
   * - OI-02
     - The columns of diagnostics follow no oracle yet; the tests compare the message, the class and the line with CPython's.


.. list-table::
   :header-rows: 1

   * - ID
     - Resolved issue
     - Answer
   * - OI-01
     - Does CI need the development image?
     - No: CI installs the pinned tools on its runner and runs the same ``make`` tasks (ADR-0007).
   * - OI-03
     - Which Python versions does the lexer follow?
     - Python 3.15 alone (ADR-0006).
   * - OI-04
     - Does TyPy write its own lexer or reuse Ruff's?
     - Its own, following CPython's tokenizer (ADR-0001).
   * - OI-05
     - Does the lexer read type comments?
     - It classifies them as CPython's tokenizer does; type checkers read what they hold (ADR-0005).

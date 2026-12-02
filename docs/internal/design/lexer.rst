Detailed design of the lexer
============================

.. list-table::
   :widths: 25 75

   * - Document
     - Detailed design of the lexer
   * - Version
     - 0.11
   * - Status
     - Draft
   * - Owner
     - TyPy contributors
   * - Last updated
     - 2026-12-02

1. Purpose and scope
--------------------

This document describes how the crate ``typy-lexer`` meets the
:doc:`requirements <../requirements/index>` under the
:doc:`decisions <../decisions/index>`: its modules, its types, the states of the lexer,
what it does after each error, and how each requirement is tested. The names here are
the names in the code.

2. Package layout
-----------------

The crate has one module for each section of chapter 2 of the Language Reference,
so a rule is found where the reference puts it, and a shared kernel of source text,
tokens and diagnostics. A module with children is ``name.rs`` and a ``name/``
folder; its unit tests are in ``name/tests.rs``.

.. list-table::
   :header-rows: 1
   :widths: 20 50 30

   * - Module
     - Owns
     - LR section
   * - ``source``
     - ``Source``, ``SourceError``, ``Span``, ``LineIndex``, ``Position``, and the
       internal ``Cursor``
     - 2.1.2, 2.1.4
   * - ``token``
     - ``Token`` and ``TokenKind``
     - 2
   * - ``diagnostics``
     - ``Diagnostic``, ``DiagnosticKind``, ``DiagnosticClass``, ``Severity``,
       ``Decoded``, and the values a message names: ``LiteralForm``,
       ``EscapeProblem`` and ``InterpolatedKind``
     - 2
   * - ``layout``
     - Indentation, brackets and line joins
     - 2.1
   * - ``comments``
     - ``CommentKind`` and type comments
     - 2.1.3, PEP 484
   * - ``names``
     - ``Keyword``, ``SoftKeyword``, ``normalize_name``, and the generated
       ``unicode_tables`` and ``normalization_tables``
     - 2.3
   * - ``numbers``
     - ``NumberKind``, and the values of section 8: ``Number``, ``Integer`` and
       ``decode_number``
     - 2.6
   * - ``strings``
     - ``StringPrefix`` and ``Quotes``, and the values of section 8: ``Text``,
       ``StringValue``, the escapes, the generated ``character_names``,
       ``decode_string``, ``decode_interpolated_text``, and ``interpolated_pieces``,
       which splits literal text as CPython's tokenizer does
     - 2.5
   * - ``interpolation``
     - The state of one f-string or t-string
     - 2.5.7, 2.5.8
   * - ``operators``
     - ``Operator`` and ``OperatorGroup``
     - 2.7
   * - ``lexer``
     - ``Lexer``, ``Tokens`` and ``tokenize``: the state machine of section 5, with
       its child modules ``lines``, ``quoted``, ``brackets`` and ``tokens``
     - 2

The modules form layers. ``make/layout.toml`` lists the modules each may use, and
``make layout-check`` fails on a use outside them or on a cycle among them:

.. list-table::
   :header-rows: 1
   :widths: 30 70

   * - Module
     - May use
   * - ``source``
     - No other module of the crate
   * - ``diagnostics``
     - ``source``, for ``Span``. A diagnostic's kind holds the values its message
       names, so they are defined here, and every module that reports can use them
   * - ``comments``, ``operators``
     - ``source``: each reads from a ``Cursor`` and finds no error
   * - ``layout``, ``names``, ``numbers``, ``strings``
     - ``diagnostics`` and ``source``: each reads from a ``Cursor``, reports into a
       list of ``Diagnostic`` and uses no other domain, so it can be read and tested
       alone
   * - ``interpolation``
     - ``diagnostics``, ``source`` and ``strings``: an f-string or a t-string is a
       string literal, and its state holds the string's ``Quotes``
   * - ``token``
     - ``comments``, ``names``, ``numbers``, ``operators``, ``source`` and
       ``strings``: it composes the domains' types into ``TokenKind``
   * - ``lexer``
     - Every other module: it decides which domain reads next

More rules of the layout:

- The check reads a documentation link through ``crate::`` as a use, so a module's
  documentation links only to the modules it may use and names the others in plain
  code, such as ``TokenKind::Name`` in ``names``.
- Modules are private, and the crate root re-exports the public names, so a type
  can move between modules without changing the API.
- A module has at most 400 lines, a test module at most 800, and a folder at most 20
  modules; ``make layout-check`` enforces the limits
  (:doc:`ADR-0008 <../decisions/0008-enforce-module-and-folder-limits-in-the-gate>`).
  A module that reaches its limit is split by responsibility.

3. Public API
-------------

The public API is exactly the names the crate root exports. A unit test,
``the_public_api_is_the_documented_list_of_names``, fails when the exports and
this list differ. An enum a new version of CPython can add to is
``#[non_exhaustive]``, so a later release adds a variant without breaking a caller:
``TokenKind``, ``DiagnosticKind``, ``DiagnosticClass``, ``Keyword``,
``SoftKeyword``, ``Operator``, ``InterpolatedKind``, ``EscapeProblem`` and
``SourceError``. The language fixes the variants of the others, ``Severity``,
``Quotes``, ``NumberKind``, ``LiteralForm``, ``CommentKind``, ``OperatorGroup``,
``Number`` and ``StringValue``, which stay exhaustive.

.. list-table::
   :header-rows: 1
   :widths: 25 75

   * - Name
     - What it is
   * - ``Source``
     - Text checked for size and NUL characters; ``Source::new`` refuses the rest
   * - ``SourceError``
     - Why a text cannot be lexed: ``TooLarge`` or ``NullCharacter``
   * - ``MAX_SOURCE_LENGTH``
     - 16 MiB
   * - ``Span``
     - A half-open range of byte offsets
   * - ``LineIndex``, ``Position``
     - The line, and the column in characters, of an offset
   * - ``tokenize``
     - Every token and diagnostic of a source, as ``Tokens``
   * - ``Lexer``
     - An iterator of tokens, with the diagnostics found so far
   * - ``Tokens``
     - The tokens and the diagnostics of a whole source
   * - ``Token``, ``TokenKind``
     - A kind and a span; the kinds of section 7
   * - ``Keyword``, ``SoftKeyword``
     - The 35 keywords, and the 5 soft keywords a parser asks about
   * - ``NumberKind``
     - ``Integer``, ``Float`` or ``Imaginary``
   * - ``StringPrefix``, ``Quotes``
     - A string's prefix letters and its quotes
   * - ``InterpolatedKind``
     - ``FString`` or ``TString``
   * - ``Operator``, ``OperatorGroup``
     - The 48 operators and delimiters, and the reference's 7 groups
   * - ``CommentKind``
     - ``Plain``, ``Type`` or ``TypeIgnore``, with ``CommentKind::classify``
   * - ``Diagnostic``, ``DiagnosticKind``
     - A diagnostic and what it reports, with CPython's message
   * - ``DiagnosticClass``, ``Severity``
     - CPython's exception or warning class, and error or warning
   * - ``LiteralForm``
     - The form of a numeric literal a message names
   * - ``EscapeProblem``
     - What makes an escape one CPython's ``unicodeescape`` codec refuses, which a
       message names
   * - ``decode_number``, ``decode_string``, ``decode_interpolated_text``
     - The value of a literal's text, with the diagnostics decoding finds (section 8)
   * - ``interpolated_pieces``, ``InterpolatedPiece``
     - The pieces CPython's tokenizer gives the literal text of an f-string or a
       t-string in, each with its text and its token (section 8)
   * - ``Decoded``
     - A decoded value and its diagnostics
   * - ``Number``, ``Integer``
     - A numeric literal's value, and an integer of any size in the runtime's layout
   * - ``StringValue``, ``Text``
     - A string or bytes literal's value, and a ``str`` value in generalized UTF-8
   * - ``normalize_name``
     - A name in NFKC, borrowed when it is ASCII

Every public type is a value: ``Copy`` where it holds no allocation, immutable
after construction, and compared by value. Only ``Lexer`` has state. ``Number`` holds
an ``f64``, so it is ``PartialEq`` but not ``Eq``, and two NaN values are not equal.

4. Domain model
---------------

.. list-table::
   :header-rows: 1
   :widths: 20 20 60

   * - Concept
     - Kind
     - Rules that always hold
   * - ``Source``
     - Value object
     - At most 16 MiB; no NUL; ``start`` is 3 after a byte-order mark, else 0.
   * - ``Span``
     - Value object
     - ``start <= end``; both on character boundaries of its source.
   * - ``Token``
     - Value object
     - Spans of successive tokens do not overlap and grow; the last token is
       ``EndOfFile``, and only the last.
   * - ``Diagnostic``
     - Value object
     - Its span is inside the source and starts where CPython places the caret of the
       same error; its message is CPython's for its kind.
   * - ``IndentationStack``
     - Entity
     - Holds the column 0 at the bottom, never popped; columns grow strictly
       upwards; at most 100 entries.
   * - ``Brackets``
     - Entity
     - At most 200 open brackets, the innermost last, each with its line.
   * - ``Interpolation``
     - Entity
     - One for each f-string or t-string the lexer is inside, innermost last;
       ``open_fields`` is at most ``open_brackets``.
   * - ``Lexer``
     - Domain service
     - Gives each token once, in order, and nothing after ``EndOfFile``.

5. States of the lexer
----------------------

The lexer is in one of two modes, as CPython's tokenizer is. In *regular* mode it
reads Python tokens; in *literal* mode it reads the literal text of the innermost
f-string or t-string. A stack of ``Interpolation`` values holds the f-strings and
t-strings it is inside; the top one decides the mode.

.. list-table::
   :header-rows: 1
   :widths: 18 37 45

   * - Mode
     - Event
     - Action and next mode
   * - Regular
     - Start of a logical line
     - Measure the indentation; give ``Indent`` or ``Dedent`` tokens unless the line
       is blank or inside brackets. Regular.
   * - Regular
     - ``f``, ``t`` or ``rf`` and a quote
     - Give the start token; push an ``Interpolation``. Literal.
   * - Literal
     - Literal text up to a quote or a brace
     - Give one middle token; ``{{`` and ``}}`` stay in it. Literal.
   * - Literal
     - ``{`` not doubled, or any ``{`` in a format specification
     - Open a field. Regular.
   * - Literal
     - ``}`` not doubled
     - Regular, which reads the ``}``.
   * - Regular, in a field
     - ``:`` with only the field's ``{`` open
     - Give the colon; start the format specification. Literal.
   * - Regular, in a field
     - ``}`` that closes the field's ``{``
     - Close the field. Literal.
   * - Literal
     - The string's quotes
     - Give the end token; pop the ``Interpolation``. The mode of the next one, or
       Regular.
   * - Literal
     - A newline in a single-quoted string, or the end of the input
     - Report the string unterminated; close its brackets; pop it.
   * - Regular
     - The end of the input
     - Report the innermost open bracket; give ``Newline`` if the line has tokens,
       ``Dedent`` for each open block, then ``EndOfFile``. Finished.

6. Recovery after errors
------------------------

CPython stops at its first error. The lexer reports the error and goes on, so a
parser or an editor sees every lexical error in one pass (DIA-02). The first
diagnostic is the one CPython reports (DIA-03).

A diagnostic's span starts where CPython places its caret (DIA-13). CPython reports
most errors at the last character it read, after it steps back from the character that
ends a literal, so the span of a malformed number, or of a number followed by a
keyword, is its last character, and the span of a field nested too deeply is the
character before its ``{``. After a backslash the caret is on the next character, and
for a dedent to an unknown column it is at the end of the line, where CPython has read
to when it reports it.

.. list-table::
   :header-rows: 1
   :widths: 40 60

   * - Error
     - What the lexer does next
   * - A character that starts no token, such as ``$`` or the euro sign, U+20AC
     - Gives an ``Unknown`` token for that character; a name before it is a token
       of its own.
   * - A malformed numeric literal
     - Adds the letters, digits and underscores that follow to the literal: one
       token.
   * - An unterminated string
     - Ends the string before its newline, or at the end of the input.
   * - A string in a field with the f-string's own quotes, unterminated
     - Reads the quote as the f-string's end: reports the missing ``}``, closes
       the fields and their brackets.
   * - A single ``}`` in an f-string
     - Gives the ``}`` as an operator and returns to literal text.
   * - A closing bracket with no opening one
     - Gives the bracket; closes nothing.
   * - A mismatched closing bracket
     - Closes the innermost bracket.
   * - A dedent to an unknown column, or a ``TabError``
     - Keeps the blocks the dedent closed, and goes on.
   * - Too many brackets or indentation levels
     - Opens no more; gives the token.
   * - A backslash before anything but a newline
     - Gives an ``Unknown`` token for the backslash.

7. Correspondence with CPython
------------------------------

``TokenKind::cpython_name`` gives CPython's token type for each kind. The stream
equals the ``tokenize`` stream in types and spans, except for the two differences
of :doc:`ADR-0002 <../decisions/0002-give-cpythons-token-stream-with-lossless-f-string-middles>`.

.. list-table::
   :header-rows: 1
   :widths: 40 30 30

   * - ``TokenKind``
     - CPython type
     - Span
   * - ``Name``, ``Keyword``
     - ``NAME``
     - The name
   * - ``Number``
     - ``NUMBER``
     - The literal
   * - ``String``
     - ``STRING``
     - Prefix to closing quotes
   * - ``FStringStart``, ``TStringStart``
     - ``FSTRING_START``, ``TSTRING_START``
     - Prefix and opening quotes
   * - ``FStringMiddle``, ``TStringMiddle``
     - ``FSTRING_MIDDLE``, ``TSTRING_MIDDLE``
     - A run of literal text, ``{{`` and ``}}`` included
   * - ``FStringEnd``, ``TStringEnd``
     - ``FSTRING_END``, ``TSTRING_END``
     - Closing quotes
   * - ``Operator``
     - ``OP``
     - The operator
   * - ``Comment``
     - ``COMMENT``
     - ``#`` to the end of the line
   * - ``Newline``, ``NonLogicalNewline``
     - ``NEWLINE``, ``NL``
     - The newline; empty at the end of text without one
   * - ``Indent``, ``Dedent``
     - ``INDENT``, ``DEDENT``
     - The indentation; empty
   * - ``EndOfFile``
     - ``ENDMARKER``
     - Empty, at the end
   * - ``Unknown``
     - ``ERRORTOKEN``
     - The character

8. Literal values
-----------------

The lexer gives the value of a literal through decode functions (ADR-0024). The
parser calls them on a token's text; the lexer calls the same functions while lexing,
so it reports a literal's errors and warnings in the order CPython finds them.

.. list-table::
   :header-rows: 1
   :widths: 35 30 35

   * - Function
     - Decodes
     - Gives
   * - ``decode_number(text, start)``
     - A ``Number`` token
     - ``Number``: ``Integer``, ``Float(f64)`` or ``Imaginary(f64)``
   * - ``decode_string(text, start)``
     - A ``String`` token: prefix, quotes and body
     - ``StringValue``: ``Text`` or ``Bytes``
   * - ``decode_interpolated_text(text, start, raw)``
     - The literal text of an f-string or a t-string: a middle token
     - ``Text``, each ``{{`` and ``}}`` read as one brace

Each returns ``Decoded<T>``: the value, and the diagnostics in the order found, placed
in the source by ``start``, the offset of the text. An error is placed at the whole
literal, as CPython places it, and a warning at its escape, from the backslash to the
escape's end, where CPython's column can fall outside the literal (DIA-13). Where a
literal has an error, its value is empty, or zero for a number.

CPython's tokenizer gives the literal text of an f-string or a t-string in pieces, one
token each, and decodes each piece on its own. ``interpolated_pieces`` gives the same
pieces: one ends after the first brace of a ``{{`` or a ``}}``, whose second brace is in
its token but not in its text, and after the ``}`` of a ``\N{...}`` escape in a string
that is not raw. ``decode_interpolated_text`` decodes piece by piece, so an error is
placed at its piece's token, and the positions its message names count from the piece's
start: ``f'ab\N{BULLET}cd\x4'`` gets ``position 2-4``. The parser builds one
``Constant`` of each piece from the same function, so the two cannot split differently.

8.1 Numbers
~~~~~~~~~~~

``Integer`` (ADR-0021) is ``Inline(u64)`` for a value below 2^63, and ``Limbs`` for
any other: 64-bit limbs, least significant first, the last one not zero. Each value has
one form, so the derived equality, ordering of forms and hashing are those of the
values; ``Ord`` compares by value. ``Integer::limbs`` gives the limbs of any value, an
inline one as one limb, which code generation emits as they are.

- Underscores are dropped before the digits are read.
- Binary, octal and hexadecimal digits are packed as bits; decimal digits are read in
  chunks of 19, each multiplying the limbs by 10^19 and adding the chunk.
- ``Display`` writes decimal digits, dividing the limbs by 10^19 repeatedly.
- A decimal literal of more than 4,300 digits, not counting underscores and leading
  zeros, is refused (NUM-04); its value is zero, and the error follows every other
  lexical error, as CPython reports it after its tokenizer's (DIA-14). The message is
  CPython's: ``Exceeds the limit (4300 digits) for integer string conversion: value has
  N digits; use sys.set_int_max_str_digits() to increase the limit - Consider
  hexadecimal for huge integer literals to avoid decimal conversion limits.`` CPython
  gives this error a line and no column.

A float's digits, without underscores, are read by ``str::parse::<f64>``, which rounds
correctly, as CPython's ``PyOS_string_to_double`` does; a value past the largest float
is infinity in both. An imaginary literal's value is the float its digits before ``j``
give.

8.2 Strings
~~~~~~~~~~~

``Text`` (ADR-0022) holds code points in generalized UTF-8: each code point as UTF-8
writes it, and a surrogate, U+D800 to U+DFFF, as the three bytes ``ED A0..BF 80..BF``,
never joined with its neighbour. ``Text::as_str`` gives a ``&str`` when it holds no
surrogate, ``Text::code_points`` its code points, and ``Text::len`` their number.
``Text::append`` joins two texts as Python joins two ``str``, which keeps a surrogate
at the end of one and one at the start of the other as two code points; the parser
joins adjacent string literals with it (STR-04). ``Text::repr`` writes the text as
Python's ``repr`` writes a ``str``: in single quotes, or double quotes when it holds a
single quote and no double quote, with a code point that ``str.isprintable`` refuses
written as an escape; it reads the table of printable characters the lexer's messages
read, CPython's own. A bytes literal's value is a ``Vec<u8>``.

Decoding follows CPython's ``unicode_escape`` and ``escape_decode`` codecs:

.. list-table::
   :header-rows: 1
   :widths: 30 35 35

   * - Escape
     - In ``str``
     - In bytes
   * - ``\`` and a newline
     - Nothing: the lines join
     - Nothing
   * - ``\\``, ``\'``, ``\"``, ``\a``, ``\b``, ``\f``, ``\n``, ``\r``, ``\t``, ``\v``
     - The character
     - The byte
   * - ``\ooo``, one to three octal digits
     - The code point; past ``\377``, with a warning
     - The byte; past ``\377``, its low eight bits, with a warning
   * - ``\xhh``
     - The code point; fewer than two digits is an error
     - The byte; fewer than two digits is an error
   * - ``\uhhhh``, ``\Uhhhhhhhh``
     - The code point; too few digits, or past U+10FFFF, is an error
     - Kept as written, with a warning
   * - ``\N{name}``
     - The named character or alias; an unknown name, or ``\N`` without
       ``{name}``, is an error
     - Kept as written, with a warning
   * - A backslash before anything else
     - Kept as written, with a warning
     - Kept as written, with a warning

A raw literal decodes nothing. Every literal reads CR LF and a lone CR in its body as
LF, since CPython reads the source with universal newlines. A non-ASCII character in a
bytes literal, raw or not, is an error (STR-06). The messages are CPython's: an error
starts ``(unicode error) 'unicodeescape' codec can't decode bytes in position A-B`` or
``(value error)``, with the byte positions in the literal's body, and a warning is
``"\q" is an invalid escape sequence. Such sequences will not work in the future. Did
you mean "\\q"? A raw string is also an option.``

Only the first invalid escape of a literal is warned about, as CPython's codecs record
only the first. CPython hands its codec a view of the text in which each non-ASCII
character is the ten bytes of a ``\U`` escape, and a backslash before one, or at the
end, is ``\u005c``; a backslash and the character after it are copied together. The
positions in a message count the bytes of that view, so ``strings/escapes.rs`` counts
them as it decodes, and a backslash before a non-ASCII character stays a backslash.

The literal text of an f-string or a t-string is decoded in the pieces CPython decodes:
each ends after the first brace of a ``{{`` or ``}}``, whose second brace belongs to no
piece. An error is placed at its piece, and counts the bytes from the piece's start. A
backslash before a brace is not warned about again, since the lexer warns about it
(FTS-03).

The lexer decodes a string while lexing only when it can hold a problem: a backslash in
a literal that is not raw, or a non-ASCII character in a bytes literal. Every other
literal is valid as it stands, and lexing it decodes nothing. A warning joins the other
diagnostics in the order found, and an error follows every error of the tokenizer, as in
CPython (DIA-14).

8.3 Character names
~~~~~~~~~~~~~~~~~~~

``strings/character_names.rs`` is generated from CPython 3.15 (ADR-0025). It holds the
names CPython stores, and the aliases of ``NameAliases.txt`` for Unicode 17.0.0, each a
sorted string of ``NAME;HEX`` lines. ``strings/named.rs`` upper-cases the ASCII letters
of a name, as ``unicodedata.lookup`` does, and bisects the bytes of each string, reading
the line each probe lands in. Names that Unicode derives from the code point, such
as ``CJK UNIFIED IDEOGRAPH-4E00`` and ``TANGUT IDEOGRAPH-17000``, are matched against
the ranges and prefixes the table lists, the digits written as CPython writes them, so
``CJK UNIFIED IDEOGRAPH-04E00`` names nothing; the Hangul syllables are composed from
the short names of their jamo, as CPython composes them. A named sequence is not a character, and
``\N{...}`` refuses it, as CPython does.

8.4 Normalized names
~~~~~~~~~~~~~~~~~~~~

``normalize_name`` gives a name in NFKC (NAM-04). An ASCII name is already normalized,
so it is borrowed, and only a name with a non-ASCII character is normalized: decomposed
by the compatibility mappings, put in canonical order by combining class, and composed
again by the canonical compositions, the Hangul syllables by their formula. The
generated ``names/normalization_tables.rs`` holds the full decomposition of each
character that has one, the combining classes, and the pairs NFC composes, found by
asking ``unicodedata.normalize`` for each. The oracle test compares the result with
CPython's for every code point and for 20,000 generated sequences of bases, combining
marks, Hangul jamo and compatibility characters.

9. Verification
---------------

9.1 Test levels
~~~~~~~~~~~~~~~

.. list-table::
   :header-rows: 1
   :widths: 20 35 45

   * - Level
     - Where
     - What it proves
   * - Unit
     - ``src/<module>/tests.rs``
     - Each module's rules, table by table, through its internal functions.
   * - Integration
     - ``tests/diagnostics.rs``
     - Each of 90 errors and warnings has CPython's class, message and place.
   * - Oracle
     - ``tests/oracle.rs``
     - Tokens, and the values of numbers and strings, equal CPython's on the
       committed cases, the installed standard library (1,100 modules) and CPython's
       sources (1,622 files); the error table, comment kinds and NFKC equal CPython's.
   * - Fuzz
     - ``fuzz/fuzz_targets/lex.rs``
     - No input libFuzzer makes panics, and tokens, literal values, names and the
       places of diagnostics stay consistent (NFR-06).
   * - Property
     - ``tests/properties.rs``
     - Coverage, order and kinds of tokens on 8,000 generated inputs a run; deep
       nesting; the largest source.
   * - Benchmark
     - ``benches/throughput.rs``
     - Throughput of a release build against the budget of NFR-01.

Environment: the pinned tools of ``make/common.mk``, CPython 3.15.2 among them for
the oracle tests, in the development image of ``docker/dev``
(:doc:`ADR-0010 <../decisions/0010-build-a-minimal-development-image-from-this-repository>`),
on a developer's machine, and on CI's runner
(:doc:`ADR-0007 <../decisions/0007-run-ci-on-the-runner-without-the-development-image>`). ``make test`` runs the unit, integration and
property tests; ``make test-int`` the oracle tests but the one over CPython's sources,
which is slow and runs in ``make test-slow`` and the nightly gate (NFR-37); ``make
coverage`` the tests ``make test`` and ``make test-int`` run, and fails when they
miss a line, a function, a region or a branch of the lexer: its floor is 100 percent,
above the 95 percent of NFR-04, as the lexer is small and its every path is CPython's.

Entry and exit: a change enters review when ``make check`` passes, and is done when
``make test-int`` and ``make coverage`` pass as well.

9.2 Traceability
~~~~~~~~~~~~~~~~

.. list-table::
   :header-rows: 1
   :widths: 15 85

   * - Requirement
     - Tests
   * - SRC-01
     - ``text_over_the_limit_is_refused_with_its_length``,
       ``text_at_the_limit_is_accepted``, ``the_largest_source_is_lexed``
   * - SRC-02
     - ``a_null_character_is_refused_with_its_offset_and_cpython_message``,
       ``a_source_is_refused_exactly_when_it_holds_a_null``
   * - SRC-03
     - ``a_leading_byte_order_mark_is_skipped``,
       ``a_byte_order_mark_after_the_start_is_text``, the case ``byte_order_mark.py``
   * - SRC-04
     - ``lines_end_at_line_feed_carriage_return_or_both``,
       ``a_cursor_adds_a_newline_of_zero_width_when_the_text_lacks_one``,
       ``a_last_line_without_a_newline_ends_with_an_empty_one``
   * - TOK-01
     - ``committed_cases_tokenize_as_cpython_does``,
       ``standard_library_tokenizes_as_cpython_does``,
       ``cpython_sources_tokenize_as_cpython_does``
   * - TOK-02
     - ``tokens_cover_python_like_input_in_order``, ``tokens_cover_any_text_in_order``
   * - TOK-03
     - ``the_lexer_is_an_iterator_that_ends_after_the_end_of_file``,
       ``tokens_give_up_their_parts``
   * - TOK-04
     - ``a_column_counts_characters_not_bytes``,
       ``text_ending_with_a_newline_has_an_empty_last_line``
   * - LAY-01
     - ``blank_and_comment_only_lines_give_non_logical_newlines``,
       ``newlines_inside_brackets_do_not_end_the_logical_line``
   * - LAY-02
     - ``indentation_counts_a_tab_to_the_next_multiple_of_eight_and_as_one``,
       ``indentation_that_depends_on_the_worth_of_a_tab_is_refused``,
       ``a_dedent_to_a_column_no_block_starts_at_is_inconsistent``
   * - LAY-03
     - ``a_backslash_joins_two_lines_into_one``,
       ``a_backslash_before_anything_but_a_newline_is_unknown``,
       ``a_backslash_that_joins_the_last_line_to_nothing_is_an_unexpected_end``
   * - LAY-04
     - ``the_two_hundred_and_first_bracket_is_refused``,
       ``the_hundredth_level_of_indentation_is_refused_and_opens_no_block``
   * - NAM-01
     - ``a_name_stops_before_a_character_cpython_rejects_in_it``,
       ``the_generated_tables_are_sorted_ranges_without_overlap``, ``make tables-check``
   * - NAM-02
     - ``every_keyword_is_found_by_its_spelling_and_only_by_it``
   * - NAM-03
     - ``every_soft_keyword_is_found_by_its_spelling``,
       ``names_keywords_and_soft_keywords_are_told_apart``
   * - NUM-01
     - ``valid_literals_are_read_whole``, the case ``numbers.py``
   * - NUM-02
     - ``a_malformed_literal_is_one_token_with_one_error``,
       ``a_keyword_right_after_a_literal_warns_and_starts_the_next_token``
   * - STR-01
     - ``a_prefix_is_letters_from_brfut_each_once_before_a_quote``,
       ``a_literal_ends_at_its_own_closing_quotes``
   * - STR-02
     - ``incompatible_letters_are_reported_in_cpythons_order``,
       ``an_unterminated_literal_ends_before_its_newline_or_at_the_end``
   * - FTS-01
     - ``an_f_string_gives_its_literal_text_and_the_tokens_of_its_fields``,
       ``a_t_string_gives_t_string_tokens``, the cases ``fstrings.py`` and
       ``tstrings.py``
   * - FTS-02
     - ``the_fourth_nested_field_is_refused``,
       ``a_missing_closing_brace_ends_the_field_at_the_f_strings_quote``,
       ``diagnostic_cases_are_what_cpython_reports``
   * - FTS-03
     - ``a_backslash_before_a_brace_warns_unless_the_string_is_raw``
   * - OPR-01
     - ``the_longest_operator_wins``, ``the_groups_are_those_of_the_language_reference``
   * - CMT-01
     - ``a_comment_ends_before_its_newline``
   * - CMT-02
     - ``comments_are_classified_as_cpython_reads_type_comments``,
       ``comment_kinds_are_what_cpython_reads``
   * - DIA-01
     - ``each_case_is_reported_as_cpython_reports_it``,
       ``diagnostic_cases_are_what_cpython_reports``
   * - DIA-02
     - ``an_unterminated_string_ends_at_its_line_and_lexing_goes_on``,
       ``a_character_that_starts_no_token_is_unknown_and_lexing_goes_on``
   * - DIA-03
     - ``each_case_is_reported_as_cpython_reports_it``
   * - NUM-03
     - ``an_integer_in_each_form_has_its_value``,
       ``a_float_is_rounded_as_cpython_rounds_it``,
       ``every_radix_reads_the_value_decimal_writes``,
       ``standard_library_tokenizes_as_cpython_does``
   * - NAM-04
     - ``a_base_and_its_marks_compose_in_canonical_order``,
       ``hangul_jamo_compose_into_syllables_and_syllables_stay``,
       ``names_normalize_as_cpython_normalizes_them``
   * - STR-03
     - ``only_the_first_invalid_escape_warns``,
       ``each_piece_warns_about_its_first_invalid_escape_but_a_brace``,
       ``every_name_and_alias_of_the_table_is_found``,
       ``standard_library_tokenizes_as_cpython_does``
   * - STR-05
     - ``hexadecimal_escapes_give_any_code_point_surrogates_included``,
       ``a_surrogate_pair_stays_two_code_points``
   * - STR-06
     - ``codec_errors_count_the_bytes_of_cpythons_view``,
       ``a_non_ascii_character_in_bytes_is_refused_raw_or_not``,
       ``diagnostic_cases_are_what_cpython_reports``
   * - NUM-04
     - ``a_decimal_integer_of_more_than_4300_digits_is_refused_at_the_literal``,
       ``the_limit_counts_decimal_digits_without_underscores_or_leading_zeros``,
       ``diagnostic_cases_are_what_cpython_reports``
   * - DIA-14
     - ``a_decimal_literal_too_long_to_convert_is_refused_after_the_other_errors``,
       ``each_case_is_reported_as_cpython_reports_it``
   * - DIA-13
     - ``each_case_is_reported_as_cpython_reports_it``,
       ``diagnostic_cases_are_what_cpython_reports``,
       ``a_cursor_gives_the_spans_of_the_characters_around_it``,
       ``the_end_of_a_line_is_its_newline_or_the_end_of_the_text``
   * - NFR-01
     - ``benches/throughput.rs``
   * - NFR-02
     - ``tokens_cover_any_text_in_order``,
       ``deep_nesting_is_refused_without_exhausting_the_stack``
   * - NFR-03
     - ``the_two_hundred_and_first_bracket_is_refused``,
       ``too_many_nested_f_strings_are_reported``
   * - NFR-04
     - ``make coverage``
   * - NFR-05
     - ``Cargo.toml`` and the ``unsafe_code = "forbid"`` lint
   * - NFR-06
     - ``make fuzz``
   * - NFR-07
     - ``make layout-check``

Read the tokens of a source
===========================

Check the source
----------------

``Source::new`` takes the text of a file that you have read and decoded as UTF-8.
It refuses text the lexer cannot read:

.. list-table::
   :header-rows: 1
   :widths: 40 60

   * - Text
     - Result
   * - Longer than 16 MiB, ``MAX_SOURCE_LENGTH``
     - ``SourceError::TooLarge`` with the length
   * - Holding a NUL character
     - ``SourceError::NullCharacter`` with its offset; the message is CPython's,
       "source code cannot contain null bytes"
   * - Starting with a byte-order mark
     - Accepted; lexing starts after the mark, as CPython does for a file

Read all tokens, or one at a time
---------------------------------

``tokenize`` returns ``Tokens``, which holds every token and every diagnostic.
``Lexer`` is an iterator that reads a token only when you ask for the next one,
and gives the diagnostics found so far:

.. literalinclude:: /../crates/typy-lexer/examples/one_at_a_time.rs
   :language: rust

It prints:

.. literalinclude:: /../crates/typy-lexer/examples/one_at_a_time.out
   :language: text

Kinds of token
--------------

``TokenKind`` has one kind for each token type of CPython's ``tokenize``, with the
literals, operators and keywords told apart further:

.. list-table::
   :header-rows: 1
   :widths: 40 60

   * - Kind
     - Covers
   * - ``Name``, ``Keyword(Keyword)``
     - An identifier, and each of the 35 keywords
   * - ``Number(NumberKind)``
     - An integer, floating-point or imaginary literal
   * - ``String(StringPrefix, Quotes)``
     - A string or bytes literal, with its prefix and quotes
   * - ``FStringStart``, ``FStringMiddle``, ``FStringEnd``
     - The parts of an f-string; ``TString...`` for t-strings
   * - ``Operator(Operator)``
     - An operator or delimiter; ``Operator::group`` gives its group
   * - ``Comment(CommentKind)``
     - A comment, up to the end of its line
   * - ``Newline``
     - The end of a logical line
   * - ``NonLogicalNewline``
     - A newline inside brackets, or on a blank or comment-only line
   * - ``Indent``, ``Dedent``
     - The start and the end of an indented block
   * - ``EndOfFile``
     - The end of the input, always the last token
   * - ``Unknown``
     - A character that starts no token, such as ``$``; a diagnostic reports it

``TokenKind::is_trivia`` is true for comments and non-logical newlines, which a
parser skips.

Spans and positions
-------------------

A span holds byte offsets into the text you passed to ``Source::new``. Every byte
belongs to exactly one token, except the spaces, tabs and form feeds between
tokens and the backslashes that join lines, so you can rebuild the text from the
tokens. A line that does not end with a newline ends with an empty ``Newline``.

``LineIndex`` turns an offset into a ``Position``: the line from 1, and the column
in characters from 0, as ``tokenize`` counts them. LF, CR LF and a lone CR each
end a line.

Names that are spelt differently
--------------------------------

Python compares names after normalizing them to NFKC, so a name spelt with the
ligature U+FB01, or with fullwidth letters, is the same name as one spelt with
plain letters. A ``Name`` token keeps the characters as they are written;
``normalize_name`` gives the name Python compares, as CPython 3.15 normalizes it.
An ASCII name is already normalized and is returned borrowed.

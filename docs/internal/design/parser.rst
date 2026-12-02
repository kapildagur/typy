Detailed design of the parser
=============================

.. list-table::
   :widths: 25 75

   * - Document
     - Detailed design of the parser
   * - Version
     - 0.10
   * - Status
     - Draft
   * - Owner
     - TyPy contributors
   * - Last updated
     - 2026-12-02

1. Purpose and scope
--------------------

This document describes how the crate ``typy-parser`` meets the requirements of
syntax analysis, SYN-01 to SYN-04 and SYN-06, the concatenation of strings, STR-04,
and the parser's speed, NFR-35, in release 0.3, under :doc:`ADR-0026
<../decisions/0026-generate-the-parser-from-cpythons-peg-grammar>`, :doc:`ADR-0027
<../decisions/0027-generate-the-syntax-tree-from-cpythons-asdl>`, :doc:`ADR-0028
<../decisions/0028-stop-at-the-first-syntax-error-as-cpython-does>` and :doc:`ADR-0029
<../decisions/0029-share-each-node-of-the-syntax-tree-behind-an-arc>`. It builds on
the :doc:`lexer's design <lexer>`, whose tokens and literal values the parser reads.
The names here are the names in the code.

2. Package layout
-----------------

.. list-table::
   :header-rows: 1
   :widths: 34 66

   * - Path
     - Holds
   * - ``grammar/python.gram``
     - CPython 3.15.2's grammar, its rules, items and order unchanged, each action and
       type in Rust; section 5 names the rules left out
   * - ``grammar/Python.asdl``
     - CPython 3.15.2's description of the ``ast`` module, unchanged
   * - ``scripts/generate-parser.py``
     - The PEG generator's command: reads a grammar and writes its parser
   * - ``scripts/peg/``
     - The generator: ``grammar.py`` reads pegen's notation, ``analysis.py`` finds the
       left recursion CPython's generator finds, ``writer.py`` writes the Rust of each
       rule, and ``files.py`` lays the rules out in the files of ``src/generated/parser/``
   * - ``scripts/generate-ast.py``, ``scripts/teardown.py``
     - Reads the ASDL and writes the tree, and the oracle tests' writer of a tree;
       ``teardown.py`` writes how its expressions drop (section 9)
   * - ``src/generated/``
     - The generated syntax tree, ``ast.rs``, and parser, ``parser/``: one module
       for each section of the grammar, such as ``operators.rs``, and in
       ``parser/invalid/`` one for the ``invalid_`` rules each section calls first,
       such as ``invalid/operators.rs``; committed, and compared with the
       generators' output by ``make parser-check``
   * - ``src/ast.rs``, ``src/ast/``
     - The tree's public module, around the generated nodes: ``ConstantValue``, and
       ``teardown.rs``, which drops an expression's children one at a time (section 9)
   * - ``src/tokens.rs``, ``src/tokens/``
     - The tokens the grammar reads, from ``typy-lexer``'s token stream;
       ``format_specs.rs`` adds the empty middle token of a format spec
   * - ``src/engine.rs``
     - The state of a parse: tokens, position, depth, memo, the pass, the first error
   * - ``src/engine/``
     - ``reading.rs`` fetches and matches tokens as CPython's parser does;
       ``places.rs`` places nodes and errors; ``diamond.rs`` joins ``<>`` after
       ``barry_as_FLUFL``; ``terminals.rs`` names the terminals; ``combinators.rs``
       holds the control flow the generated rules call: alternatives, optionals,
       repetitions, lookaheads, forced items, the memo and left recursion;
       ``memo.rs`` holds the memo's map
   * - ``src/actions.rs``, ``src/actions/``
     - The helpers the actions call, ports of CPython's ``action_helpers.c``, one module
       for each part of the language: names, imports, definitions, parameters,
       arguments, targets, places, strings and replacement fields; ``errors.rs`` and
       ``errors/`` hold CPython's ``RAISE_...`` macros and the errors that name a node
   * - ``src/parse.rs``
     - ``parse_module``: the thread and the two passes
   * - ``src/parse/``
     - ``choice.rs`` chooses between a lexical error and the parser's;
       ``future.rs`` checks the future imports of a module that parses;
       ``type_ignores.rs`` lists the ``type: ignore`` comments
   * - ``src/errors.rs``
     - ``SyntaxError`` and ``ErrorClass``
   * - ``src/lib.rs``
     - The public API of section 3
   * - ``benches/throughput.rs``
     - The benchmark of NFR-35
   * - ``fuzz/``
     - The fuzz target of NFR-36, a workspace of its own on the pinned nightly

``typy-parser`` depends on ``typy-lexer`` alone. The generated modules are listed in
``make/layout.toml``, as the lexer's generated tables are, and so are the crate's
layers, which ``make layout-check`` enforces:

.. list-table::
   :header-rows: 1
   :widths: 25 75

   * - Module
     - May use
   * - ``errors``, ``tokens``, ``ast``
     - No other module of the crate
   * - ``engine``
     - ``ast`` and ``errors``: the state of a parse knows no rule and no helper
   * - ``actions``
     - ``ast``, ``engine`` and ``errors``: CPython's helpers know no rule and not the
       driver
   * - ``generated``
     - ``actions``, ``ast`` and ``engine``: the rules call the helpers and the
       combinators
   * - ``parse``
     - ``ast``, ``engine``, ``errors`` and ``tokens``, and the rules it includes

3. Public API
-------------

.. list-table::
   :header-rows: 1
   :widths: 30 70

   * - Name
     - What it is
   * - ``parse_module(source, options)``
     - The ``Parsed`` module of a source, or its first ``SyntaxError``
   * - ``ParseOptions``
     - Whether type comments are parsed (SYN-06), with ``with_type_comments``; off by
       default, as in ``ast.parse``
   * - ``Parsed``
     - The ``ModModule`` and the lexer's warnings, such as for an invalid escape
   * - ``SyntaxError``
     - CPython's message, its ``ErrorClass`` and its ``place()``, the ``Span`` it is
       placed at, which every error of the parser has; ``SyntaxError::new`` builds
       one, as the passes after the parser do (ADR-0033), and
       ``SyntaxError::without_place`` one CPython places nowhere (ADR-0034).
       ``span()`` is deprecated in 0.4.0 and removed in 0.5.0
   * - ``ErrorClass``
     - Non-exhaustive: ``SyntaxError``, ``IndentationError``, ``TabError``;
       ``MemoryError`` for a source nested deeper than CPython's parser goes; ``UnicodeDecodeError`` for an
       escape CPython's codec refuses in a format spec, which CPython raises there
       instead of a ``SyntaxError``; ``ValueError`` for a name NFKC makes ``None``,
       ``True`` or ``False``; ``RecursionError`` for a tree nested deeper than the
       passes after the parser go, which they report with ``SyntaxError::new``;
       ``UnicodeEncodeError`` for a docstring holding a lone surrogate, which has no
       place
   * - ``ast``
     - The generated nodes: ``Mod``, ``Stmt``, ``Expr`` and the rest of
       ``Python.asdl``, each with its ``Span``

A ``Span`` holds bytes. ``tests/support/place.rs`` converts it to CPython's line and
column, for the error table and the oracle alike. CPython reads ``\r\n`` and a lone
``\r`` as ``\n``, so each ends a line and is one character. A column counts characters
from 1 on the error's first line, as CPython counts both the start and the end there,
and that line holds its newline while the error ends on it. An end just after a newline
is at the end of that newline's line. At the end of a source without a final newline,
CPython reads a newline: an empty span there is that newline, one column wide, and a
span that ends there after a comment ends after it, as a ``NEWLINE`` after a comment
starts at the comment (section 4). An error of the future-import check (section 7) is
placed by CPython's ``future.c``, which counts columns in bytes from 1, each on its own
line.

4. Tokens
---------

``src/tokens.rs`` reads every token of ``typy-lexer`` and keeps those the grammar
names: names, keywords, numbers, strings, the parts of f-strings and t-strings,
operators, ``NEWLINE``, ``INDENT``, ``DEDENT`` and ``ENDMARKER``. Comments and
non-logical newlines are dropped. A ``NEWLINE`` after a comment starts where the
comment does, as CPython's tokenizer reads the comment as part of the ``NEWLINE``, so
``try  # c`` gets ``expected ':'`` from the ``#`` to the end of the line. When
``ParseOptions`` asks for type comments, they are kept as CPython's tokenizer gives
them: a ``TYPE_COMMENT`` token spans the comment's text after ``type:``, and the end of
a line that holds only a type comment, outside brackets, is a ``NEWLINE``. A ``type:
ignore`` comment is then no token, and the ``NEWLINE`` after a type comment or a
``type: ignore`` starts at the newline. The module lists each ``type: ignore`` with its
line and tag; the tag of one that begins its line ends with a newline, as CPython's
tokenizer reads that line's newline with the comment.

Where a format spec reaches its ``}`` with no text since its ``:``, or since a field
nested in it closed, CPython's tokenizer gives an empty ``FSTRING_MIDDLE`` or
``TSTRING_MIDDLE``, as in ``f'{x:}'`` and ``f'{x:{y}}'``, and so does
``src/tokens/format_specs.rs``. The tree drops it, as ``setup_full_format_spec`` drops
empty text, but ``invalid_expression`` looks for it, so ``f'{lambda x:}'`` gets ``f-string:
lambda expressions are not allowed without parentheses``. The literal text of an
f-string is one token from the lexer, and ``typy-lexer``'s ``interpolated_pieces`` splits
it into the pieces CPython's tokenizer gives, each a ``Constant`` placed at its token. A name is matched against a soft keyword, such as
``match``, by its text. The tokens are kept in a vector, since a PEG parser returns to
earlier tokens, and with each the number of brackets open after it, which CPython's
error for a missing comma reads.

5. The generated parser
-----------------------

The generator writes, for each rule, a method that tries one method for each
alternative in order and returns the first that matches. An item is a token, a
keyword, a soft keyword, another rule, or one of these forms, each as CPython's
generator reads it:

.. list-table::
   :header-rows: 1
   :widths: 25 75

   * - Form
     - Meaning
   * - ``e?``, ``[e]``, ``e*``, ``e+``
     - Optional, any number, one or more
   * - ``s.e+``
     - One or more ``e``, separated by ``s``
   * - ``&e``, ``!e``
     - Lookahead: matches when ``e`` does, or does not, and reads nothing
   * - ``~``
     - Cut: no later alternative of the rule is tried once the items before it
       matched
   * - ``&&e``
     - Forced: ``e`` must match, or the parse stops with ``expected 'e'`` at the next
       token
   * - ``(memo)``
     - The rule's result is kept for each position, so it is parsed once there

The control flow of these forms is the engine's combinators, which every rule calls:
``first_of`` tries the alternatives and honours a cut, ``optional``, ``repeat0``,
``repeat1`` and ``gather`` read the repetitions, ``followed_by`` and
``not_followed_by`` the lookaheads, ``forced`` a forced item, ``memoized`` a memoized
rule and ``grow`` a left-recursive one. The generated methods are straight lines, so
the tests that cover the combinators cover the branches of every rule.

Six behaviours are those of CPython's generator, since they decide which source is
accepted and which error a source gets:

1. **Left recursion.** The rules that can call one another before reading a token form
   cycles, found as strongly connected components of that graph. One rule of each
   cycle, its leader, grows a seed: it is first tried with its recursive call failing,
   then again with the last result, while the match grows. The leaders are CPython's:
   ``dotted_name``, ``attr``, ``bitwise_or``, ``bitwise_xor``, ``bitwise_and``,
   ``shift_expr``, ``sum``, ``term``, ``primary`` and ``t_primary``; ``name_or_attr``
   is left-recursive through ``attr`` and is not memoized.
2. **The second pass.** An alternative that is one unnamed ``invalid_`` rule runs in
   the second pass only. An ``invalid_`` rule inside a longer alternative runs in both,
   as ``'{' invalid_double_starred_kvpairs '}'`` of ``dict`` does.
3. **Rules without invalid rules.** A rule named ``..._without_invalid`` turns the
   ``invalid_`` alternatives off beneath it.
4. **Inlined groups.** A group of one item without an action, such as ``[statements]``,
   is read in place, with no method and no level of its own.
5. **Depth.** Each rule, group, repetition and gather is one level, a leader two, and
   the parse stops past CPython's limit of 6000 levels (section 9).
6. **Commitment.** Once the items of an alternative with an action match, the rule
   returns what the action gives and tries no later alternative, even where the action
   gives no value and raises nothing, as ``invalid_expression`` does for ``print x``.
   The alternative sets the rule's cut before its action.

The sections of ``python.gram``, each a title in capitals underlined, decide the
modules of the generated parser: CPython's, with six TyPy adds so that each module
holds one part of the language, ``DEFINITIONS``, ``CONTROL FLOW``, ``PATTERN
MATCHING``, ``TYPE PARAMETERS``, ``OPERATORS`` and ``PRIMARY ELEMENTS``. A section moves
rules between modules and changes nothing the parser does; the oracle and the error
table show that on every change.

The grammar's actions are Rust. ``self.span_from(start)`` is CPython's ``EXTRA``: the
span from the alternative's first token to its last, a final ``NEWLINE``, ``INDENT``,
``DEDENT`` or ``ENDMARKER`` not included. An action fails its rule with ``?``, as a
C action does by returning ``NULL`` (behaviour 6). An alternative without an action gives its
one item's value, and one that has no value of its rule's type fails once it matches,
which the grammar only does where an ``invalid_`` rule it calls raises. The generator
writes every rule of the grammar and refuses one the start rule does not reach. The
start rules of ``ast.parse``'s other modes, ``interactive``, ``eval`` and
``func_type``, and the rules only they use, ``statement_newline``,
``single_compound_stmt`` and ``type_expressions``, are left out of ``python.gram``, as
TyPy parses modules.

6. Actions
----------

The helpers of ``src/actions/`` keep the names of the C functions they port, without
``_PyPegen_``, so an action reads as CPython's. What they do in C, they do in Rust:

- **Names and numbers.** ``NAME`` gives a ``Name`` to load, its identifier in NFKC, or
  CPython's ``ValueError`` for a name NFKC makes ``None``, ``True`` or ``False``, such
  as ``None`` written with U+1D40D, a bold ``N``; ``NUMBER`` a ``Constant`` with the
  lexer's value, or the error of a value CPython refuses (DIA-14). ``from __future__ import barry_as_FLUFL`` makes ``<>`` the
  inequality operator and ``!=`` an error, as in CPython; whether TyPy accepts such a
  program is the checker's question.
- **Strings.** A string literal is decoded where it is read; the literal text of an
  f-string or a t-string where the string ends, as CPython decodes it, and that of a
  format spec where it is read. Adjacent literals join into one ``Constant`` with the
  kind of the first, or one ``JoinedStr`` whose adjacent text is one ``Constant``;
  bytes joined with a string raise CPython's error (STR-04).
- **Replacement fields.** A debug field ``{x=}`` gives the text of its expression, as
  CPython's tokenizer keeps it: from after the ``{`` to the ``!``, ``:`` or ``}``, lines
  ending with ``\n``, comments dropped. A t-string's ``Interpolation`` keeps that text,
  without the ``=``.
- **Targets and arguments.** ``set_expr_context`` makes an expression a target;
  ``make_arguments`` gathers parameters; a call's arguments split into positional and
  keyword ones.
- **Errors.** Each ``RAISE_...`` macro of CPython is a method that places its error as
  the macro does (section 7) and returns ``None``.
- **Warnings.** ``Parsed`` holds the lexer's warnings. The parser gives none of its own
  yet, such as CPython's ``SyntaxWarning`` for ``from . lazy import x``: they wait for
  DIA-11, planned for 0.7.

7. Errors
---------

``parse_module`` picks the error CPython reports (SYN-04, ADR-0028):

1. The lexer's first error, other than an error in a literal's value, which the parser
   raises itself (DIA-14), and ``invalid syntax`` for ``$`` or ``?``, which CPython's
   tokenizer gives as a token no rule reads, marks where CPython's tokenizer would
   stop: the end of the input for a bracket left open, for an f-string or a t-string
   left unterminated the first token from where the tokenizer finds that, which at the
   end of a source without a final newline is the ``NEWLINE`` CPython adds, else the
   token the error is in. The parser reads the tokens up to there.
2. The first pass parses without the lone ``invalid_`` alternatives. An error raised
   while it builds a value stops it.
3. When the first pass fails without an error, the parser starts again with them, and
   they raise CPython's specific messages.
4. When neither pass raises, the error is CPython's generic one: by the kind of the
   furthest token the first pass read, ``unexpected indent``, ``unexpected unindent``
   or ``invalid syntax`` at that token. CPython's ``_PyPegen_set_syntax_error`` returns
   at once for the first two, so its tokenizer reads on after ``invalid syntax`` only.
5. If a pass reached the token of step 1, the lexical error is the error. Otherwise
   CPython's tokenizer reads on from the parser's error to the lexical one, and:

   - an error that is no ``SyntaxError``, a ``MemoryError``, a ``UnicodeDecodeError``
     or a ``ValueError``, stands, as CPython stops at it without reading on, and so
     does a generic ``unexpected indent`` or ``unexpected unindent`` (step 4);
   - inside an f-string or a t-string, the parser's error stands;
   - an error the tokenizer raises itself replaces the parser's;
   - an error it gives as a token without raising, of indentation, of a line
     continuation or of the end of the input, does not, unless a bracket is left
     open, opened on a line before the parser's furthest token: then ``'(' was never
     closed`` at that bracket replaces it.

6. A module that parses is checked as CPython's ``future.c`` checks it: the
   ``from __future__`` imports that open it, after its docstring if any, may name only
   the ten features CPython 3.15 knows. ``braces`` gets ``not a chance``, another
   feature ``future feature X is not defined``, its name cut at 100 bytes, at the
   feature's alias. A future import further down is no error of the parser's, as
   ``ast.parse`` accepts it; CPython's compiler refuses it afterwards.

The first error stops the parse. Each error is placed as CPython's macro places it: at
a node or a range of nodes; at the furthest token read, or the next token; or from a
node to where CPython's tokenizer stands, one column short of the furthest token's
end, as CPython counts it. An error at an ``INDENT``, a ``DEDENT`` or the ``ENDMARKER``,
which have no column in CPython's parser, is placed at the character before where the
tokenizer stands, with no end; where it stands at the start of a line it has read,
CPython gives that line and an offset of 0, no column, and the error is empty at the
line's start. Like a lexical error (DIA-13), an error is compared with CPython's only in
what CPython gives: the line alone for an offset of 0, the start alone where it gives no
end after the start, and nothing for a ``MemoryError``, a ``UnicodeDecodeError`` or a
``ValueError``.

8. The syntax tree
------------------

``scripts/generate-ast.py`` reads ``Python.asdl``. A sum type becomes an enum whose
variants each hold their struct behind an ``Arc`` (ADR-0029), so a copy of a node,
which the memo makes, is one count; a sum type without fields becomes a ``Copy``
enum, and a sum type of one constructor that constructor's struct. A product type
becomes a struct, a node field a ``Box``, a sequence a ``Vec``, an optional field an
``Option``, and a node's attributes its ``Span``, which each enum's ``span`` method
returns. An identifier is a ``String`` normalized by ``typy_lexer::normalize_name``.
``Constant`` holds ``typy-lexer``'s values: a ``Number``, a ``Text``, bytes, ``True``,
``False``, ``None`` or ``Ellipsis``, and its ``kind`` is ``u`` for a string written with
a lowercase ``u``, as in ``ast``.

9. Depth and stack
------------------

CPython's parser counts the rules it is inside and stops past 6000 with
``MemoryError: Parser stack overflowed - Python source too complex to parse``. The
engine counts the same levels (section 5), so the deepest source each accepts is the
same: 5,967 unary minus signs, or 2,983 nested ``lambda``. Each parse runs on a thread
of its own with a stack of 64 MiB, more than the 4 MiB the deepest accepted source
takes in a release build and the 13 MiB in a debug one, so a depth CPython accepts
never exhausts the stack (SYN-02). The stack is address space; only the pages a parse
touches take memory. When the thread cannot be started, the parse runs on the
caller's thread.

A chain that repeats an operator or a trailer, such as ``a + a + ... + a`` or
``a.b.c``, is left recursive (section 5): the engine reads it in a loop, and no depth
limits it, as none does in CPython's parser. Its tree is as deep as the chain is long,
so an expression node drops its children one at a time (``ast/teardown.rs``): each
child that holds expressions of its own, and that no other tree shares, moves to a
list on the heap, and its own such children move out before it drops. A tree of any
depth then drops on any stack, also on a thread the caller made with a small one. A
name, a constant and a node the memo shares stay in place, so most drops need no list,
and the parser's speed (section 10) is unchanged. ``scripts/teardown.py`` writes the
``Subtrees`` of each node from the ASDL, so a node CPython adds drops the same way.

10. Speed
---------

A parse of CPython's ``Lib`` reads 5.2 MiB a second in a release build, lexing
included, against the budget of 4 MiB of NFR-35, which ``make bench`` checks. Three
choices hold it there: the shared nodes of section 8; a memo keyed by position with a
hasher of one multiplication, as its keys are small numbers the input does not choose;
and memoization only on the rules CPython memoizes. A helper that needs the f-string
or t-string CPython's tokenizer is in looks it up in an index the engine builds the
first time one asks, so a logical line of many f-strings costs no more than its length:
20,000 format specs on one line, read again in the second pass, parse in 0.4 seconds
where a scan back along the line took 6.5.

11. Verification
----------------

.. list-table::
   :header-rows: 1
   :widths: 20 35 45

   * - Level
     - Where
     - What it proves
   * - Unit
     - ``src/**/tests.rs``
     - The engine and its combinators against a calculator grammar, whose Rust the
       generator writes, the token adapter, the tree, the action helpers, the driver
       and the future-import check.
   * - Error table
     - ``tests/errors.rs``, ``tests/support/error_cases/``
     - Each source of the table gets CPython's class, message and place, and sources
       as deep as CPython accepts parse; the cases reach each ``invalid_`` rule.
   * - Oracle
     - ``tests/oracle.rs``
     - The tree of every committed case, of CPython's standard library and of
       CPython's sources dumps as ``ast.parse``'s does, every field and place, with
       type comments off and on; a file CPython refuses gets its error; the error
       table is what CPython reports. So does every snippet CPython's sources
       compile as a string: each ``str`` constant, dedented, and each doctest
       example, about 73,000 from ``Lib/test`` alone, many of them deliberate
       syntax errors.
   * - Fuzz
     - ``fuzz/fuzz_targets/parse.rs``
     - No input makes the parser panic, and every node and error lies inside the
       source, with type comments and without (NFR-36).
   * - Benchmark
     - ``benches/throughput.rs``
     - NFR-35.

``make test-int`` runs the oracle, the snippets of ``Lib/test`` included, but its tests
over all of CPython's sources, files and snippets, which are slow and run in ``make
test-slow`` and the nightly gate (NFR-37); ``make coverage`` measures what ``make
test`` and ``make test-int`` run. The oracle dumps a tree as
``tests/oracle/cpython_ast.py`` dumps CPython's, through a writer
``scripts/generate-ast.py`` generates from the same ASDL, and compares the two by a
hash, showing the first different line when they differ. It gives CPython the file's
text decoded as UTF-8, as TyPy's caller does, since encoding declarations are out of
scope (A-01, SRC-05), and leaves out a snippet that starts with U+FEFF, which in a
file's text is the byte-order mark. The tests together cover at least 95 percent of
the lines, functions, regions and branches of the crate, the generated parser included
(NFR-04).

.. list-table::
   :header-rows: 1
   :widths: 20 80

   * - Requirement
     - Tests
   * - SYN-01
     - The oracle over the corpora, and the error table, its names and future
       imports included
   * - SYN-02
     - The nesting cases of the error table, at CPython's limits and one below; the
       drop of a tree 100,000 levels deep, built through each kind of field, and of
       the tree of a chain of 100,000 terms, on a stack of 256 KiB
   * - SYN-03
     - The oracle over the corpora
   * - SYN-04
     - The error table's cases of a lexical error and a syntax error in one source,
       and the oracle's snippets
   * - SYN-06
     - The oracle over the committed cases with type comments, and the table's type
       comment cases
   * - STR-04
     - The oracle over the corpora, and the table's mixed bytes and strings
   * - NFR-35
     - The benchmark
   * - NFR-36
     - The fuzz target

12. Risks
---------

.. list-table::
   :header-rows: 1
   :widths: 40 60

   * - Risk
     - Answer
   * - The generated parser is too large to cover every path
     - Its control flow is the engine's combinators; what is left are the items of
       each alternative, which the corpora and the error table reach, and a gap names
       the alternative to test.
   * - A new CPython changes the grammar or the error choice
     - The grammar keeps CPython's rules and order, so a new version is a difference
       of two grammars; the oracle and the error table show what changed.
   * - A deep source exhausts the stack
     - The depth is CPython's, on a thread whose stack holds it (section 9).

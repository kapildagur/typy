Detailed design of the parser
=============================

.. list-table::
   :widths: 25 75

   * - Document
     - Detailed design of the parser
   * - Version
     - 0.1
   * - Status
     - Draft
   * - Owner
     - TyPy contributors
   * - Last updated
     - 2026-12-01

1. Purpose and scope
--------------------

This document describes how the crate ``typy-parser`` meets the requirements of
syntax analysis, SYN-01 to SYN-04 and SYN-06, and the concatenation of strings,
STR-04, in release 0.3, under :doc:`ADR-0026
<../decisions/0026-generate-the-parser-from-cpythons-peg-grammar>`, :doc:`ADR-0027
<../decisions/0027-generate-the-syntax-tree-from-cpythons-asdl>` and :doc:`ADR-0028
<../decisions/0028-stop-at-the-first-syntax-error-as-cpython-does>`. It builds on the
:doc:`lexer's design <lexer>`, whose tokens and literal values the parser reads. The
names here are the names in the code.

2. Package layout
-----------------

.. list-table::
   :header-rows: 1
   :widths: 32 68

   * - Path
     - Holds
   * - ``grammar/python.gram``
     - CPython 3.15.2's grammar, its rules and their order unchanged, each action
       rewritten in Rust
   * - ``grammar/Python.asdl``
     - CPython 3.15.2's description of the ``ast`` module, unchanged
   * - ``scripts/generate-parser.py``
     - The PEG generator: reads the grammar and writes ``src/generated/parser.rs``
   * - ``scripts/generate-ast.py``
     - Reads the ASDL and writes ``src/generated/ast.rs``
   * - ``src/generated/``
     - The generated parser and syntax tree, committed, which ``make parser-check``
       compares with the generators' output
   * - ``src/tokens.rs``
     - The tokens the grammar reads, from ``typy-lexer``'s token stream
   * - ``src/engine.rs``
     - The state of a parse: position, memo, the pass, the furthest failure
   * - ``src/actions/``
     - The helpers the actions call, ports of CPython's ``action_helpers.c``:
       strings and f-strings, arguments, targets, definitions and errors
   * - ``src/errors.rs``
     - ``SyntaxError``, its classes and CPython's messages
   * - ``src/lib.rs``
     - The public API of section 3

``typy-parser`` depends on ``typy-lexer`` alone. The generated modules are listed in
``make/layout.toml``, as the lexer's generated tables are.

3. Public API
-------------

.. list-table::
   :header-rows: 1
   :widths: 30 70

   * - Name
     - What it is
   * - ``parse_module(source, options)``
     - The ``Module`` of a source, or its first ``SyntaxError``
   * - ``ParseOptions``
     - Whether type comments are parsed (SYN-06); off by default, as in
       ``ast.parse``
   * - ``SyntaxError``
     - CPython's message, its class, ``SyntaxError``, ``IndentationError`` or
       ``TabError``, and the ``Span`` it is placed at
   * - ``ast``
     - The generated nodes: ``Module``, ``Stmt``, ``Expr`` and the rest of
       ``Python.asdl``, each with its ``Span``

4. Tokens
---------

``src/tokens.rs`` reads every token of ``typy-lexer`` and keeps those the grammar
names: names, keywords, numbers, strings, the parts of f-strings and t-strings,
operators, ``NEWLINE``, ``INDENT``, ``DEDENT`` and ``ENDMARKER``. Comments and
non-logical newlines are dropped, except type comments when ``ParseOptions`` asks for
them, which become ``TYPE_COMMENT`` tokens as CPython's tokenizer gives them. A name
is matched against a soft keyword, such as ``match``, by its text, as CPython's
grammar matches a soft keyword. The tokens are kept in a vector, since a PEG parser
returns to earlier tokens.

5. The generated parser
-----------------------

The generator writes one function for each rule. A rule's function tries its
alternatives in order and returns the first that matches; an item is a token, a
keyword, a soft keyword, another rule, or one of these forms, each as CPython's
generator reads it:

.. list-table::
   :header-rows: 1
   :widths: 25 75

   * - Form
     - Meaning
   * - ``e?``, ``e*``, ``e+``
     - Optional, any number, one or more
   * - ``s.e+``
     - One or more ``e``, separated by ``s``
   * - ``&e``, ``!e``
     - Lookahead: matches when ``e`` does, or does not, and reads nothing
   * - ``~``
     - Cut: no later alternative of the rule is tried once the items before it
       matched
   * - ``&&e``
     - Forced: ``e`` must match, or the parse fails with ``expected 'e'``
   * - ``(memo)``
     - The rule's result is kept for each position, so it is parsed once there

A left-recursive rule, such as ``sum: sum '+' term | term``, is parsed by growing a
seed, as CPython does: the rule is first tried with its recursive call failing, then
again with the last result as the call's result, while the match grows.

An action builds the rule's node from its items, with the span from the first item's
start to the last item's end. The actions are the grammar's, in Rust, and call the
helpers of ``src/actions/`` for what CPython's actions do in C: joining adjacent string
literals into one constant (STR-04), building the values of f-strings and t-strings
from their parts, checking assignment targets, and gathering arguments.

6. Errors
---------

A parse runs as CPython's ``_PyPegen_run_parser`` does (SYN-04):

1. If the lexer reported an error, its first error is the syntax error, whatever the
   parser would find, as CPython checks the whole source with its tokenizer when its
   parser fails.
2. The first pass parses without the ``invalid_`` rules. An error raised while it
   builds a value, such as a literal's (DIA-14), stops it and is the syntax error.
3. When the first pass fails without an error, the parser starts again, with the
   ``invalid_`` rules, which raise CPython's specific messages.
4. When the second pass raises nothing, the error is CPython's generic one at the
   furthest token the first pass reached: ``invalid syntax``, ``unexpected indent``,
   ``expected an indented block`` or ``unexpected EOF while parsing``, as
   ``_PyPegen_set_syntax_error`` chooses.

The first error stops the parse (ADR-0028).

7. The syntax tree
------------------

``scripts/generate-ast.py`` reads ``Python.asdl``: a sum type becomes an enum, a
product type a struct, a sequence a ``Vec``, an optional field an ``Option``, an
identifier a ``String`` normalized by ``typy_lexer::normalize_name``, and a node's
attributes its ``Span``. ``Constant`` holds ``typy-lexer``'s values: a ``Number``, a
``Text``, bytes, ``True``, ``False``, ``None`` or ``Ellipsis``, and its ``kind`` is
``u`` for a string with the ``u`` prefix, as in ``ast``.

8. Verification
---------------

.. list-table::
   :header-rows: 1
   :widths: 20 35 45

   * - Level
     - Where
     - What it proves
   * - Unit
     - ``src/**/tests.rs``
     - Each action helper, the token adapter and the engine's memo and left
       recursion.
   * - Generator
     - ``scripts/`` tests, and ``make parser-check``
     - Each grammar form becomes the Rust it should; the committed code is the
       generators' output.
   * - Oracle
     - ``tests/oracle.rs``
     - The tree of every file of the committed cases, the standard library and
       CPython's sources serializes as ``ast.parse`` serializes, with every field
       and position; a table of syntax errors equals what CPython's ``compile``
       reports, message, class and place.
   * - Fuzz
     - ``fuzz/fuzz_targets/parse.rs``
     - No input makes the parser panic or exhaust its stack (SYN-02).

The tests together cover at least 95 percent of the lines, functions, regions and
branches of the crate, the generated parser included (NFR-04): the corpora reach the
rules of valid Python, and the error table reaches the ``invalid_`` rules, each of
which raises at least one of its cases.

.. list-table::
   :header-rows: 1
   :widths: 20 80

   * - Requirement
     - Tests
   * - SYN-01
     - The oracle over the corpora, and the error table
   * - SYN-02
     - The deep nesting cases of the error table, and the fuzz target
   * - SYN-03
     - The oracle over the corpora
   * - SYN-04
     - The cases of the error table with more than one error
   * - SYN-06
     - The oracle over the corpora with type comments parsed
   * - STR-04
     - The oracle over the corpora, and the error table's mixed bytes and strings

9. Risks
--------

.. list-table::
   :header-rows: 1
   :widths: 40 60

   * - Risk
     - Answer
   * - The generated parser is too large to cover every branch
     - The generator writes one small function for each alternative, so each branch
       is an alternative the corpora or the error table reach, and a gap names the
       alternative to test.
   * - A deep source exhausts the stack
     - Recursion is bounded at CPython's limit, refused with its message (SYN-02).
   * - Parsing is slow on large sources
     - Memoization only on the rules the grammar marks, as CPython does; the first
       measure sets the budget (OI-17).

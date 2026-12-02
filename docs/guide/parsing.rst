Parse a module
==============

``typy-parser`` reads the source of a module into the syntax tree that CPython's
``ast.parse`` gives for it, or into the first syntax error CPython reports for it.

Parse a source
--------------

``parse_module`` takes a ``Source`` and ``ParseOptions``. It returns ``Parsed``,
which holds the ``ModModule`` and the lexer's warnings, or a ``SyntaxError``:

.. literalinclude:: /../crates/typy-parser/examples/parse.rs
   :language: rust

It prints:

.. literalinclude:: /../crates/typy-parser/examples/parse.out
   :language: text

Read the tree
-------------

The tree has the nodes and fields of CPython's ``ast`` module, under the same
names: ``Stmt::FunctionDef`` holds a ``StmtFunctionDef`` with ``name``, ``args``,
``body`` and the rest of ``ast.FunctionDef``'s fields. Each variant holds its node
behind an ``Arc``, so copying a node or a whole tree is cheap; read a field
through the variant, as the example does, and change one with
``Arc::make_mut``.

.. list-table::
   :header-rows: 1
   :widths: 40 60

   * - In ``ast``
     - In ``typy_parser::ast``
   * - ``lineno``, ``col_offset`` and their ends
     - ``span()``: the bytes of the node; ``LineIndex`` gives its line
   * - ``Constant(value=1)``
     - ``ConstantValue::Number``, with the lexer's ``Integer`` of any size
   * - A ``str`` constant
     - ``ConstantValue::Text``, which keeps a lone surrogate
   * - ``kind='u'``
     - ``kind: Some("u")`` for a string written with ``u``
   * - ``None`` in a list of optional nodes
     - ``None`` in a ``Vec<Option<Expr>>``, as the keys of ``Dict``

Syntax errors
-------------

A ``SyntaxError`` carries CPython's message, its class, ``SyntaxError``,
``IndentationError`` or ``TabError``, and its place, which ``place()`` returns
as a ``Span``. Every error of the parser has a place; ``place()`` returns
``None`` only for the few errors after parsing that CPython places nowhere.
``span()`` gives the same place, or an empty span at 0, and is deprecated: call
``place()``, as ``span()`` is removed in 0.5. Where CPython raises
another exception, the class says so: ``MemoryError`` for a source nested too
deep, ``UnicodeDecodeError`` for an escape such as ``\N{nope}`` in the format
spec of an f-string, which CPython does not make a ``SyntaxError``, and
``ValueError`` for a name that NFKC makes ``None``, ``True`` or ``False``, such
as ``None`` written with U+1D40D MATHEMATICAL BOLD CAPITAL N. The error's line
and column are those of CPython's ``SyntaxError``: ``LineIndex`` gives the line
and a column counted from 0, so CPython's ``offset`` is that column plus 1.

Of several errors in one source, the parser reports the one CPython reports. A
source nested deeper than CPython's parser goes, such as 5,968 unary minus signs
in a row, is refused with ``MemoryError`` and CPython's message, "Parser stack
overflowed - Python source too complex to parse".

A chain that repeats an operator, such as ``a + a + ... + a``, has no limit, as
it has none in CPython's parser, and its tree is as deep as the chain is long.
You can drop such a tree on any thread, however small its stack: the tree drops
one expression at a time.

A module that parses is still refused when the future imports at its top name a
feature CPython 3.15 does not know: ``from __future__ import braces`` gets "not a
chance", and another unknown feature "future feature nope is not defined". For
these two errors CPython counts the columns in bytes rather than characters.

Type comments
-------------

``ParseOptions::default().with_type_comments(true)`` parses type comments as
``ast.parse(source, type_comments=True)`` does: the ``type_comment`` of an
assignment, a ``for`` or ``with`` statement, a function and its parameters, and
the ``type: ignore`` comments the module lists. With type comments parsed, a type
comment where none belongs is a syntax error, as in CPython.

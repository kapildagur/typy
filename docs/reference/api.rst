API reference
=============

The public API of ``typy-lexer``, ``typy-parser``, ``typy-resolve``,
``typy-diagnostics``, ``typy-types``, ``typy-stdlib``, ``typy-check``, ``typy-ir``,
``typy-lower``, ``typy-codegen``, ``typy-build`` and ``typy-driver`` is exactly the
names each crate root exports; everything else is internal and may change in any
release. Versions follow semantic versioning: before 1.0 a minor release may change
the API, and the :doc:`changelog </changelog>` says what to use instead. A replaced name keeps
working for one minor release, marked deprecated with its replacement. An enum a
new version of CPython can add to, such as ``TokenKind`` or ``ErrorClass``, is
non-exhaustive: a ``match`` on it needs a wildcard arm, and a new variant breaks
no code.

The reference for every type, method and constant is generated from the code:

- `typy_lexer API reference <../api/typy_lexer/index.html>`_
- `typy_parser API reference <../api/typy_parser/index.html>`_
- `typy_resolve API reference <../api/typy_resolve/index.html>`_
- `typy_diagnostics API reference <../api/typy_diagnostics/index.html>`_
- `typy_types API reference <../api/typy_types/index.html>`_
- `typy_stdlib API reference <../api/typy_stdlib/index.html>`_
- `typy_check API reference <../api/typy_check/index.html>`_
- `typy_ir API reference <../api/typy_ir/index.html>`_
- `typy_lower API reference <../api/typy_lower/index.html>`_
- `typy_codegen API reference <../api/typy_codegen/index.html>`_
- `typy_build API reference <../api/typy_build/index.html>`_
- `typy_driver API reference <../api/typy_driver/index.html>`_

The lexer
---------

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
       ``LiteralForm``, ``EscapeProblem``
     - Errors and warnings
   * - ``decode_number``, ``decode_string``, ``decode_interpolated_text``,
       ``Decoded``
     - The value of a literal, with the diagnostics decoding finds
   * - ``Number``, ``Integer``, ``StringValue``, ``Text``
     - The values of numbers and strings
   * - ``interpolated_pieces``, ``InterpolatedPiece``
     - The pieces CPython reads the literal text of an f-string in
   * - ``normalize_name``
     - A name in NFKC, as CPython compares names

The parser
----------

.. list-table::
   :header-rows: 1
   :widths: 35 65

   * - Name
     - Use
   * - ``parse_module``, ``ParseOptions``
     - Parse a module, with type comments or without
   * - ``Parsed``
     - The module and the lexer's warnings
   * - ``SyntaxError``, ``ErrorClass``
     - The first error, as CPython reports it
   * - ``ast``
     - The nodes of CPython's ``ast`` module, each with its ``Span``
   * - ``dump``
     - A module's tree as text, as ``typy build --emit ast`` writes it

The resolver
------------

The resolver gives the names and scopes of a parsed module:

.. list-table::
   :header-rows: 1
   :widths: 35 65

   * - Name
     - Use
   * - ``resolve_module``
     - The symbol table of a parsed module, as CPython's ``symtable`` module gives
       it, or the first error CPython's compiler raises after parsing
   * - ``mangle``
     - A private name used in a class, as CPython reads it: ``_Account__balance``
       for ``__balance`` in ``class Account``
   * - ``SymbolTable``, ``Table``, ``TableKind``
     - The tables of a module, one for each block
   * - ``Symbol``, ``Scope``
     - A name a table holds, what its block does with it, such as
       ``is_parameter()`` or ``is_assigned()``, and the scope it resolves to

The diagnostics
---------------

The diagnostics, which every phase of the compiler reports with, are planned for
0.5 and have their first names:

.. list-table::
   :header-rows: 1
   :widths: 35 65

   * - Name
     - Use
   * - ``Code``, ``Family``
     - A stable code, such as ``TY2003``, and what its first digit says of where it
       comes from
   * - ``Diagnostic``, ``Severity``, ``Label``, ``Help``
     - What is wrong with a program, where, what other spans show, and how to fix it
   * - ``render``
     - A diagnostic as the text a terminal shows

The types
---------

The types of a program, planned for 0.5, have their first names:

.. list-table::
   :header-rows: 1
   :widths: 35 65

   * - Name
     - Use
   * - ``TypeTable``, ``Type``, ``TypeId``
     - The types of a program, each held once, and whether a value of one goes where
       another is expected: a ``bool`` where an ``int`` is, an ``int`` where a
       ``float`` is
   * - ``Class``, ``ClassId``
     - A class, the class it derives from, and its methods
   * - ``Signature``, ``Parameter``, ``ParameterKind``
     - The parameters and the result of a function

The checker
-----------

The type checker, planned for 0.5, has its first names:

.. list-table::
   :header-rows: 1
   :widths: 35 65

   * - Name
     - Use
   * - ``Builtins``
     - The built-in classes and functions, read from ``typy-stdlib``'s
       ``BUILTINS``, the built-ins as typed Python
   * - ``check_module``
     - The typed tree of a parsed module, given the symbol table ``typy-resolve``
       gives it, or every diagnostic of the programs it refuses
   * - ``TypedModule``, ``Variable``, ``Function``, ``Target``, ``Stmt``, ``Expr``,
       ``ExprKind``, ``Constant``, ``MethodRef``, ``Callee``, ``Fill``
     - The typed tree: the module's variables and functions, each expression with its
       type, each operator as the method it calls, each call with what fills each
       parameter

TyIR
----

TyIR, the typed intermediate representation, planned for 0.5, has its first names:

.. list-table::
   :header-rows: 1
   :widths: 35 65

   * - Name
     - Use
   * - ``Module``, ``Global``, ``Function``, ``Block``, ``Value``, ``Ty``
     - A module of globals and functions, each block's instructions, and the type of
       each value
   * - ``Instruction``, ``Terminator``, ``RuntimeFunction``
     - What a block does, what ends it, and the runtime's functions it calls
   * - ``FunctionBuilder``
     - Builds a function, one instruction after another
   * - ``verify``
     - Each rule a module breaks, which code generation never takes
   * - ``typy_lower::lower``
     - The TyIR of a checked module: its statements as the function ``__main__``

Code generation
---------------

The code generator, planned for 0.5, has its first names:

.. list-table::
   :header-rows: 1
   :widths: 35 65

   * - Name
     - Use
   * - ``typy_codegen::compile``
     - The object file of a TyIR module for x86-64 Linux, or its assembly or LLVM IR
       as text
   * - ``Mode``
     - ``Debug``, ``Release`` or ``ReleaseSmall``: how LLVM optimises the code
   * - ``Emit``
     - ``Object``, ``Assembly`` or ``LlvmIr``: what ``compile`` returns

Linking
-------

The linking of programs, planned for 0.5, has its first names:

.. list-table::
   :header-rows: 1
   :widths: 35 65

   * - Name
     - Use
   * - ``typy_build::Home``
     - The folder TyPy is installed in: ``Home::locate()`` finds it from
       ``TYPY_HOME`` or from the running ``typy``, and ``Home::at`` takes a path
   * - ``typy_build::link``
     - Links an object file with the runtime into a program, written to its path at
       once
   * - ``Symbols``
     - ``Keep`` or ``Strip``: whether the program keeps its symbols
   * - ``BuildError``
     - What stopped a link, naming the path or the tool

The driver
----------

The driver, planned for 0.5, runs the phases for a request:

.. list-table::
   :header-rows: 1
   :widths: 35 65

   * - Name
     - Use
   * - ``typy_driver::run``
     - Runs the phases a ``Request`` asks for and returns its ``Outcome``
   * - ``Request``, ``Stage``
     - The source, the stage to stop after, the mode, and where to write; a stage is
       checking, a text form, the object file or the program
   * - ``Outcome``, ``Status``
     - The source as read and every diagnostic, and the exit status they make: 0, 1
       or 101
   * - ``Mode``
     - ``typy_codegen::Mode``, so a caller of the driver needs no other crate

TyPy
====

TyPy compiles typed Python ahead of time into native programs; so far it reads
Python 3.15 source into the tokens, the syntax tree and the symbol table CPython
3.15 gives, with each error in CPython's words, and compiles its first programs.

Documentation: ``make docs`` builds it into ``build/docs/index.html``.

Features
--------

- ``typy build`` compiles a source into a static program for x86-64 Linux, through
  LLVM 19 and musl, so the program runs with nothing installed; ``typy run`` builds
  and runs it, and ``typy check`` reports every diagnostic. A hello world built
  with ``--release-small`` is about 34 KB.
- Tokens equal CPython 3.15's ``tokenize`` output, token for token and byte for
  byte, across CPython's standard library and its own test suite.
- Every lexical error and warning has CPython's message, exception class, line
  and column; lexing goes on after each, so one pass finds them all.
- The values of literals, as CPython gives them: integers of any size, floats,
  strings with every escape and ``\N{...}`` name, and bytes.
- Names normalized to NFKC, so two spellings of one name compare equal.
- f-strings and t-strings, with nested fields and format specifications.
- Type comments and type ignores told apart from other comments.
- Names follow CPython's Unicode 17.0.0 rules exactly.
- No runtime dependencies, no ``unsafe`` code, more than 40 MiB of source a second.
- The syntax tree equals CPython 3.15's ``ast.parse`` output, node for node and
  place for place, across CPython's standard library and its own sources, with
  type comments parsed or not.
- The first syntax error of a source has CPython's message, class and place, and
  is the one CPython picks among several.
- The symbol table equals what Python's ``symtable`` module gives, table for
  table and name for name, with each name's scope, across CPython's standard
  library.
- Errors CPython's compiler finds after parsing, such as ``'break' outside loop``,
  have CPython's message, class and place, and are the one CPython picks among
  several.

Status
------

Version 0.5.0: the lexer, the parser and the resolver are complete for Python
3.15, and ``typy`` compiles typed programs ahead of time into native programs for
x86-64 Linux: ``int`` values of any size, ``float``, ``bool``, ``str`` and ``None``
with their operators, functions with constant defaults, ``if``, ``while`` and
``for`` over ``range``, and CPython's traceback for an uncaught exception. Release
0.6 adds classes, ``T | None`` and f-strings.

Quick start
-----------

Depend on the lexer by path from a checkout:

.. code-block:: toml

   [dependencies]
   typy-lexer = { path = "../typy/crates/typy-lexer" }

Then read the tokens of a source:

.. code-block:: rust

   //! Prints the kind and the text of each token of a short typed function.

   use typy_lexer::{Source, SourceError, tokenize};

   fn main() -> Result<(), SourceError> {
       let text = "def area(side: float) -> float:\n    return side ** 2\n";
       let source = Source::new(text)?;
       for token in tokenize(&source).tokens() {
           println!("{:?} {:?}", token.kind(), source.slice(token.span()));
       }
       Ok(())
   }

This is ``crates/typy-lexer/examples/quick_start.rs``; ``make test`` runs it.

Contributing
------------

See `CONTRIBUTING.rst <CONTRIBUTING.rst>`_.

License
-------

TyPy is licensed under either of the `Apache License, Version 2.0
<LICENSE-APACHE>`_ or the `MIT license <LICENSE-MIT>`_, at your option. Unless
you state otherwise, a contribution you submit for inclusion in TyPy is licensed
the same way, without additional terms or conditions.

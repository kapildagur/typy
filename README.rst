TyPy
====

TyPy reads typed Python and compiles it; its lexer reads Python 3.15 source into
the tokens CPython 3.15 gives, with each lexical error in CPython's words.

Documentation: ``make docs`` builds it into ``build/docs/index.html``.

Features
--------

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

Status
------

Version 0.2.0: the lexer is complete for Python 3.15, with the values of
literals and normalized names. The parser comes next, in 0.3.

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

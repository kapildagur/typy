Getting started
===============

Install
-------

TyPy needs Rust 1.99 or later. It is not published on crates.io yet, so depend
on the lexer, and on the parser if you want the syntax tree, from a checkout of
the repository, by path:

.. code-block:: toml

   [dependencies]
   typy-lexer = { path = "../typy/crates/typy-lexer" }
   typy-parser = { path = "../typy/crates/typy-parser" }

Read your first tokens
----------------------

``Source::new`` checks the text, and ``tokenize`` reads all of it. Each token has
a kind and a byte span; ``Source::slice`` gives its text, and ``LineIndex`` gives
its line and column:

.. literalinclude:: /../crates/typy-lexer/examples/tokens.rs
   :language: rust

Run it with ``cargo run --example tokens``. It prints the line, the column, the
kind and the text of each token:

.. literalinclude:: /../crates/typy-lexer/examples/tokens.out
   :language: text

The block of the function opens with ``Indent`` and closes with ``Dedent``, and
the input ends with ``EndOfFile``, as in CPython.

Parse your first module
-----------------------

``parse_module`` gives the module's syntax tree, the nodes of CPython's ``ast``
module, or the first syntax error, as CPython reports it:

.. literalinclude:: /../crates/typy-parser/examples/parse.rs
   :language: rust

Run it with ``cargo run --example parse``. It prints:

.. literalinclude:: /../crates/typy-parser/examples/parse.out
   :language: text

Next steps
----------

- :doc:`guide/tokens` describes every kind of token.
- :doc:`guide/parsing` shows the syntax tree and its errors.
- :doc:`guide/diagnostics` shows how to report errors.
- :doc:`reference/api` lists the public types.

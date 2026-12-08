Getting started
===============

Build your first program
------------------------

TyPy is not packaged yet, so build ``typy`` from a checkout of the repository. At
its root, run:

.. code-block:: sh

   make -C crates/typy-cli home

This builds ``typy`` in the development container into ``build/home/bin``, beside
the runtime that every program links with. ``typy`` runs where it was built, so
open a shell in the container with ``make shell`` and write ``hello.py``:

.. code-block:: python

   print(1 + 2)

Build it and run it:

.. code-block:: sh

   build/home/bin/typy run hello.py

It prints ``3``. ``typy build hello.py`` writes the program ``hello`` instead: a
static Linux program that runs on any x86-64 Linux with nothing installed.
``--release`` optimises it for speed, and ``--release-small`` for size.

A program with an error is refused with a diagnostic, which names the rule, the
place and the cause. For ``print(total)``, ``typy check total.py`` writes:

.. code-block:: text

   error[TY2004]: name 'total' is not defined
    --> total.py:1:7
     |
   1 | print(total)
     |       ^^^^^

This development version compiles ``int`` values of any size with their
operators, ``bool`` and ``None``, variables, functions, ``if``, ``while`` and
``for`` over ``range``. The rest of 0.5 adds strings, floats and exceptions.

Use the libraries
-----------------

TyPy needs Rust 1.99 or later. It is not published on crates.io yet, so depend
on the lexer, on the parser if you want the syntax tree, and on the resolver if
you want the names and scopes, from a checkout of the repository, by path:

.. code-block:: toml

   [dependencies]
   typy-lexer = { path = "../typy/crates/typy-lexer" }
   typy-parser = { path = "../typy/crates/typy-parser" }
   typy-resolve = { path = "../typy/crates/typy-resolve" }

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

Resolve your first names
------------------------

``resolve_module`` gives the symbol table of a parsed module, each name with its
scope, or the first error CPython's compiler raises after parsing:

.. literalinclude:: /../crates/typy-resolve/examples/resolve.rs
   :language: rust

Run it with ``cargo run --example resolve``. It prints:

.. literalinclude:: /../crates/typy-resolve/examples/resolve.out
   :language: text

Next steps
----------

- :doc:`guide/tokens` describes every kind of token.
- :doc:`guide/parsing` shows the syntax tree and its errors.
- :doc:`guide/names` shows the tables, names and scopes, and the errors after
  parsing.
- :doc:`guide/diagnostics` shows how to report errors.
- :doc:`reference/api` lists the public types.

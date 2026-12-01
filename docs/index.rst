TyPy
====

.. meta::
   :description: TyPy's lexer reads Python 3.15 into the tokens and errors CPython 3.15 gives.

TyPy reads typed Python and compiles it. Its first part, the lexer, reads Python
3.15 source and gives you the tokens CPython 3.15 gives, with each lexical error
reported in CPython's words.

- **The tokens are CPython's.** Token for token and byte for byte, they match
  what CPython 3.15's ``tokenize`` module gives, comments included, across the
  whole standard library and CPython's own tests.
- **Errors are reported as CPython reports them,** with its message, its exception
  class and its line, and lexing goes on after each, so one pass finds them all.
- **f-strings and t-strings** are read into their literal text and the tokens of
  each replacement field, nested fields and format specifications included.
- **Typed Python is read whole:** annotations, ``type`` statements, ``lazy``
  imports, and type comments told apart from other comments.
- **Names follow CPython's own Unicode rules,** Unicode 17.0.0, character for
  character.
- **It is small and fast:** no runtime dependencies, no ``unsafe`` code, and more
  than 40 MiB of source a second on a laptop processor.

Start with :doc:`getting-started`, then read the :doc:`guide/index` for each task
and the :doc:`reference/index` for every type.

.. toctree::
   :hidden:

   getting-started
   guide/index
   reference/index
   troubleshooting
   changelog
   migration
   contributing
   security

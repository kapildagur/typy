TyPy
====

.. meta::
   :description: TyPy reads Python 3.15 into the tokens, syntax tree, symbol table and errors CPython 3.15 gives.

TyPy reads typed Python and compiles it. Its first three parts read Python 3.15
source: the lexer gives you the tokens CPython 3.15 gives, the parser the syntax
tree of CPython's ``ast.parse``, and the resolver the symbol table of CPython's
compiler, with each error reported in CPython's words.

- **The tokens are CPython's.** Token for token and byte for byte, they match
  what CPython 3.15's ``tokenize`` module gives, comments included, across the
  whole standard library and CPython's own tests.
- **Lexical errors are reported as CPython reports them,** with its message, its
  exception class, its line and its column, and lexing goes on after each, so one
  pass finds them all.
- **f-strings and t-strings** are read into their literal text and the tokens of
  each replacement field, nested fields and format specifications included.
- **Typed Python is read whole:** annotations, ``type`` statements, ``lazy``
  imports, and type comments told apart from other comments.
- **Names follow CPython's own Unicode rules,** Unicode 17.0.0, character for
  character.
- **The syntax tree is CPython's.** Node for node, field for field and place for
  place, it matches CPython 3.15's ``ast.parse`` across CPython's sources and
  every string its regression tests compile, with type comments parsed or not.
- **The first syntax error is CPython's,** with its message, class and place, and
  among several errors in one source it is the one CPython reports.
- **The symbol table is CPython's.** Each block's table, each name and the scope
  it resolves to match what Python's ``symtable`` module gives, across CPython's
  standard library.
- **Errors after parsing are CPython's,** such as ``'break' outside loop`` or a
  ``nonlocal`` with no binding, and among several the resolver reports the one
  CPython's compiler reports.
- **It is small and fast:** no dependencies outside TyPy, no ``unsafe`` code, and
  on a laptop processor the lexer reads more than 40 MiB of source a second, the
  parser about 5 MiB, lexing included, and the resolver about 26 MiB.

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

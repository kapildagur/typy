Read typed Python
=================

Every annotation is read into tokens, as CPython reads it. Typed Python adds no
token of its own, so an annotation gives the same names, brackets and operators
as any expression. Three things carry the meaning of typed Python at the level
of tokens: annotations, soft keywords and type comments.

Annotations
-----------

Parameter and return annotations, type parameters with bounds and defaults,
unions with ``|`` and nested generics are all tokens:

.. literalinclude:: /../crates/typy-lexer/examples/annotations.rs
   :language: rust

It prints:

.. literalinclude:: /../crates/typy-lexer/examples/annotations.out
   :language: text

Whether a token belongs to an annotation depends on where it stands: the ``:``
after ``items`` starts an annotation, the ``:`` in ``a[1:2]`` does not. The
parser decides that, as CPython's parser does. A string annotation, such as
``"Node | None"``, is one ``String`` token; to read the annotation inside it, lex
its text as a source of its own.

Soft keywords
-------------

``type``, ``match``, ``case``, ``_`` and ``lazy`` are keywords only where the
grammar expects them, so the lexer gives them as ``Name`` tokens, as CPython does.
``SoftKeyword::from_name`` tells you whether a name is one.

Type comments
-------------

A comment token's ``CommentKind`` says whether it is a type comment, such as
``# type: list[int]``, a type ignore, such as ``# type: ignore[misc]``, or a plain
comment. ``CommentKind::classify`` also gives the text a type checker reads: the
annotation, or what follows ``ignore``. The rule is CPython's, from its tokenizer.

.. literalinclude:: /../crates/typy-lexer/examples/typed_python.rs
   :language: rust

It prints:

.. literalinclude:: /../crates/typy-lexer/examples/typed_python.out
   :language: text

The error codes inside ``[...]`` and mypy's ``# mypy:`` comments are conventions
of type checkers; the lexer gives their text and does not read them.

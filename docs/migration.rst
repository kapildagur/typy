Migration notes
===============

A release that changes the API in a way your code can notice is listed here, with
what to change. The :doc:`changelog` lists every change.

From 0.3 to 0.4
---------------

``SyntaxError::span`` is deprecated, and is removed in 0.5. Call
``SyntaxError::place``, which returns an ``Option<Span>``: every error of the
parser has a place, so ``error.place().expect("a place")`` gives what
``span()`` gave. An error after parsing may have none, where CPython gives it
none, and ``span()`` then returns an empty span at offset 0.

From 0.2 to 0.3
---------------

The enums of ``typy-lexer`` that a new version of CPython can add to are
non-exhaustive: ``TokenKind``, ``DiagnosticKind``, ``DiagnosticClass``,
``Keyword``, ``SoftKeyword``, ``Operator``, ``InterpolatedKind``,
``EscapeProblem`` and ``SourceError``. A ``match`` on one needs a wildcard arm,
and a later release can then add a variant without breaking your code:

.. literalinclude:: /../crates/typy-lexer/examples/token_roles.rs
   :language: rust

It prints:

.. literalinclude:: /../crates/typy-lexer/examples/token_roles.out
   :language: text

``decode_interpolated_text`` places an error at the piece of text CPython's
tokenizer reads it in. After a ``\N{...}`` escape, the error's place, and the
positions its message names, are those of the piece after the escape, as CPython
gives them.

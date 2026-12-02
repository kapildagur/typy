Read the values of literals
===========================

A token gives a literal's kind and where it is in the source. The decode
functions give its value, and the errors and warnings CPython reports while it
builds the value.

Numbers
-------

``decode_number`` gives the value of a numeric literal: an ``Integer`` of any
size, a ``Float``, or the imaginary part of an ``Imaginary`` number.

.. literalinclude:: /../crates/typy-lexer/examples/values.rs
   :language: rust

It prints:

.. literalinclude:: /../crates/typy-lexer/examples/values.out
   :language: text

An ``Integer`` below 2^63 is held in one limb, as TyPy's runtime holds a small
``int``; a larger one is a list of 64-bit limbs, least significant first.
``Display`` writes it in decimal, and ``Integer::limbs`` gives the limbs. A float
is rounded as CPython rounds it, and a literal past the largest float is infinity.

Decimal integers too long to convert
------------------------------------

CPython refuses a decimal integer literal of more than 4300 digits, since
converting longer decimal text takes too long, and so does the lexer, with
CPython's message. The error comes after every other error of the source, as in
CPython, and the literal's value is zero. Write such a number in hexadecimal,
which has no limit.

Strings and bytes
-----------------

``decode_string`` gives the value of a string or bytes literal, its escapes
decoded as CPython decodes them, ``\N{...}`` names included:

.. literalinclude:: /../crates/typy-lexer/examples/string_values.rs
   :language: rust

It prints:

.. literalinclude:: /../crates/typy-lexer/examples/string_values.out
   :language: text

A ``str`` value is a ``Text``: its code points, held as UTF-8 in which each
surrogate is three bytes of its own, so ``'\ud83d\ude00'`` stays two code points,
as in CPython. ``Text::as_str`` gives a ``&str`` when the text holds no surrogate,
and ``Text::repr`` writes the text as Python's ``repr`` writes it: ``"it's"`` for
a text holding a single quote, and ``'\ud800'`` for one holding a lone surrogate.

An escape CPython does not know, such as ``\d``, stays as written and gives a
warning at the escape; CPython warns about the first such escape of a literal
only. An escape it cannot decode, such as ``\x4``, and a non-ASCII character in a
bytes literal, are errors, and the value is empty.

``decode_interpolated_text`` gives the value of the literal text of an f-string or
a t-string, ``{{`` and ``}}`` read as one brace.

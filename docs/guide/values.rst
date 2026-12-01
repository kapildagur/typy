Read the values of literals
===========================

A token gives a literal's kind and where it is in the source. ``decode_number``
gives the value of a numeric literal: an ``Integer`` of any size, a ``Float``, or
the imaginary part of an ``Imaginary`` number.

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

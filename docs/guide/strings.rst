Work with strings, f-strings and t-strings
==========================================

Strings and bytes
-----------------

A string or bytes literal is one ``String`` token, from its prefix to its closing
quotes. ``StringPrefix`` says which of ``b``, ``r``, ``u``, ``f`` and ``t`` it
has, and ``Quotes`` which quotes it uses. The lexer finds where a literal ends;
it does not decode escape sequences.

f-strings and t-strings
-----------------------

An f-string gives a start token, a middle token for each run of literal text, the
tokens of each replacement field, and an end token. A ``:`` at the top level of a
field starts its format specification, which may hold a nested field:

.. literalinclude:: /../crates/typy-lexer/examples/f_strings.rs
   :language: rust

It prints:

.. literalinclude:: /../crates/typy-lexer/examples/f_strings.out
   :language: text

A t-string gives the same tokens with ``TStringStart``, ``TStringMiddle`` and
``TStringEnd``.

A middle token keeps ``{{`` and ``}}`` as written, so its text is exactly the
source; replace each with one brace when you need the literal's value. A
replacement field may hold strings in the same quotes as the f-string, comments,
and newlines, as Python 3.12 and later allow.

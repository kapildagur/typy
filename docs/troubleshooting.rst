Troubleshooting
===============

``Source::new`` refuses a file
------------------------------

The file is longer than 16 MiB, or holds a NUL character, which CPython refuses
too. ``SourceError`` says which, with the length or the offset.

A middle token holds two braces
-------------------------------

A middle token keeps ``{{`` and ``}}`` as written, so that the tokens add up to
the source. Replace each with one brace for the literal's value.

A diagnostic's column differs from CPython's
--------------------------------------------

The message, the class and the line match CPython's; the column may not.

Python 3.12 accepts code the lexer refuses, or the reverse
----------------------------------------------------------

The lexer reads Python 3.15. For example, ``t"..."`` is a t-string in 3.15 and a
name followed by a string in 3.13.

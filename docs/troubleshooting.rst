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

The offset of an error after parsing differs from CPython's
-----------------------------------------------------------

CPython counts the offset of an error after parsing in bytes of UTF-8, and
``LineIndex`` counts columns in characters. They differ on a line that holds a
character outside ASCII before the error: count the bytes from the start of the
line to ``span.start()`` and add 1.

A table holds a name the source never writes
--------------------------------------------

CPython adds names of its own, and so does the resolver: ``.0`` for the iterator
of a comprehension or a generator expression, ``__class__`` in a class whose
methods call ``super()``, and others for annotations and type parameters.
Python's ``symtable`` module shows the same names for the same source.

A list comprehension has no table
---------------------------------

CPython 3.12 and later compile a list, set or dict comprehension inside the block
around it, so its names are in that block's table. A generator expression keeps
a table of its own.

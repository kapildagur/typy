ADR-0043: Hold a string's text as UTF-8 with an ASCII flag
==========================================================

Status
------

Accepted

Date
----

2026-12-05

Context
-------

A ``str`` is a sequence of code points: ``len()`` and indexing count code points
(DAT-05), and a lone surrogate is a valid code point of a ``str``, which the lexer
keeps (ADR-0022). A ``str`` value takes 16 bytes and holds a text of 15 bytes or less
inline (ADR-0036). Most text programs handle is ASCII, and their output is written as
UTF-8.

Options considered
------------------

1. **UTF-8 with an ASCII flag:** the text as UTF-8 that keeps lone surrogates, its
   length in code points counted once, and a flag set when every byte is ASCII.
   Indexing is constant time for ASCII and walks the text otherwise; output needs no
   conversion; 15 ASCII characters fit inline. PyPy moved its strings to this form.
2. **Fixed width, as CPython's PEP 393:** one, two or four bytes a code point by the
   widest character, so indexing is constant time for every text, but 15, 7 or 3
   characters fit inline, and output converts each text to UTF-8.

Decision
--------

Option 1. A ``str``'s text is generalized UTF-8, as the lexer's (ADR-0022), with its
length in code points and an ASCII flag kept beside it, inline or on the heap.

Consequences
------------

- Most strings are ASCII, and they index, slice and print as fast as bytes.
- Indexing a long non-ASCII text walks it; an index of every 64th code point can be
  added if a benchmark asks for it, without changing the layout of the value.
- A literal is laid out as the lexer decoded it, so the compiler copies its bytes.
- Writing a lone surrogate raises CPython's ``UnicodeEncodeError``, as the bytes kept
  for it are not valid UTF-8.

Related requirements
--------------------

DAT-05, MEM-13.

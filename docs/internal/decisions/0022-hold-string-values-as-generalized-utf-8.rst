ADR-0022: Hold string values as generalized UTF-8
=================================================

Status
------

Accepted

Date
----

2026-12-01

Context
-------

A Python ``str`` is a sequence of code points, and a surrogate, U+D800 to U+DFFF, is a
code point like any other: ``"\ud800"`` has length 1. A Rust ``String`` cannot hold a
surrogate. WTF-8, the encoding of Rust's ``OsString`` on Windows, holds a lone
surrogate but joins a high surrogate followed by a low one into one supplementary
character. CPython never joins them: ``"\ud83d\ude00"`` has length 2 and is not equal to
``"\U0001F600"``.

Options considered
------------------

1. **A ``String``, refusing surrogates.** Simple, and it refuses valid Python.
2. **A vector of code points.** Exact, and four bytes for each character.
3. **WTF-8.** Compact, and wrong for an escaped surrogate pair.
4. **Generalized UTF-8,** the bytes Python's ``surrogatepass`` error handler writes:
   UTF-8, with each surrogate encoded on its own as three bytes, paired or not.

Decision
--------

Option 4. ``typy-lexer`` defines ``Text``: the code points of a ``str`` value in
generalized UTF-8. It gives its code points, its length in code points, and a
``&str`` when it holds no surrogate. A bytes literal's value is a vector of bytes.

Consequences
------------

- Text without surrogates is the same bytes as UTF-8, so the common case costs nothing
  and converts to ``&str`` without copying.
- Equal values have equal bytes, so equality and hashing compare bytes.
- The runtime's strings, which store code points in one, two or four bytes as PEP 393
  does, are built from the code points, surrogates included.

Related requirements
--------------------

STR-03, STR-05.

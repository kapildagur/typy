Security
========

Supported versions
------------------

TyPy has no release yet; security fixes go into the development version.

Reporting a vulnerability
-------------------------

Report a vulnerability privately, through the private vulnerability reporting of
the repository's host, and not in a public issue. Describe the input and what it
makes the lexer do.

Design notes
------------

The lexer reads source that may come from anyone, so it is built to bound what
one input can cost:

- Text longer than 16 MiB, or holding a NUL character, is refused before lexing.
- Brackets, indentation levels and nested f-strings have CPython's limits, so
  deep nesting cannot exhaust memory, and the lexer uses no recursion, so it
  cannot exhaust the stack.
- No input makes it panic; property tests check this on generated input.
- It has no ``unsafe`` code, no runtime dependencies, and does no input or
  output of its own.

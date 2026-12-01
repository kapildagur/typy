Changelog
=========

All notable changes to TyPy are recorded here. The format follows
`Keep a Changelog <https://keepachangelog.com/en/1.1.0/>`_, and versions follow
`semantic versioning <https://semver.org/spec/v2.0.0.html>`_.

Unreleased
----------

Added
~~~~~

- The lexer, ``typy-lexer``, reads Python 3.15 source into the tokens of CPython
  3.15's ``tokenize``: names and keywords, numbers, strings, f-strings and
  t-strings, operators, comments, newlines, indentation and the end of the input.
  A run of an f-string's literal text is one token that keeps ``{{`` and ``}}``.
- Each lexical error and warning carries CPython's message, exception class, line
  and column, and lexing goes on after it.
- ``CommentKind`` tells type comments and type ignores apart from other comments,
  and gives the text a type checker reads.
- ``SoftKeyword`` tells whether a name is ``match``, ``case``, ``_``, ``type`` or
  ``lazy``.
- ``LineIndex`` gives the line, and the column in characters, of an offset.
- ``decode_number`` gives the value of a numeric literal: an ``Integer`` of any
  size, a float rounded as CPython rounds it, or an imaginary number. A decimal
  integer literal of more than 4300 digits is refused with CPython's message.

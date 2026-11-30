ADR-0001: Write the lexer following CPython's tokenizer
=======================================================

Status
------

Accepted

Date
----

2026-11-30

Context
-------

TyPy accepts a program only when CPython reads it the same way, so its lexer has
to split source into the tokens CPython's does and refuse what CPython refuses,
with CPython's messages. typy-lang, the earlier TyPy, used Ruff's parser
(``ruff_python_parser``), pinned to one exact version because the crate has no
stability promise. mypy's new parser, ``ast_serialize``, vendors the same Ruff crates.

Reading the sources of CPython 3.15.2 (``Parser/lexer/lexer.c``) and of Ruff 0.16.3
(``crates/ruff_python_parser/src/lexer``) showed where they part:

- Ruff measures a tab as 2 columns and compares that with a count of characters;
  CPython measures a tab to the next multiple of 8 and compares that with a tab
  counted as 1. By that code the two disagree on which indentation is
  inconsistent: after a line indented by one tab, a line of eight spaces is a
  ``TabError`` to CPython and a deeper block to Ruff.
- Ruff gives soft keywords tokens of their own and its own error messages; CPython
  gives soft keywords as names, and TyPy reports CPython's messages.
- A change in Ruff's lexer reaches TyPy through a version upgrade that nothing ties
  to a CPython release.

Options considered
------------------

1. **Use Ruff's lexer.** Mature and fast. Its tab rule, its tokens and its messages
   differ from CPython's, and the crate's API may change in any release.
2. **Call CPython's own tokenizer through its C API.** Exactly CPython's tokens;
   every program that lexes then links libpython 3.15, crosses into ``unsafe`` code
   for each token, and holds the interpreter's lock while it does.
3. **Write a lexer that follows CPython's tokenizer, checked against CPython.** One
   module for each section of LR chapter 2, each ported from ``lexer.c``, and CPython
   3.15.2 itself as the test oracle.

Decision
--------

Option 3. The lexer follows ``lexer.c`` step by step where the behaviour is
observable, and is organised by the sections of the Language Reference, so a reader
finds each rule in one place. CPython's ``tokenize`` and compiler are the oracle for
every token and every message.

Consequences
------------

- TyPy owns the lexer and keeps it in step with each CPython release it supports;
  the oracle tests show what a new release changes.
- The lexer reports CPython's messages and classes, so a TyPy diagnostic reads as
  CPython's does.
- No runtime dependency remains for lexing (NFR-05).

Related requirements
--------------------

TOK-01, LAY-02, NAM-03, DIA-01, NFR-05.

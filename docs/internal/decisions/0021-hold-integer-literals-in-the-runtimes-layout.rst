ADR-0021: Hold integer literals in the runtime's layout
=======================================================

Status
------

Accepted

Date
----

2026-12-01

Context
-------

A Python ``int`` has no size limit, so an integer literal can be any length: ``0x`` and
2,000 hexadecimal digits is valid source. The parser needs each literal's value, to
build the syntax tree that ``ast.parse`` gives (SYN-03), and code generation later
emits it as a constant. The runtime holds an ``int`` below 2^63 inline and a larger one
as 64-bit limbs, least significant first (DAT-01). CPython refuses a decimal literal of
more than 4,300 digits, the default of ``sys.int_info.default_max_str_digits``, because
converting decimal text is quadratic; literals in the other bases have no limit.

Options considered
------------------

1. **A type of TyPy's own, in the runtime's layout.** Parsing in each base, printing in
   decimal, equality, ordering and hashing; no arithmetic yet.
2. **The ``num-bigint`` crate.** Full arithmetic, and a runtime dependency of the lexer
   for parsing alone, with a conversion into the runtime's layout at code generation.
3. **Keep the digits as text,** and convert them where a value is needed. Every phase
   that compares or prints a constant parses it again.

Decision
--------

Option 1. ``typy-lexer`` defines ``Integer``: a value below 2^63 inline, any other as
its limbs, least significant first, with no high zero limb, so each value has one form
and equality compares the forms. It parses the digits of each base and prints a value
in decimal. A decimal literal of more than 4,300 digits is refused with CPython's
message (NUM-04).

Consequences
------------

- The lexer keeps no runtime dependency (NFR-05), and code generation emits a literal's
  limbs as they are.
- Folding constants needs arithmetic, which ``Integer`` lacks; when the optimiser needs
  it, the type moves to a crate of its own with that arithmetic, under a later decision.
- A program that raises ``sys.set_int_max_str_digits`` cannot use longer decimal
  literals, as in CPython, which checks literals before the program runs.

Related requirements
--------------------

NUM-03, NUM-04, DAT-01, NFR-05.

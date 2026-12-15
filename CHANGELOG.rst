Changelog
=========

All notable changes to TyPy are recorded here. The format follows
`Keep a Changelog <https://keepachangelog.com/en/1.1.0/>`_, and versions follow
`semantic versioning <https://semver.org/spec/v2.0.0.html>`_.

Unreleased
----------

0.5.0 - 2026-12-15
------------------

TyPy 0.5 compiles typed programs into native programs for x86-64 Linux that run as
CPython 3.15 runs them: ``int``, ``float``, ``bool``, ``str`` and ``None`` values,
functions, ``if``, ``while`` and ``for`` over ``range``, and the traceback of an
uncaught exception. This section lists what changed since 0.5.0-alpha.1.

Added
~~~~~

- A module may read ``__name__``, a ``str`` that is ``'__main__'`` in the program
  ``typy`` builds, as ``python file.py`` sets it, so ``if __name__ == '__main__':``
  runs its body (STD-08). A module may bind it again to another ``str``.
- ``typy build --emit tokens`` writes the tokens of a source, one a line, with the
  names CPython's ``tokenize`` gives them and their byte offsets, and ``--emit ast`` its
  syntax tree in the dump the parser's oracle writes of CPython's ``ast`` (CLI-04).
- ``typy-lexer``: ``Tokens::text``. ``typy-parser``: ``dump``, the text of a syntax
  tree.
- A parameter may have a default that is a constant, an ``int``, a ``float``, a ``str``,
  a ``bool`` or ``None``, as in ``def greet(name: str, greeting: str = 'Hello')``, and
  a call may leave it out (EXP-16). A default of another type than its parameter's is
  ``TY2001``; one that is not a constant, such as ``-1`` or a call, is planned for 0.9
  (EXP-20).
- ``is`` and ``is not`` compare whether two values are one object (EXP-30): ``None``
  is ``None``, a value held without the heap is one object with another of its class
  and its bits, so ``0.0 is -0.0`` is ``False`` and a NaN is itself, and a ``str`` or a
  big ``int`` on the heap is one object only with itself. A chain may mix them with
  other comparisons, as ``a < b is not None``.
- A ``bool`` is accepted where an ``int`` or a ``float`` is declared, and keeps its
  class, as CPython keeps it: ``x: int = True`` prints ``True``, ``x + 1`` is ``2``,
  and ``x & x`` is ``True``. ``True if c else 3``, ``True and 7``, ``int(True)``,
  ``float(True)``, ``abs(True)``, ``min(True, 2)`` and ``range(True)`` give CPython's
  results.
- A ``bool`` is the ``int`` 0 or 1 in arithmetic, comparisons and indexes, as CPython
  takes it: ``True + 1`` is ``2``, ``-True`` is ``-1``, ``True < 2.5`` and
  ``'ab'[True]`` are ``True`` and ``'b'``, and ``&``, ``|`` and ``^`` of two ``bool``
  values give a ``bool``, ``True & False`` being ``False``. ``~`` of a ``bool``, which
  CPython 3.15 deprecates and 3.16 removes, is ``TY2002``, "bad operand type for unary
  ~: 'bool'", as 3.16 refuses it.
- An ``int`` is accepted where a ``float`` is declared, as the typing specification
  has it, and keeps its own class, as CPython keeps it (ADR-0015): ``x: float = 1``,
  ``f(2)`` for a ``float`` parameter, ``return 1`` from a function that returns a
  ``float``, ``1 if c else 2.5`` and ``min(1, 2.5)``. ``print(x)`` writes ``1``, ``x +
  y`` of two such places is an ``int``, ``x / y`` a ``float``, and each operation acts
  on the value's own class. A place that may hold either carries a tag; a program that
  never gives a ``float`` place an ``int`` is compiled as before. A ``bool`` where an
  ``int`` or a ``float`` is expected stays planned.
- ``==`` and ``!=`` compare values of any two classes, as CPython does when neither
  class's ``__eq__`` takes the other: by identity, so ``1.5 == None`` and ``1 == None``
  are ``False``, ``None == None`` is ``True``, and both operands are still evaluated.
  An ordering such as ``1 < None`` stays ``TY2002``, CPython's ``TypeError``.
- ``int(x)`` of a ``float`` is its whole part, cut toward zero and exact for any
  size, so ``int(-2.7)`` is ``-2`` and ``int(1e308)`` has all 309 digits. An infinity
  raises ``OverflowError: cannot convert float infinity to integer`` and a NaN
  ``ValueError: cannot convert float NaN to integer``.
- ``float()`` is 0.0, ``float(x)`` of a ``float`` is ``x``, ``float(n)`` of an ``int``
  is the nearest ``float``, raising ``OverflowError: int too large to convert to float``
  past the largest, and ``float(text)`` reads a ``str`` as CPython does: white space and
  Unicode digits, single underscores between digits, ``inf``, ``infinity`` and ``nan``
  in any case, and the nearest double, a tie to the even one. A text it does not read
  raises ``ValueError: could not convert string to float: 'x'``. ``float(None)`` is
  ``TY2001``, "no overload of float() takes these arguments".
- ``**`` raises a ``float`` to a power, or an ``int`` to a ``float`` power, where the
  result cannot be a ``complex``: an ``int`` exponent or a literal with no fraction,
  as in ``x ** 2`` and ``x ** -3.0``, or a base that is a literal of zero or more, as
  in ``2 ** x``. Its result has CPython's bits on the same machine, as TyPy computes
  ``pow`` as glibc does, with FMA on a CPU that has it and without on one that does
  not. Zero to a negative power raises ``ZeroDivisionError: zero to a negative
  power``, a result past the largest float ``OverflowError: (34, 'Numerical result out
  of range')``. Any other exponent, such as ``x ** 0.5``, is refused as planned for
  0.11, when a value may be a ``float`` or a ``complex``. ``n ** +2`` of an ``int`` is
  an ``int``, as ``n ** 2`` is.
- ``for`` runs its body for each ``int`` of ``range(stop)``, ``range(start, stop)``
  or ``range(start, stop, step)``, values of any size, binding its target to each in
  turn. Its ``else`` runs when the range is used up; ``break`` leaves without it and
  ``continue`` goes on to the next value. Assigning to the target, or to the variable
  the stop was read from, inside the body does not change the values the loop takes.
  The step is any ``int``, and a step of zero raises ``ValueError: range() arg 3 must
  not be zero``; a range used as a value, such as ``x = range(3)``, is refused as
  planned for 0.7. A ``for`` over a ``str`` is refused as planned
  for 0.6, and one over an ``int``, a ``bool`` or ``None`` is ``TY2002``, "'int' object
  is not iterable".
- The runtime carries the exception being raised: ``typy_raise`` sets its class and
  message, each frame it leaves adds its line with ``typy_traceback_add``, and an
  exception that reaches the program's end is written to standard error as CPython
  writes its traceback, ``Traceback (most recent call last):``, a ``File`` line for each
  frame and ``[Previous line repeated N more times]`` for a run of one place, then the
  exception's line, and the program exits with status 1.
- Every call of a function of the program may raise: its frame adds the call's line
  to the traceback, releases what it owns and passes the exception to its caller.
- ``<<`` and ``>>`` shift an ``int`` of any size, ``>>`` rounding towards negative
  infinity as Python does. A negative count raises ``ValueError: negative shift
  count``, and a left shift by 2^63 or more ``OverflowError: too many digits in
  integer``.
- Recursion that runs out of stack raises ``RecursionError: maximum recursion depth
  exceeded``, which the program reports with its traceback, rather than ending with a
  segmentation fault. The depth depends on the stack's size, about 100,000 calls of a
  small function on a stack of 8 MiB, not on CPython's limit of 1,000.
- ``str`` values: constants of any text, which variables, parameters and results
  hold and ``print`` writes, and ``print``'s ``sep`` and ``end`` given as ``str``.
- ``+`` joins two ``str`` values, and ``<``, ``<=``, ``>`` and ``>=`` order them by
  their code points; ``==`` and ``!=`` compare a ``str`` with a value of any class,
  which is never equal to it unless it is a ``str`` of the same code points.
- ``*`` repeats a ``str`` an ``int`` of times, on either side: a count of zero or less
  gives the empty text, and a count beyond a machine word or a result beyond one
  raises ``OverflowError`` with CPython's message.
- ``len`` counts the code points of a ``str``, and a ``str`` is true when it is not
  empty, in ``if``, ``while``, ``not``, ``and`` and ``or``, as ``str.__len__`` gives it.
- ``text[i]`` gives the code point of a ``str`` at an ``int`` index, from the end for a
  negative one, and raises ``IndexError: string index out of range`` outside the text.
  A subscript finds its class's ``__getitem__`` as an operator finds its method, so a
  class the stub gives ``__getitem__`` is indexed with no other change; a slice is
  refused as planned for 0.6.
- ``ord`` gives the code point of a ``str`` of one, and ``chr`` the ``str`` of a code
  point, with CPython's ``TypeError`` and ``ValueError``. A ``str`` may hold a lone
  surrogate, as ``'\ud800'`` or ``chr(0xD800)`` makes it, and writing one to standard
  output raises ``UnicodeEncodeError`` with CPython's message, as its UTF-8 cannot
  encode it.
- ``str()`` gives the empty text, and ``str(x)``, or ``str(object=x)``, the text of an
  ``int``, a ``bool``, ``None`` or a ``str`` as ``print`` writes it.
- ``float`` values: constants in every form Python writes them, such as ``1.``,
  ``.5``, ``1e-5`` and ``1_000.5``, which variables, parameters and results hold;
  ``-x``, ``+x`` and ``abs(x)`` of them; and their text, as ``print``, ``str()`` and
  ``repr()`` write it, in CPython's shortest digits (ADR-0053), such as ``0.1``,
  ``1e+16``, ``-0.0`` and ``inf``.
- ``+``, ``-``, ``*`` and ``/`` of two ``float`` values, rounded as IEEE 754 rounds,
  with ``ZeroDivisionError: division by zero`` for a divisor of zero; their
  comparisons, in which a NaN is equal to nothing; their truth, false only for a zero;
  and ``min`` and ``max`` of ``float`` values, which keep a NaN given first, as CPython
  does.
- An ``int`` and a ``float`` in ``+``, ``-``, ``*`` and ``/``, on either side: the
  ``int`` becomes the nearest double, a tie to the even one, and one past the largest
  double raises ``OverflowError: int too large to convert to float``. Compared, the two
  are taken exactly, so ``2**53 + 1 == 2.0**53`` is ``False`` and ``10**400 > 1e308``.
  ``**`` of a ``float``, ``float()``, and an ``int`` where a ``float`` is expected
  are refused as planned for 0.5.
- ``//`` and ``%`` of two ``float`` values, or of a ``float`` and an ``int``, as
  CPython gives them: the remainder takes the sign of the divisor, so ``-7.5 % 2.0``
  is ``0.5``; the floor quotient is the whole number nearest
  ``(x - x % y) / y``, so ``0.7 // 0.1`` is ``6.0``; a zero keeps its sign, as in
  ``-0.0 // 2.0``; and a divisor of zero raises ``ZeroDivisionError: division by
  zero``.
- ``int / int`` gives the ``float`` nearest the exact quotient, a tie to the even one,
  for ``int`` values of any size, as CPython does, with ``ZeroDivisionError: division
  by zero`` and ``OverflowError: integer division result too large for a float``.
- ``int(text)`` and ``int(text, base)`` read an ``int`` from a ``str`` as CPython
  does: white space around it, a sign, Unicode decimal digits such as ``'\u0661'``,
  single underscores between digits, and in base 0 the prefix ``0x``, ``0o`` or
  ``0b``. A text it does not read raises ``ValueError: invalid literal for int() with
  base 10: '12a'``, a base other than 0 and 2 to 36 raises ``ValueError``, and so do
  more than 4,300 digits in a base that is not a power of two.
- ``min`` and ``max`` take two ``str`` values or more, and give the first of the
  smallest or the largest by their code points. ``min`` and ``max`` of one iterable,
  such as ``min('abc')``, with or without ``default``, are refused as planned for 0.6,
  where they were a type error.
- ``bool()`` is ``False``, and ``bool(x)`` the truth of ``x``, as ``if x:`` reads it:
  through the ``__bool__`` of its class, or its ``__len__``, as for a ``str``.
- ``repr(x)`` gives the text of an ``int``, a ``bool`` or ``None``, and a ``str``
  between quotes with CPython's escapes: double quotes when it holds a single quote and
  no double one, ``\\``, ``\'``, ``\t``, ``\n`` and ``\r``, and ``\xhh``, ``\uhhhh``
  or ``\Uhhhhhhhh`` for a code point CPython 3.15 does not print, a lone surrogate
  among them. What is printable comes from CPython's Unicode 17.0.0 data, and the
  ``repr`` of every code point is checked against CPython's.
- ``//`` and ``%`` divide an ``int`` of any size by another, rounding towards negative
  infinity, so the remainder takes the divisor's sign, as Python does; a divisor of
  zero raises ``ZeroDivisionError: division by zero``.
- The conformance suite compares a program that raises with CPython's run: its
  exit status, its output and its traceback, less the source lines CPython quotes.
- ``typy-ir``: ``Terminator::Raise`` raises a new exception of a built-in class, and
  ``Instruction::StrLen``, ``Instruction::StrConcat`` and ``Instruction::StrCompare``
  count, join and compare ``str`` values.
- ``typy-ir``: ``Terminator::Raising`` takes its ``operands`` as a list, as many as its
  ``RaisingOperation`` takes, and ``RaisingOperation::operands`` gives their types.
- ``typy-ir``: ``Terminator::Raising`` with a ``RaisingOperation``, such as
  ``int.lshift``, ``int.rshift``, ``int.floordiv``, ``int.mod``, ``str.repeat`` or
  ``str.getitem``, is an
  operation that may raise; the operation gives the types of its operands and its
  result.

Changed
~~~~~~~

- The conformance suite keeps CPython's instruction count of each program beside this
  machine's figures and reuses it while the program's text and the interpreter are
  unchanged (ADR-0054), so a full run takes about a minute instead of about four, with
  every check still made.
- The runtime's archive is built as one codegen unit, so a program's size moves with
  the runtime code it links and the constants the runtime shares, not with how an
  edit repartitions the crate. A program is 4 KiB smaller, and ``int()`` of a ``str``
  reads each ASCII character without a call.
- ``typy-check``: ``Function::default``, the default of a parameter.
- ``typy-check``: ``ExprKind::Chain`` takes a ``Link`` for each pair of neighbours,
  ``Link::Method`` with the method and whether it is reflected, which the pair was, or
  ``Link::Identity`` for ``is`` and ``is not``. ``typy-ir``: ``Instruction::Identical``
  and ``FunctionBuilder::identical``.
- ``typy-ir``: ``Instruction::IntFromBool`` and ``FunctionBuilder::int_from_bool``,
  ``int.from_bool``, the ``int`` 0 or 1 of a ``bool``.
- ``typy-ir``: ``IntBinaryOperation::Pow``, ``int.pow``, an ``int`` to the power of one
  of zero or more. ``typy-types``: ``TypeTable::class_named``.
- ``typy-ir``: ``Ty::Union``, a value of one of its members told apart by a tag, with
  ``Ty::members`` and ``Ty::counted``; ``Instruction::UnionWrap`` and
  ``FunctionBuilder::union_wrap``, which make one, and ``Terminator::Match``, which goes
  to the arm of its member. A ``float`` place an ``int`` reaches will hold one
  (ADR-0015).
- ``typy-ir``: ``Terminator::Call``, which may raise, takes the place of
  ``Instruction::Call`` and ``FunctionBuilder::call``; its ``ok`` block takes the
  result as its first parameter. ``Terminator::Propagate`` passes an exception to the
  caller, and ``Module::set_source`` names the source a traceback writes.
- ``typy_lower::lower`` takes the path and the text of the source as well as the
  checked module, for the line of each call.
- ``typy-ir``: ``IntComparison`` is now ``Comparison``, as ``str`` values are compared
  too; ``IntComparison`` stays a deprecated alias of it until 0.6.
- Writing an ``int`` in decimal makes one allocation fewer for a value beyond 63 bits,
  as its digits go straight into the new ``str``.
- ``typy-ir``: ``Ty::Float``, ``Instruction::ConstFloat``, ``Instruction::FloatBinary``
  with ``FloatBinaryOperation``, ``Instruction::FloatCompare``,
  ``Instruction::FloatIntCompare``, ``Instruction::FloatUnary`` with
  ``FloatUnaryOperation``, ``RaisingOperation::FloatTruediv``,
  ``RaisingOperation::FloatFromInt``, ``RaisingOperation::IntTruediv``,
  ``Instruction::StrFromFloat``, and
  ``FunctionBuilder::ty``, the type of a value the builder defined. The verifier
  refuses a ``retain`` or a ``release`` of a value of a type that holds no reference,
  and the lowering no longer makes one for a ``bool``.
- ``//`` and ``%`` of two ``int`` values that fit in 63 bits divide inline, without a
  call of the runtime: ``x % p`` takes about 20 instructions where it took about 300.

Deprecated
~~~~~~~~~~

- ``typy-ir``: ``Instruction::StrFromInt`` and ``FunctionBuilder::str_from_int``,
  which write every digit of an ``int``; use ``Terminator::Raising`` with
  ``RaisingOperation::StrFromInt``, which raises ``ValueError`` past 4,300 digits as
  ``str()`` does. They keep working until 0.6.

Fixed
~~~~~

- A feature refused as planned names the release its requirement plans: ``object()``
  0.11, a variable of ``T | None`` 0.6, of another union of classes 0.8, and the truth
  of a class with neither ``__bool__`` nor ``__len__`` that class's release, where
  each said 0.5.
- The conformance suite runs the build that counts in ``/`` with an empty environment,
  three times, and takes the least peak resident memory of the three (ADR-0056), so
  recording and checking place its stack alike, and its peak no longer moves past the
  8 KiB it may.
- A variable whose assignment is refused because a ``bool`` goes where an ``int`` is
  expected is no longer reported a second time as not defined where it is read.

- ``print``, ``str()`` and ``repr()`` of an ``int`` of more than 4,300 decimal digits
  raise ``ValueError: Exceeds the limit (4300 digits) for integer string conversion;
  use sys.set_int_max_str_digits() to increase the limit``, as CPython does, where
  0.5.0-alpha.1 wrote every digit (DAT-24).

0.5.0-alpha.1 - 2026-12-08
--------------------------

This pre-release of 0.5 compiles its first programs: ``int``, ``bool`` and ``None``
values, functions, ``if`` and ``while``. ``for``, exceptions, ``float`` and
``str`` values follow before 0.5.0.

Added
~~~~~

- Each release on GitHub carries the TyPy home for x86-64 Linux, the ``typy``
  command with its runtime, as a tarball with its SHA-256 and a provenance
  attestation signed through Sigstore, which ``gh attestation verify`` checks.

- ``typy-diagnostics`` reports what is wrong with a program: each diagnostic has a
  stable code, such as ``TY2003``, a sentence, the place it points at, labels on
  other places, and a help, which shows the corrected line when the fix is certain.
  ``render`` writes it as a terminal shows it, with the line and the column counted
  in code points. A diagnostic about no place in the source, such as a missing tool,
  is made with ``Diagnostic::error_without_place`` and written as its header alone. ``TY1002`` and ``TY1003`` report a source that cannot be read and an
  output that cannot be written; the ``TY8`` family reports a broken installation,
  such as a TyPy home without the runtime archive (``TY8001``) or a linker driver that
  is not installed (``TY8002``).
- ``typy-types`` holds the types of a program: every value has a class, and a type
  names the classes a value may have. A ``bool`` goes where an ``int`` is expected
  and an ``int`` where a ``float`` is, as the typing specification has it, and
  ``display`` writes a type as Python writes it, such as ``int | None``.
- ``typy-stdlib`` holds the built-ins as typed Python, ``builtins.pyi``, and
  ``typy-check`` reads them with ``Builtins::load``: the built-in classes, with their
  methods, and the built-in functions, with their overloads.
- ``check_module`` checks a module and gives its typed tree, or every diagnostic it
  finds: an operator as the method Python calls, its reflected method included, and
  a call's arguments matched to parameters with CPython's messages, such as
  ``f() missing 1 required positional argument: 'x'``. A feature not yet supported
  is refused with ``TY7000``, naming the release that plans it. Module variables are
  bound by assignment, annotated assignment and augmented assignment, each one's type
  fixed at its first binding: another type is ``TY2005``, and a read before the module
  assigns it ``TY2007``. ``check_module`` takes the module's symbol table from
  ``typy-resolve``. Functions take annotated parameters, positional-only,
  positional or keyword, and keyword-only, return a value of their declared type,
  and keep their own locals; a call matches its arguments with CPython's rules, and a
  call the module makes before what the function reaches is bound is ``TY2007``.
  ``True``, ``False`` and ``None`` are values, which variables, parameters and results
  hold and ``print`` writes. ``-`` subtracts and ``*`` multiplies two ``int`` values of
  any size, as ``+`` adds them, and ``&``, ``|`` and ``^`` combine their bits, a
  negative value read in two's complement as Python reads it. ``-x``, ``+x`` and ``~x``
  negate, keep and invert an ``int``; an operand whose class has no such method is
  ``TY2002`` with CPython's message, such as ``bad operand type for unary -: 'NoneType'``.
  ``if``, ``elif`` and ``else`` run the branch their test's truth chooses: an ``int``
  is true when it is not zero, a ``bool`` is its own truth, and ``None`` is false; the
  truth of a ``str`` is planned. After the statement, a variable counts as assigned
  only when every branch that reaches its end assigns it, and a function declared to
  return a value must return on every path (``TY2008``). ``pass`` does nothing.
  ``while`` runs its body as long as its test is true, then its ``else``; ``break``
  leaves the loop without the ``else`` and ``continue`` goes back to the test. After a
  loop, a variable counts as assigned when every way out of it assigns it, and after
  ``while True:`` only its ``break`` statements count. ``not x`` is the other
  ``bool`` than the truth of ``x``. ``a if c else b`` gives ``a`` or ``b`` by the
  truth of ``c``; branches of different types, such as ``1 if c else None``, are
  refused as planned until values of their joined type are. ``a and b`` and ``a or
  b`` give the operand whose truth decides, as values when their operands share a
  type, and in a test of ``if``, ``while`` or ``not`` for operands of any types. A
  chain of comparisons, such as ``0 <= i < n``, evaluates each operand once and stops
  at the first comparison that is false.
  ``int()`` is 0 and ``int(x)`` of an ``int`` is ``x``: a call of a built-in class
  calls its ``__new__``, and one TyPy does not provide yet, such as ``int`` of a
  ``str``, ``bool()`` or ``str()``, is refused as planned.
  ``abs`` gives the absolute value of an ``int`` of any size, and ``min`` and ``max``
  the smallest and the largest of two or more ``int`` values, keeping the first of
  equal ones; ``key=None`` is accepted, and a ``key`` function is refused as planned.
  ``x ** n`` raises an ``int`` of any size to a non-negative integer literal ``n``;
  any other exponent, which CPython may answer with a ``float``, is refused as planned.
  ``==``, ``!=``, ``<``, ``<=``, ``>`` and ``>=`` compare two ``int`` values of any
  size and give a ``bool``; ordering values no method orders, such as ``1 < None``, is
  ``TY2002`` with CPython's message, and a chain such as ``a < b < c``, ``is`` and
  ``in`` are refused as planned.
  An operator TyPy does not provide yet for its operands, such as ``/`` on two
  ``int`` values or ``+`` on two ``str`` values, is refused as planned, and so is a
  call of a built-in function that only a later release takes, such as ``min`` of two
  ``str`` values; the built-ins' stub declares each with ``@planned`` and its release.
  One that CPython also refuses, such as ``None / None`` or ``'a' + 1``, is
  ``TY2002``.
  A built-in of Python that TyPy does not provide yet, such
  as ``len``, is refused as planned with the release that plans it, rather than as a
  name Python does not define.
- ``typy-ir`` holds TyIR, the typed intermediate representation between the checker
  and code generation: a ``FunctionBuilder`` makes its functions, ``verify`` reports
  each rule a module breaks, and ``Module::text`` writes it as ``--emit=tyir`` will.
  A module's ``Global``\ s hold its variables, which ``global.load``, ``global.store``
  and ``global.clear`` read, set and free, and ``retain`` adds a reference. A function
  takes parameters, and ``call`` calls a function of the module with its arguments.
  A ``Bool`` is ``const.bool`` and ``str.from_bool`` gives its text. ``IntBinary``
  holds the operations on two ``int`` values that cannot raise, each an
  ``IntBinaryOperation``, such as ``int.add``, ``int.mul`` and ``int.xor``, and
  ``IntUnary`` those on one, ``int.neg``, ``int.invert`` and ``int.abs``;
  ``int.min`` and ``int.max`` give one of two values. A function has blocks, added
  with ``FunctionBuilder::add_block``, each with parameters in place of phi nodes, and
  ``jump`` and ``branch`` go from one to another; ``verify`` checks that each use is
  dominated by its definition and that each jump gives its block's parameters.
  ``int.truth`` tells whether an ``int`` is not zero, and ``bool.not`` turns a
  ``bool``. ``IntCompare`` compares
  two ``int`` values into a ``Bool``, each comparison an ``IntComparison``, such as
  ``int.lt``.
- ``typy-lower`` lowers a checked module into TyIR with ``lower``: each value it makes
  released once used, and ``print`` as the ``str`` of each value written with its
  separator and end.
- ``typy-runtime`` is the code linked into every compiled program, built with
  ``make archive`` into a static archive: an ``int`` of any size, inline when it fits
  in 63 bits; a ``str`` of 16 bytes, inline up to 15 bytes; standard output buffered
  as CPython buffers it; and an allocator that keeps each small object within one cache
  line. Built with ``leak-check``, the runtime reports the allocations a program made,
  the most heap bytes it held and its peak resident memory, and counts nothing
  otherwise.
- ``typy-codegen`` compiles a TyIR module with LLVM 19 for x86-64 Linux with
  ``compile``: the object file, the assembly or the LLVM IR, in the modes ``Debug``,
  ``Release`` and ``ReleaseSmall``. An operation on two ints that fit in 63 bits takes no
  call of the runtime unless its result does not fit, and a large ``int`` or long ``str`` constant is compiled into the
  program, never allocated.
- ``typy-build`` links an object file with the runtime into a static program through
  musl's ``musl-gcc``: ``Home::locate`` finds the TyPy home from ``TYPY_HOME`` or
  from where ``typy`` is installed, and ``link`` writes the program to its path at
  once, so a failed link leaves the old file in place. The linker gets ``PATH`` alone
  from the environment, so the same object always links to the same program.
- ``typy-driver`` runs the compiler for a ``Request``: it reads the source, runs the
  phases up to the stage asked for, and writes the typed tree, TyIR, LLVM IR, the
  assembly, the object file or the program, each file written whole at once. ``run``
  returns every diagnostic and the exit status they make, and a panic in any phase is
  reported as ``TY9000`` rather than ending the process.
- The ``typy`` command: ``typy build FILE`` writes a program, or with ``--emit`` the
  typed tree, TyIR, LLVM IR, the assembly or the object file; ``typy run FILE``
  builds the program in a temporary folder and runs it; ``typy check FILE`` reports
  every diagnostic. ``--release`` and ``--release-small`` choose the mode, and the
  exit status is 0, 1 for a program with errors, 2 for a wrong use and 101 for an
  internal error. ``make -C crates/typy-cli home`` builds it into ``build/home``.
- The conformance suite builds each program in every mode and checks it against
  CPython 3.15: its output, its errors and its exit status, that it frees what it
  allocates, and that two builds are the same bytes. It also holds each program to its
  recorded figures: its allocations and peak heap bytes exactly, committed beside it,
  and the instructions Valgrind counts, its size and its peak memory within 5 percent of
  the machine's last recording, and a release build to fewer instructions than CPython
  executes.
- The conformance suite holds each built-in class to every member CPython 3.15 gives
  it: ``crates/typy-conformance/surfaces/int.txt`` and a table for ``object``,
  ``bool``, ``str`` and ``NoneType`` mark each member as run by a program of the suite
  or planned, with a line of Python that CPython runs and ``typy check`` refuses with
  ``TY7000``. A member TyPy starts to accept fails the suite until its row names a
  program that runs it.

0.4.0 - 2026-12-05
------------------

Added
~~~~~

- The resolver, ``typy-resolve``, starts with ``mangle``, which gives a private
  name used in a class as CPython reads it: ``__balance`` in ``class Account`` is
  ``_Account__balance``, and a name that ends with ``__`` or holds a dot is kept.
- ``SymbolTable``, ``Table``, ``TableKind`` and ``Symbol`` hold the tables of a
  module: each block's kind, name, parameters, names and inner blocks. ``Scope`` is
  one of the five scopes a name resolves to.
- ``Symbol`` answers what its block does with the name, as the ``Symbol`` of
  Python's ``symtable`` module does: ``is_parameter()``, ``is_assigned()``,
  ``is_referenced()``, ``is_imported()``, ``is_annotated()``,
  ``is_declared_global()``, ``is_nonlocal()``, ``is_type_parameter()``,
  ``is_comprehension_variable()``, ``is_comprehension_cell()`` and
  ``is_free_in_class()``.
- ``resolve_module(module, source)`` gives the symbol table of a parsed module as
  CPython's ``symtable`` module gives it: each name's scope and what its block does
  with it, the cells and free names of nested functions, and list, set and dict
  comprehensions inlined into the block around them. A module CPython's compiler
  refuses after parsing gets its first error, with CPython's message and place,
  such as ``no binding for nonlocal 'x' found``, ``'break' outside loop``,
  ``keyword argument repeated: k`` or ``mapping pattern checks duplicate key
  (1.0)``.
- ``Text::repr`` writes a ``str`` value as Python's ``repr`` writes it, with
  CPython's choice of quotes and its escapes of characters it does not print.
- ``SyntaxError::new`` is public, so a pass after the parser reports its errors as
  the parser's, with CPython's message, class and place.
- ``ErrorClass::RecursionError`` is the class of a source nested deeper than the
  compiler goes after parsing, which CPython reports as ``RecursionError: maximum
  recursion depth exceeded during compilation``.
- ``SyntaxError::place`` returns the place of an error, or ``None`` for one CPython
  places nowhere, which ``SyntaxError::without_place`` builds; and
  ``ErrorClass::UnicodeEncodeError`` is the class of a docstring holding a lone
  surrogate, an error without a place.
- The resolver reads 26 MiB of source a second in a release build, parsing not
  included.

Deprecated
~~~~~~~~~~

- ``SyntaxError::span`` is deprecated and is removed in 0.5.0: call
  ``SyntaxError::place``, which is ``None`` for an error without a place, where
  ``span`` gives an empty span at offset 0.

0.3.0 - 2026-12-05
------------------

0.3.0 is 0.3.0-rc.2 without change: the parser of Python 3.15, as the sections of
its two release candidates describe.

0.3.0-rc.2 - 2026-12-02
-----------------------

Fixed
~~~~~

- A variable whose assignment is refused because a ``bool`` goes where an ``int`` is
  expected is no longer reported a second time as not defined where it is read.

- A syntax tree of any depth drops on any stack. The tree of a chain such as
  ``a + a + ... + a`` of 40,000 terms aborted the process with a stack overflow
  when it was dropped on a thread with a stack of 2 MiB.

0.3.0-rc.1 - 2026-12-01
-----------------------

Added
~~~~~

- The parser, ``typy-parser``, reads Python 3.15 source into the syntax tree of
  CPython 3.15's ``ast.parse``: the same nodes, fields, values and places, across
  CPython's standard library and its own sources. ``parse_module`` returns the
  tree, or the first syntax error with CPython's message, class and place, chosen
  among several errors as CPython chooses it.
- ``ParseOptions::with_type_comments`` parses type comments as
  ``ast.parse(..., type_comments=True)`` does.
- A source nested as deep as CPython's parser accepts parses, and a deeper one is
  refused with CPython's ``MemoryError`` message.
- A module whose future imports name a feature CPython does not know is refused
  with CPython's error, and a name that NFKC makes ``None``, ``True`` or ``False``
  with CPython's ``ValueError``.
- The parser reads 5 MiB of source a second in a release build, lexing included.
- ``Text.append`` joins two ``str`` values as Python joins them: a surrogate at
  the end of one and a surrogate at the start of the other stay two code points.
- ``interpolated_pieces`` gives the pieces CPython's tokenizer reads the literal
  text of an f-string or a t-string in.

Changed
~~~~~~~

- ``TokenKind``, ``DiagnosticKind``, ``DiagnosticClass``, ``Keyword``,
  ``SoftKeyword``, ``Operator``, ``InterpolatedKind``, ``EscapeProblem`` and
  ``SourceError`` are non-exhaustive, as a new version of CPython can add to them:
  a ``match`` on one needs a wildcard arm. The migration notes show one.

Fixed
~~~~~

- A variable whose assignment is refused because a ``bool`` goes where an ``int`` is
  expected is no longer reported a second time as not defined where it is read.

- ``decode_interpolated_text`` ends a piece after a ``\N{...}`` escape, as CPython
  does, so an error after one is placed at its own piece and its message counts
  positions from that piece's start. An error in a piece that ends in ``{{`` or
  ``}}`` is placed over both braces.

0.2.0 - 2026-12-01
------------------

Added
~~~~~

- Each lexical error and warning carries CPython's column as well as its line,
  and an error in a literal's value follows every other lexical error, as
  CPython reports it after its tokenizer's.
- ``normalize_name`` gives a name in NFKC, as CPython normalizes a name with a
  non-ASCII character, so two spellings of one name compare equal.
- ``decode_number`` gives the value of a numeric literal: an ``Integer`` of any
  size, a float rounded as CPython rounds it, or an imaginary number. A decimal
  integer literal of more than 4300 digits is refused with CPython's message.
- ``decode_string`` gives the value of a string or bytes literal, and
  ``decode_interpolated_text`` that of the literal text of an f-string or a
  t-string, with CPython's escapes, ``\N{...}`` names of Unicode 17.0.0 and their
  aliases included. A ``str`` value is a ``Text``, which keeps surrogates as
  CPython does. The lexer warns about an invalid escape, and refuses an escape
  CPython's codecs refuse and a non-ASCII character in a bytes literal, with
  CPython's messages.

0.1.0 - 2026-12-01
------------------

Added
~~~~~

- The lexer, ``typy-lexer``, reads Python 3.15 source into the tokens of CPython
  3.15's ``tokenize``: names and keywords, numbers, strings, f-strings and
  t-strings, operators, comments, newlines, indentation and the end of the input.
  A run of an f-string's literal text is one token that keeps ``{{`` and ``}}``.
- Each lexical error and warning carries CPython's message, exception class and
  line, and lexing goes on after it.
- ``CommentKind`` tells type comments and type ignores apart from other comments,
  and gives the text a type checker reads.
- ``SoftKeyword`` tells whether a name is ``match``, ``case``, ``_``, ``type`` or
  ``lazy``.
- ``LineIndex`` gives the line, and the column in characters, of an offset.

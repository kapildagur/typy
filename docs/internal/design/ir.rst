Detailed design of TyIR and its lowering
========================================

.. list-table::
   :widths: 25 75

   * - Document
     - Detailed design of TyIR and its lowering
   * - Version
     - 0.48
   * - Status
     - Draft
   * - Owner
     - TyPy contributors
   * - Last updated
     - 2026-12-13

1. Purpose and scope
--------------------

This document describes the crates ``typy-ir`` and ``typy-lower`` in release 0.5:
TyIR, the typed intermediate representation in static single assignment form between
the checker and the code generator, its verifier and its text form, and the lowering
of the checker's typed tree into it. It builds on the
:doc:`checker's design <check>`, whose ``TypedModule`` is its input, and follows
ADR-0015, :doc:`ADR-0036 <../decisions/0036-hold-scalars-short-strings-and-small-tuples-without-the-heap>`
and :doc:`ADR-0041 <../decisions/0041-carry-exceptions-by-error-return>`.
The layout of each type in memory and the runtime's functions are the runtime's
design; this document fixes what TyIR says of them.

Its requirements are the ones TyIR carries for the checker's features of 0.5: the
evaluation order of EXP-01, the exceptions of EXP-03, EXP-05 and FUN-02, the reference
counts of MEM-01 and NFR-17, the ``tyir`` stage of ``--emit`` (CLI-04) and the
determinism of NFR-11. ``typy-optimize``, which removes reference counts and
allocations TyIR proves unneeded, is planned with MEM-04 and MEM-09 for 0.6; in 0.5
the lowering's TyIR goes straight to the code generator.

2. Package layout
-----------------

.. list-table::
   :header-rows: 1
   :widths: 35 65

   * - Path
     - Holds
   * - ``crates/typy-ir/src/module.rs``
     - ``Module``, ``Function``, ``Global`` and ``StaticText``
   * - ``crates/typy-ir/src/types.rs``
     - ``Ty``, the types of TyIR values
   * - ``crates/typy-ir/src/instructions.rs``, ``src/instructions/``
     - ``Instruction`` and ``Terminator``, one module for each family of operations
   * - ``crates/typy-ir/src/builder.rs``
     - ``FunctionBuilder``, which numbers values and blocks as it adds them
   * - ``crates/typy-ir/src/verify.rs``, ``src/verify/``
     - The verifier of section 6
   * - ``crates/typy-ir/src/text.rs``
     - The text form of section 7
   * - ``crates/typy-lower/src/representation.rs``
     - Where an ``int`` reaches a ``float`` place, and the TyIR type of each place
   * - ``crates/typy-lower/src/functions.rs``, ``src/statements.rs``,
       ``src/expressions.rs``, ``src/expressions/``
     - The lowering of each node of the typed tree
   * - ``crates/typy-lower/src/builtins.rs``, ``src/builtins/``
     - The operation or runtime function each built-in method, in ``methods``, each
       built-in function, in ``functions``, and each call of a built-in class, in
       ``classes``, lowers to, found in a table by class and name, so a built-in
       the stubs add before the lowering implements it fails loudly in the tests
   * - ``crates/typy-lower/src/lowerer.rs``
     - ``Lowerer``, the state of a lowering: the module's types and the function's
       builder
   * - ``crates/typy-lower/src/ownership.rs``
     - The references a frame owns, and their release on each path out

``typy-ir`` depends on ``typy-lexer`` alone, whose ``Integer`` holds an ``int``
constant as code generation emits it (ADR-0021). ``typy-lower`` depends on
``typy-ir``, ``typy-types`` and ``typy-check``.

3. Public API
-------------

.. list-table::
   :header-rows: 1
   :widths: 35 65

   * - Name
     - What it is
   * - ``typy_ir::{Module, Function, Block, BlockId, Value, Ty, Instruction,
       IntBinaryOperation, IntUnaryOperation, FloatBinaryOperation, FloatUnaryOperation, Comparison,
       RaisingOperation, Terminator, Successor, RuntimeFunction, FunctionBuilder}``
     - The representation of sections 4 and 5; a ``FunctionBuilder`` adds each
       instruction and numbers the value it defines, so each value is defined once.
       ``IntComparison``, the name ``Comparison`` had in 0.5.0-alpha.1, is a
       deprecated alias of it until 0.6. The instruction ``StrFromInt`` and
       ``FunctionBuilder::str_from_int``, which write every digit of an ``int``, are
       deprecated until 0.6 too, for the raising operation ``str.from_int``
   * - ``typy_ir::verify(&Module)``
     - A line for every rule of section 6 the module breaks, naming the function,
       the block and the instruction, or none
   * - ``Module::text()``
     - The text ``--emit=tyir`` writes (section 7)
   * - ``typy_lower::lower(&TypedModule, path, text)``
     - The TyIR of a checked module whose source, at ``path``, is ``text``, which the
       verifier accepts; a module it refuses is an internal error of the compiler
       (``TY9000``)

4. Values and types
-------------------

A ``Module`` holds functions, globals and static texts. Each ``Function`` has
parameters, a return type and blocks; each block has parameters, its instructions and
one terminator. Block parameters take the place of phi nodes, so each value is defined
once and a value that differs by path enters a block as its parameter.

``Ty`` gives each value its representation, which the runtime's design lays out
(ADR-0036):

.. list-table::
   :header-rows: 1
   :widths: 25 75

   * - ``Ty``
     - Value
   * - ``Int``
     - A Python ``int``: inline when it fits in 63 bits, else a reference to its limbs
       on the heap (DAT-01)
   * - ``Float``
     - An IEEE 754 double
   * - ``Bool``
     - ``True`` or ``False``
   * - ``None``
     - ``None``, which takes no storage
   * - ``Str``
     - A ``str`` of 16 bytes: its text inline, or a reference to its text on the heap
   * - ``Union(members)``
     - One of the member types and which one it is, for a value of a union type and
       for a ``float`` place an ``int`` reaches (section 8.1): two words, the tag, the
       index of the member, and the payload, an ``Int``'s word, a ``Float``'s bits, a
       ``Bool`` widened, or 0 for ``None``. Each member takes a word or none, and two
       members at least, apart; a ``Str`` member, of two words, is planned for 0.6
   * - ``Machine(width)``
     - An integer of 1 to 64 bits of the machine, for counters, lengths and tags

A value of ``Int``, ``Str`` or a union holding either may hold a reference to the
heap, and only these take ``retain`` and ``release`` (section 5.4).

5. Instructions
---------------

The enums of TyIR, as those of the typed tree, are exhaustive, so an instruction a
release adds fails to compile wherever the code generator does not handle it yet.

5.1 Operations
~~~~~~~~~~~~~~

Each operation names its family and its operation, such as ``int.add`` or
``float.truediv``, and takes operands of fixed types. The operations of a family that
take the same operands and cannot raise are one instruction with the operation as a
field, so the verifier, the text form and the code generator treat them alike:
``IntBinary`` with an ``IntBinaryOperation``, such as ``int.add``; ``IntUnary``
with an ``IntUnaryOperation``, ``int.neg``, ``int.invert`` or ``int.abs``; and
``IntCompare`` with a ``Comparison``, ``int.eq``, ``int.ne``, ``int.lt``,
``int.le``, ``int.gt`` or ``int.ge``, which gives a ``Bool``; and ``IntTruth``,
``int.truth``,
whether an ``int`` is not zero, which is one test of its word, as a big integer is
never zero; and ``IntFromBool``, ``int.from_bool``, the inline ``int`` 0 or 1 of a
``bool``, which a ``bool`` operand of a method of ``int``, ``float`` or ``str`` becomes
(DAT-19), and ``&``, ``|`` and ``^`` of two ``bool`` values the truth of the ``int``
operation. ``Identical``, ``identical``, is whether two values of one type are one
object, a ``Bool``: the same words, the bits of a ``Float`` and the bit of a ``Bool``,
so ``0.0 is -0.0`` is false and a NaN is itself; ``is`` lowers to it, two values whose
types share a member made that union first, and two of classes neither derived from
the other to ``False`` (EXP-30). ``BoolNot``, ``bool.not``, is the other ``bool``, as ``not`` gives it.
``ConstFloat``, ``const.float``, holds a double by its bits, so a NaN keeps its own;
``FloatBinary`` with a ``FloatBinaryOperation``, ``float.add``, ``float.sub`` or
``float.mul``, rounds to the nearest double; ``FloatCompare`` with a ``Comparison``,
such as ``float.lt``, gives a ``Bool``, false of a NaN but for ``float.ne``, as Python
compares; ``FloatIntCompare``, such as ``float.lt_int``, compares a ``float`` with an
``int`` exactly, with no conversion; ``FloatUnary`` with a ``FloatUnaryOperation``, ``float.neg`` or
``float.abs``, turns or clears its sign; and ``StrFromFloat``, ``str.from_float``, is
the text ``repr()`` writes of it, a new ``str`` the frame owns (ADR-0053).
The operations on two values that may raise are one terminator, ``Raising``, with a
``RaisingOperation``, which names its family and gives the types of its operands and
its result: ``int.lshift``, ``int.rshift``, ``int.floordiv`` and ``int.mod``;
``str.repeat``, ``str.getitem`` and ``str.to_int`` of a ``str`` and an ``int``;
``str.ord`` and ``str.to_float`` of a ``str``, the latter ``float()`` of a text, which
raises ``ValueError``; ``str.chr`` and ``str.from_int`` of an ``int``, the latter
the text ``str()`` writes, which raises ``ValueError`` past 4,300 digits;
``float.truediv``, ``float.floordiv`` and ``float.mod`` of two ``float`` values, which
raise ``ZeroDivisionError`` for a divisor of zero; ``float.pow``, which raises
``ZeroDivisionError`` for zero to a negative power and ``OverflowError`` past the
largest double; ``int.truediv`` of two ``int`` values, the ``float`` nearest the exact
quotient, which raises ``ZeroDivisionError`` and ``OverflowError``; ``float.from_int``, the ``float`` nearest an ``int``, which raises
``OverflowError`` past the largest double; ``int.from_float``, ``int()`` of a
``float``, its whole part, which raises ``OverflowError`` for an infinity and
``ValueError`` for a NaN; and
``str.write`` of a ``str``, which gives no value. The ``ok`` block takes the result as its first parameter, unless the result is
``None`` (section 5.2). The operations on ``str`` values that cannot raise are
``StrLen``, ``str.len``, the number of its code points, ``StrRepr``, ``str.repr``, the
text ``repr()`` writes for it, ``StrConcat``, ``str.concat``, and ``StrCompare`` with a
``Comparison``, such as ``str.lt``.
``+x`` on an ``int`` is
``x`` itself, as in CPython, so it lowers to no instruction. Families in 0.5:

.. list-table::
   :header-rows: 1
   :widths: 25 75

   * - Family
     - Operations
   * - ``const``
     - ``int``, ``float``, ``bool``, ``none``, ``str`` and ``complex`` constants; a
       large ``int`` and a long ``str`` refer to a static text or limbs of the module,
       which are never freed
   * - ``int``
     - Arithmetic, bitwise operations, shifts, comparisons, ``truth`` and
       ``to_float``
   * - ``bool``
     - ``not``
   * - ``float``
     - ``neg``, ``abs``, arithmetic, comparisons and ``to_complex``
   * - ``str``
     - ``len``, ``getitem``, ``concat``, ``repr``, comparisons, and ``from`` each
       type, as ``str()`` and ``repr()`` write it
   * - ``complex``
     - Equality, truth and ``to_str``
   * - ``union``
     - ``wrap`` a member into a union, which then holds its reference; a ``match``
       takes it apart (section 5.2). ``retain`` and ``release`` of a union act on the
       member its tag names, when that member holds a reference
   * - ``global``
     - ``load`` and ``store`` of a module variable, ``clear``, which releases its value
       and unsets it, and ``is_set``
   * - ``rc``
     - ``retain`` and ``release``

An operation that can raise, such as ``int.floordiv`` by zero or ``str.getitem``
past the end, is a terminator (section 5.2). An allocation that fails ends the program
with ``MemoryError``, as no handler exists before 0.7, so ``int.add`` and the other
operations that may allocate are plain instructions.

5.2 Terminators
~~~~~~~~~~~~~~~

.. list-table::
   :header-rows: 1
   :widths: 30 70

   * - Terminator
     - Effect
   * - ``jump b(args)``
     - Go to block ``b`` with its parameters
   * - ``branch v, b1(args), b2(args)``
     - Go to ``b1`` when ``v`` is true, else to ``b2``
   * - ``match v, b1(args), b2(args), ...``
     - Go to the arm of the member of the union ``v`` its tag names, one arm for each
       member in order, to blocks apart, each block taking the member, which borrows
       the union's reference, as its first parameter, but for ``None``
   * - ``return v``
     - Return ``v``, owned by the caller
   * - ``call @f(args) line N, ok b1(args), error b2(args)``
     - Call a function of the module; ``b1`` takes its result as its first parameter,
       then the arguments, and ``b2`` runs when the call raised, its frame adding line
       ``N`` to the traceback
   * - ``int.OP l, r line N, ok b1(args), error b2(args)``
     - An operation on two ``int`` values that can raise, such as ``int.lshift``;
       ``b1`` takes its result as its first parameter, and ``b2`` runs when it
       raised, its frame adding line ``N`` to the traceback
   * - ``raise CLASS "message" line N, error b(args)``
     - Raise a new exception of a built-in class, such as ``ValueError``, and go to
       ``b``, the frame adding line ``N`` to the traceback
   * - ``propagate``
     - Return the exception being raised to the caller (ADR-0041)
   * - ``unreachable``
     - A path the checker proved never taken

Every function can raise ``RecursionError``, as the code generator checks the stack at
each function's entry (FUN-02), so every call of a function of the module is the
terminator ``call``: its arguments,
which the callee borrows, and its result, which the caller owns, given to the ``ok``
block, or none for a function that returns ``None``. The line is the source's line the
call is written on, which the traceback writes with the module's ``source``, the
absolute path of the source the module was lowered from. ``typy-optimize`` will turn a
call of a function it proves cannot raise into one without an error successor; until
it does, the test of the flag after each call is the cost ADR-0041 accepts.

5.3 Functions and globals
~~~~~~~~~~~~~~~~~~~~~~~~~

Each function of the program is a TyIR function, and the module's statements are the
function ``__main__``, which the program's entry calls. A module variable is a global
with a flag that tells whether it is set, which ``global.store`` and ``global.clear``
keep. The checker proves each read of a module variable, and each call of a module
function, finds it bound (section 7 of the checker's design, ADR-0049), so a read is
``global.load`` without a test of the flag, and a call calls the function directly;
``global.is_set`` serves a read the proof cannot establish, once exceptions can raise
``NameError``. Each default
value is a global the ``def`` sets, read by the calls that leave the parameter out.
When ``__main__`` ends, it clears each global in the reverse order of its first
binding, as CPython clears a module that finishes, so a program frees every value its
variables hold (NFR-17). A variable of ``None`` holds nothing, so it has no global.

5.4 Ownership
~~~~~~~~~~~~~

Reference counts are explicit in TyIR, so every retain and release is visible to the
verifier and to ``typy-optimize``:

- a parameter is borrowed: the callee does not release it, and the caller keeps its
  reference for the call;
- a result is owned: the caller releases it, or moves it into a variable or a global;
- a variable owns its value, and releases the old one when assigned;
- a ``global.store`` moves a value the frame owns into the global and releases the
  old value when the global was set, so a value the frame borrows, such as another
  global's, is retained first; ``global.load`` gives a value the frame borrows;
- on each path out of a block's scope, normal or error, the lowering releases every
  value the frame owns; the error successor of a raising terminator does so before it
  ``propagate``\ s.

``release`` of a value whose representation holds no reference, an inline ``int`` or
an inline ``str``, does nothing, and the code generator tests the representation
first, so a function of small numbers touches no count.

6. Verifier
-----------

``verify`` checks each function, and the driver runs it on every module before code
generation (architecture, section 7.4):

1. Each block ends with one terminator, and no terminator stands inside a block.
2. Each value is defined once and before each use on every path to it: in the use's
   block before it, or in a block that dominates the use's block. A block no path
   reaches may use any value, as LLVM's verifier allows.
3. Each operand has the type its operation takes, and each block's arguments the types
   of its parameters.
4. Each ``return`` gives the function's return type; ``propagate`` and ``raise`` stand
   only where an exception can be raised.
5. ``retain`` and ``release`` take only a type that may hold a reference: an ``Int``,
   a ``Str``, or a union with one of them.
6. Each union has two members or more, apart, each of a word or none; ``union.wrap``
   takes one of its members, and a ``match`` gives each member an arm, to blocks
   apart.
7. Each function and global a call or a load names exists.
8. A ``jump`` or a ``branch`` goes to a block of the function other than its entry, a
   ``branch`` to two different blocks, as LLVM's phi takes one value from each block
   that goes to it, and no block parameter is ``None``.

A rule it breaks is reported with the function, the block and the instruction, as an
internal error.

7. Text form
------------

One function a block of lines; values numbered ``%0`` upward and blocks ``b0`` upward
in the order the builder adds them; functions and globals by their names in the
program:

.. code-block:: text

   function @larger(%0: Int, %1: Int) -> Int {
   b0:
     %3 = int.gt %0, %1
     branch %3, b1(), b2()
   b1:
     jump b3(%0)
   b2:
     jump b3(%1)
   b3(%2: Int):
     return %2
   }

The entry block takes no parameters, as the function's parameters are defined when it
is called; another block lists its parameters, each with its type.

The form is the same on every run (NFR-11), and ``--emit=tyir`` writes it.

8. Lowering
-----------

8.1 Representation of each place
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A place is a local, a parameter, a function's result, a global, or the join of
``a if c else b`` and of ``and`` and ``or``. Its TyIR type is its checked type's,
except where ADR-0015 tags it: a place of a class another class goes into keeps that
class too, as CPython keeps it, in a union of the classes in the order ``Int``,
``Float``, ``Bool``. A ``float`` place an ``int`` can reach is ``Union(Int, Float)``,
so ``x: float = 1`` holds the ``int`` 1 and ``print(x)`` writes ``1`` (TYP-11); an
``int`` place a ``bool`` can reach is ``Union(Int, Bool)``, so ``x: int = True``
writes ``True`` and ``x + 1`` is ``2`` (TYP-46). ``places.rs`` finds those places by
lowering the module itself: a lowering that gives a place a value of a class it does
not hold yet records the place and the class, and the module is lowered again with
each place holding what was recorded, until a lowering records none. A place only
ever gains classes, so this ends after one more lowering for each class a place gains
at most, and the rules that make
a value an ``int`` live in the lowering alone, not in a second pass beside it. A
program that never gives a ``float`` place an ``int`` is lowered once, with no tag.

8.2 Expressions and statements
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

- Each node lowers in the order the typed tree evaluates it (EXP-01).
- A ``MethodCall`` of a built-in method lowers to the operation ``builtins/methods.rs`` names
  for it, such as ``builtins.int.__add__`` to ``int.add`` and ``builtins.str.__add__``
  to ``str.concat``; on a union operand, to a ``match`` on its tag, the member's
  operation in each arm, and a block that joins their results, of one type when the
  arms agree and a union otherwise (``unions.rs``). In an arm, a method of ``float``
  acts as CPython's does on the classes there: ``int``'s for two ``int`` values, so
  ``x + y`` of two places that hold an ``int`` stays an ``int``, and ``float``'s
  reflected one for an ``int`` and a ``float``. ``x ** n`` of two ``int`` values, the
  exponent no literal, is ``int.pow`` for an exponent of zero or more and the
  ``float`` power for a negative one. ``min`` and ``max`` of an ``int`` and a
  ``float`` compare them exactly and join the one chosen in a union, so ``min(1, 2.5)``
  is the ``int`` 1. Text, truth, ``-x``, ``abs``, ``int()`` and ``float()`` act on
  each member. A ``bool`` member acts as the ``int`` 0 or 1, but two ``bool`` members
  take ``bool``'s own ``&``, ``|`` and ``^``, which give a ``bool``; its truth is
  itself, and its text ``True`` or ``False``. ``str.__eq__`` and
  ``str.__ne__`` of a ``str`` and a value of another class, which ``1 == 'a'`` reaches
  reflected, lower to the constant ``False`` or ``True`` once both operands are
  evaluated, as ``str.__eq__`` gives no other answer; of two ``str`` values, to
  ``str.eq`` and ``str.ne``. ``object.__eq__`` and ``object.__ne__``, the identity the
  checker falls back to, lower the same way: the operands evaluated and released, then
  ``True`` for ``==`` of two ``None``, the one pair of one class they reach, and
  ``False`` for any other pair, of two classes, neither derived from the other, which
  are never one object.
- A call of a built-in class lowers by the overload of its ``__new__`` it takes, as
  ``builtins/classes.rs`` names it: ``int()`` is the constant 0, and ``int(x)`` of an
  ``int`` is ``x`` itself, as CPython gives it back.
- ``<<``, ``>>``, ``//`` and ``%`` on ``int`` values lower to ``int.lshift``,
  ``int.rshift``, ``int.floordiv`` and ``int.mod``, and ``*`` of a ``str`` and an
  ``int`` to ``str.repeat``, which may raise, with both operands held until the
  operation gives its result, so its error successor releases them with the rest of
  what the frame owns. The operation takes the method's receiver first, so ``3 * 'ab'``,
  which reaches ``str.__rmul__`` reflected, is ``str.repeat`` of ``'ab'`` and 3.
- ``min`` and ``max`` of ``int`` values lower to ``int.min`` or ``int.max`` of the
  result so far and each value in turn, once every argument is evaluated, so the first
  of equal values is kept, as in CPython; each partial result is released once used.
- ``x ** n`` on an ``int``, whose exponent ``n`` the checker takes only as a
  non-negative integer literal, lowers to ``int.mul``: from the highest bit of ``n``
  down, the result is squared at each further bit and multiplied by ``x`` where the bit
  is set, as CPython's binary exponentiation goes, each partial result released once
  used. ``x ** 0`` is the constant 1 and ``x ** 1`` is ``x``, each once ``x`` is
  evaluated.
- ``if`` lowers to a ``branch`` on its test's truth to a block for each branch, each
  lowered from the locals the statement started with, and a block that joins the
  branches that reach their end. A local whose value differs between them is a
  parameter of the join: a branch gives it the local's value, retained when the frame
  borrows it, as a parameter's, so the join owns it on every path; a branch that never
  assigned it gives a value of its type with nothing to release, which no statement
  reads (TYP-14). When every branch returns, nothing follows the statement.
- ``while`` lowers to a header block that tests, whose parameters take each local the
  body assigns, found before the body is lowered; a block for the body, which goes back
  to the header at its end and at each ``continue``; and one for the ``else``, entered
  as the test turns false. Each ``break`` goes to a block of its own, and those blocks
  and the end of the ``else`` join after the loop, as the branches of an ``if`` do.
- The conditional expression lowers to a ``branch`` on its test's truth to a block for
  each value, each of which gives its value to a block that joins them in a parameter,
  retained where the frame borrows it, so the join owns the value either way (EXP-11).
- ``and`` and ``or`` lower to each operand in turn and a ``branch`` on its truth: the
  operand whose truth decides, false for ``and`` and true for ``or``, goes to a block
  that joins the result, and an operand that does not decide is released before the
  next is evaluated; the last operand goes to the join when none decides (EXP-09).
- A chain of comparisons lowers to each comparison in turn, once its right operand is
  evaluated, with its left operand released after it; a false comparison goes to a
  block that joins the result, and the last goes there whatever it gives, so each
  operand is evaluated once and none after the first false comparison (EXP-06). A
  ``bool`` that a join takes is not counted, as it holds no reference.
- ``Truth`` lowers to the test of each type: an ``int`` or a ``float`` not zero, a
  ``str`` not empty, ``str.len`` and ``int.truth`` of it, as ``str.__len__`` gives it,
  ``None`` false.
- ``len`` of a ``str`` lowers to ``str.len``, an ``int`` held inline, as a text has fewer
  than 2^62 code points, so the frame has nothing to release.
- ``for`` over ``range`` lowers to a loop over an ``int`` counter. The range's start,
  stop and step are evaluated once, in order, and held in three slots after the
  function's locals, each owning its value, so the body may assign the target or the
  variable the stop was read from without changing the values the loop takes. The
  counter enters the loop's header with the locals the body assigns and the target;
  the header compares it with the stop, ``int.lt``, or ``int.gt`` for a negative
  step; the body first binds the target to it, and the end of the body and each
  ``continue`` add the step before jumping back. Each path that leaves the loop
  releases the slots: the end of the range before the ``else``, a ``break`` before its
  jump, and a ``return`` with the locals. A step given is checked before the loop: a
  step of zero ``raise``\ s ``ValueError: range() arg 3 must not be zero`` at the line
  of the call, as ``range`` does, and the step's sign, ``int.gt`` of it and zero, is
  taken once; the header branches on it to ``int.lt`` or ``int.gt``. A literal step
  makes both tests constants, which LLVM folds.
- ``print`` lowers to the ``str`` of each value, a ``str`` being its own, and the
  runtime's write of each piece, with ``sep`` between two values and ``end`` after
  them: the ``str`` given for each, or ``" "`` and ``"\n"`` for the default or
  ``None``. Every argument is evaluated before the first write, as CPython evaluates a
  call's arguments. A ``str`` the program gives is written by ``str.write``, which
  raises ``UnicodeEncodeError`` for a lone surrogate, as CPython's UTF-8 does; each
  argument stays held until it is written and released, so that path releases what
  is left, and ``sep`` and ``end`` are released after the last write. The text of an
  ``int`` is ``str.from_int``, which may raise while the arguments are still held.
  The text of an ``int``, a ``bool`` or ``None`` holds no surrogate, and
  ``call.runtime`` writes it.
- ``ord`` and ``chr`` lower to ``str.ord`` and ``str.chr``, which may raise, with their
  argument held until they give their value.
- ``str()`` lowers to the empty ``str``, and ``str(x)`` to the ``str`` of ``x`` as
  ``print`` writes it: ``str.from_int`` of an ``int``, ``str.from_bool`` of a ``bool``,
  the constant ``"None"``, and a ``str`` itself, still owned as it was, as CPython gives
  back the same object. The argument is held while ``str.from_int``, which may raise,
  makes its text, and released once the text is made.
- ``min`` and ``max`` of ``int`` values lower to ``int.min`` and ``int.max`` of the
  result so far and each value in turn. Of ``str`` values, each value in turn is
  compared with the one chosen so far by ``str.lt`` or ``str.gt``, and a branch to two
  blocks gives a join block the one kept, so the first of equal values stays chosen, as
  in CPython. The value chosen is retained, then the arguments are released.
- ``int(text)`` and ``int(text, base)`` lower to ``str.to_int`` of the text and the
  base, a constant 10 when none is given, which may raise; both are held until it gives
  its ``int``, so the path that raises releases them.
- ``float()`` lowers to the constant 0.0 and ``float(x)`` of a ``float`` to ``x``
  itself; ``float(n)`` of an ``int`` to ``float.from_int`` and ``float(text)`` to
  ``str.to_float``, which may raise, the argument held until it gives its ``float``;
  and ``int(x)`` of a ``float`` to ``int.from_float``, which may raise.
- ``bool()`` lowers to the constant ``False``, and ``bool(x)`` to its argument, the
  truth of ``x``, which the checker gives the call.
- ``repr(x)`` lowers to ``str.repr`` of a ``str``, a new text the frame owns, and to the
  ``str`` of a value of another class, which is the same text for an ``int``, a
  ``bool`` and ``None``. The argument is released once its text is made.
- An assignment ``a = b = value`` stores the value into each target in order: a value
  the frame owns moves into the last target and is retained for each other one, and a
  value it borrows, such as a constant or another variable's, is retained for every
  target. A read of a variable borrows its value. A value of a type that holds no
  reference, a ``bool`` or a ``float``, is never retained, released or owned, as rule 5
  of section 6 requires.
- A ``float`` constant lowers to ``const.float``, ``-x`` to ``float.neg``, ``+x`` to
  ``x`` itself and ``abs(x)`` to ``float.abs``, and its text, as ``print``, ``str()``
  and ``repr()`` write it, to ``str.from_float``. ``+``, ``-`` and ``*`` of two
  ``float`` values lower to ``float.add``, ``float.sub`` and ``float.mul``, a
  comparison to ``float.eq`` and the rest, ``/``, ``//``, ``%`` and ``**`` to
  ``float.truediv``, ``float.floordiv``, ``float.mod`` and ``float.pow``, which may raise,
  and the truth of a ``float`` to ``float.ne`` of it and ``0.0``, so a NaN is true.
  ``min`` and ``max`` of ``float`` values choose as of ``str`` values, by ``float.lt``
  or ``float.gt`` and a join, so a NaN chosen first stays chosen, as in CPython.
- An ``int`` operand of a ``float`` method, as in ``1.5 + n`` or ``n / 2.5``, which
  reaches ``float.__rtruediv__`` reflected, is first ``float.from_int``, which may
  raise, with both operands held; the operation then takes them as they are written,
  ``n`` divided by 2.5. A comparison of a ``float`` with an ``int`` converts nothing: it
  lowers to ``float.COMPARISON_int`` with the ``float`` first, so ``n < 2.5`` is
  ``float.gt_int`` of 2.5 and ``n``.

8.3 Exceptions
~~~~~~~~~~~~~~

Each raising terminator's error successor is a block that releases what the frame
owns at that point and ``propagate``\ s, so an uncaught exception reaches
``__main__``, then the program's entry, which writes it as CPython writes its traceback
and exits with status 1 (STD-07, EXC-24). What the frame owns there is its locals, the
range slots of the loops it is in, and the values it holds while it evaluates the rest
of an expression: the left operand of an operator while the right one is evaluated,
each argument of a call while the next ones are and during the call, and the
arguments of ``range`` until the loop takes them. ``__main__``'s error successors also
clear each global, as CPython clears a module an exception ends, so a program that
raises frees every value too (NFR-17). ``try`` (0.7) adds handler blocks as error
successors.

9. Verification
---------------

.. list-table::
   :header-rows: 1
   :widths: 20 35 45

   * - Level
     - Where
     - What it proves
   * - Unit
     - ``typy-ir/src/**/tests.rs``
     - The builder, each rule of the verifier, with a function that breaks it, and the
       text form of each instruction and terminator
   * - Unit
     - ``typy-lower/src/**/tests.rs``
     - The representation analysis, and the TyIR of each node of the typed tree, as
       text
   * - Programs
     - ``typy-lower/tests/programs.rs``
     - Every accepted program of the checker's table lowers to TyIR the verifier
       accepts, and its text is the same on two runs
   * - Fuzz
     - ``typy-lower/fuzz/fuzz_targets/lower.rs``
     - Every module the checker accepts lowers without a panic to TyIR the verifier
       accepts (NFR-12)

That a program's TyIR runs as CPython runs the program is proved by the conformance
suite, once the code generator and the runtime build it. The crates are covered to 100
percent of their lines, functions, regions and branches.

10. Risks
---------

.. list-table::
   :header-rows: 1
   :widths: 40 60

   * - Risk
     - Answer
   * - A path out of a frame misses a release, and memory leaks
     - A leak checker runs every run test (NFR-17), and the lowering releases on each
       path through one function, ``ownership.rs``.
   * - A failed allocation cannot be caught before 0.7
     - It ends the program with ``MemoryError`` and exit status 1, as CPython does
       when nothing handles it; ``try`` in 0.7 makes allocating operations raising
       terminators where a handler can see them.
   * - Explicit reference counts make TyIR long
     - Only types that may hold a reference take them, and ``typy-optimize`` removes
       the ones it proves unneeded from 0.6.

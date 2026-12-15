Detailed design of the type checker
===================================

.. list-table::
   :widths: 25 75

   * - Document
     - Detailed design of the type checker
   * - Version
     - 0.34
   * - Status
     - Draft
   * - Owner
     - TyPy contributors
   * - Last updated
     - 2026-12-13

1. Purpose and scope
--------------------

This document describes the crates ``typy-types``, ``typy-stdlib`` and ``typy-check``
in release 0.5: the types of a program, the built-ins they start from, and the checker
that gives each expression its type and refuses what it cannot prove, under
:doc:`ADR-0038 <../decisions/0038-give-the-middle-phases-a-typed-tree-of-the-checkers-own>`,
:doc:`ADR-0039 <../decisions/0039-declare-the-built-ins-in-typed-python-stubs>` and
:doc:`ADR-0040 <../decisions/0040-give-each-rule-one-diagnostic-code>`. It builds on
the :doc:`resolver's design <resolve>`, whose tables it reads, and on the
:doc:`diagnostics' design <diagnostics>`, whose codes it gives.

Release 0.5 checks one module: module-level functions, ``int``, ``float``, ``bool``,
``str`` and ``None``, the operators, ``if``, ``while`` and ``for`` over ``range``, and
the built-in functions of LIB-01. Its requirements are TYP-01 to TYP-06, TYP-11 to
TYP-14, DAT-01 to DAT-05, EXP-01 to EXP-06, EXP-09 to EXP-11, EXP-16, EXP-30, SMT-01,
SMT-03, CST-01, CST-02, FUN-01, LIB-01, STD-08 and the diagnostics of DIA-04 to
DIA-07 and DIA-12. A program that uses a feature a later release plans is refused
with the one code of DIA-12 (section 10). The types are built so later releases add
classes, containers, generics and narrowing without changing what 0.5 defines.

2. Package layout
-----------------

.. list-table::
   :header-rows: 1
   :widths: 35 65

   * - Path
     - Holds
   * - ``crates/typy-types/src/types.rs``
     - ``TypeId``, ``Type`` and ``TypeTable``, which interns each type once
   * - ``crates/typy-types/src/classes.rs``
     - ``ClassId`` and ``Class``: a class's name, its base and its methods
   * - ``crates/typy-types/src/signature.rs``
     - ``Signature`` and ``Parameter``: positional-only, ordinary, variadic and
       keyword-only parameters, with their types and whether each has a default
   * - ``crates/typy-types/src/relation.rs``
     - Assignability and the join of two types (section 4)
   * - ``crates/typy-types/src/display.rs``
     - A type written as Python writes it, such as ``int | float``
   * - ``crates/typy-stdlib/stubs/builtins.pyi``
     - The built-ins of section 5, in typed Python
   * - ``crates/typy-check/src/builtins.rs``, ``src/builtins/``
     - ``Builtins``: the stub parsed, resolved and turned into classes and functions
   * - ``crates/typy-check/src/program.rs``
     - The passes over the module: signatures, module variables, then bodies
   * - ``crates/typy-check/src/scope.rs``
     - The binding each name reads or writes: a local, a module variable or a
       built-in
   * - ``crates/typy-check/src/statements.rs``
     - Each statement, and the type of each variable it binds
   * - ``crates/typy-check/src/expressions.rs``, ``src/expressions/``
     - Each expression: ``operators``, ``comparisons``, ``calls``, ``truth``
   * - ``crates/typy-check/src/statements/flow.rs``, ``branches.rs``, ``loops.rs``
     - The state of each path, taken and joined around compound statements, for
       definite assignment (TYP-14); ``if``, ``elif`` and ``else``; ``while``,
       ``break`` and ``continue``
   * - ``crates/typy-check/src/annotations.rs``
     - An annotation read as a type
   * - ``crates/typy-check/src/planned.rs``
     - The features later releases plan, and the release of each
   * - ``crates/typy-check/src/rules.rs``
     - One constructor of a ``Diagnostic`` for each rule, so each code is given in
       one place
   * - ``crates/typy-check/src/typed.rs``, ``src/typed/``
     - The typed tree of section 9 and its text form
   * - ``crates/typy-check/tests/support/programs/``
     - The table of accepted and refused programs, shared by the tests and the
       oracle (section 12)

``typy-types`` depends on no crate of TyPy. ``typy-stdlib`` holds data and depends on
none. ``typy-check`` depends on ``typy-lexer``, ``typy-parser``, ``typy-resolve``,
``typy-types``, ``typy-stdlib`` and ``typy-diagnostics``.

3. Public API
-------------

.. list-table::
   :header-rows: 1
   :widths: 35 65

   * - Name
     - What it is
   * - ``Builtins::load()``
     - The built-ins, read from ``typy-stdlib``'s stubs, which the driver does once a
       process; an error in the stubs is an internal error (``TY9000``) whose message
       names the stub's line. ``types()`` gives their ``TypeTable``, ``class(name)``
       a built-in class and ``function(name)`` a built-in function's overloads
   * - ``typy_stdlib::BUILTINS``
     - The text of ``builtins.pyi``, which holds exactly what TyPy implements end to
       end: each release adds the methods and functions its runtime provides
   * - ``check_module(module, table, builtins)``
     - The ``TypedModule`` of a module the resolver accepted, whose ``SymbolTable`` is
       ``table``, or every diagnostic the checker finds, sorted by place. The module's
       table says which names a statement of the module binds
   * - ``TypedModule``
     - The typed tree of section 9, with its ``TypeTable``; ``dump()`` gives the text
       ``typy build --emit=typed-ast`` writes (CLI-04)
   * - ``typy_types::{Type, TypeId, TypeTable, Class, ClassId, Signature, Parameter,
       ParameterKind}``
     - The types of section 4: a ``TypeTable`` interns each type once, holds the
       classes with their methods and the promotions the stubs' reader registers, and
       gives ``is_assignable``, ``union``, ``join`` and ``display``

``check_module`` needs the table of each function, which ``typy-resolve`` gives by its
node: ``SymbolTable::function_table(&StmtFunctionDef)``, an addition to the resolver's
API in 0.5, found through the node keys its passes already keep.

4. Types
--------

Every value has a class, as in Python, and a type names the classes a value may have:

.. list-table::
   :header-rows: 1
   :widths: 25 75

   * - ``Type``
     - Meaning
   * - ``Instance(ClassId)``
     - A value of the class or of a subclass: ``int``, ``float``, ``bool``, ``str``,
       ``NoneType``, and ``object`` in the stubs
   * - ``Union(Vec<TypeId>)``
     - A value of one of two or more members, kept flat, without repeats, in the order
       of their first appearance
   * - ``Function(Signature)``
     - A module-level function or a built-in function
   * - ``ClassObject(ClassId)``
     - A class used as a value, such as ``int`` in ``int("3")``
   * - ``Never``
     - The type of an expression that does not finish, assignable to every type
   * - ``Error``
     - The type of an expression the checker refused, which silences every error that
       would follow from it (DIA-07)

Built-in classes are classes like any other, read from the stubs: ``bool`` derives
from ``int`` and every class from ``object``. Nothing in the checker treats ``int`` as
a special kind of type; the classes' representation is the lowering's (ADR-0036).

A value of type ``S`` is assignable to a place of type ``T`` when:

1. ``S`` and ``T`` are one type, or ``S`` is ``Never``, or either is ``Error``, or
   ``T`` is an instance of ``object``, the class with no base, which every value is;
2. ``S`` is an instance of a subclass of ``T``'s class, so a ``bool`` goes where an
   ``int`` is expected;
3. ``S``'s class, or a class it derives from, is promoted to ``T``'s: ``int`` to
   ``float``, and ``int`` and ``float`` to ``complex`` (TYP-11, ADR-0015), as the
   stubs' reader registers them;
4. ``T`` is a union and ``S`` is assignable to one of its members;
5. ``S`` is a union and each of its members is assignable to ``T``.

The union of types flattens unions inside it, drops ``Never`` and a member another
member's class derives from, so ``bool | int`` is ``int``, and keeps the rest in the
order they first appear; a union of one member is that member. ``a or b`` and
``a and b`` have the union of their operands' types (EXP-09). The join of two types,
the type of ``a if c else b``, is the one of the two the other is assignable to, so
``1 if c else 2.0`` is a ``float``, the wider number type TYP-44 names, and otherwise
their union (EXP-11).

5. Built-ins
------------

The built-ins are a stub in typed Python, ``crates/typy-stdlib/stubs/builtins.pyi``
(ADR-0039), with the signatures typeshed gives CPython's built-ins, cut to what TyPy
provides: the classes ``object``, ``int``, ``float``, ``bool``, ``str``, ``NoneType``
and ``range``, each with its constructor and its special methods, and the functions of
LIB-01. For example:

.. code-block:: python

   class int:
       @overload
       def __new__(cls, x: str | int | float = ..., /) -> int: ...
       @overload
       def __new__(cls, x: str, /, base: int) -> int: ...
       def __add__(self, value: int, /) -> int: ...
       def __truediv__(self, value: int, /) -> float: ...
       def __bool__(self) -> bool: ...

   def print(*values: object, sep: str | None = " ", end: str | None = "\n") -> None: ...

``Builtins::load`` parses the stub with ``typy-parser``, resolves it with
``typy-resolve`` and reads each ``class`` and ``def`` into a ``Class`` or a
``Signature``. The stubs may use what user code cannot yet: ``@overload`` (TYP-31
opens it to programs in 0.11) and ``object`` as a parameter type (TYP-25, 0.11). A
call of an overloaded function takes the first signature that accepts its arguments.

What a later release provides is declared too, with ``@planned("RELEASE")``, alone or
after ``@overload`` (ADR-0051), such as ``min`` of one iterable or
``str.__mod__``. ``Builtins`` keeps those declarations apart, reads their parameters
and not their results, and the checker consults them only when nothing TyPy runs
takes a call or an operator's operands: one that a planned declaration takes is
``TY7000`` with its release, "calls of min() with these arguments are planned for
TyPy 0.6", rather than an error the program does not have. So is a call that an
overload refuses only as planned, such as ``range(True)``, whose ``bool`` waits for
its widening to ``int``, though another overload refuses its number of arguments. An instance finds a
method on its class or the nearest class it derives from that declares it, planned or
not, so a planned method hides its bases' methods of the same name, as the method
CPython defines on the class does; ``expressions/lookup.rs`` is that lookup.
The runtime implements each built-in under its qualified name, such as
``builtins.int.__add__``.

A few rules are the language's, not a method's, and the checker applies them itself:
``is`` and ``is not`` (EXP-30), ``not``, ``and`` and ``or`` (EXP-09), the conditional
expression (EXP-11), the chain of comparisons, and the type of ``**`` on numbers, which
depends on whether the exponent is a literal (EXP-04).

6. Names
--------

The resolver's tables give each name's scope. In a function, a name whose scope is
``Local`` is a local variable of the function, and one whose scope is
``GlobalImplicit`` is a module variable or, when the module binds no such name, a
built-in. At module level every name is a module variable or a built-in. ``__name__``
is a module variable of type ``str``, ``"__main__"`` in the module ``typy run`` runs
(STD-08). A name the module never binds and the built-ins do not hold is refused with
CPython's message, "name 'x' is not defined" (``TY2004``).

Closures, ``global`` and ``nonlocal`` are planned (section 10), so in 0.5 a scope of
``Free``, ``Cell`` or ``GlobalExplicit`` is refused with ``TY7000``.

A name of Python's built-ins that the stub does not declare yet, such as ``sorted`` or
``ValueError``, is refused as planned with the release that plans it, "the built-in
'sorted' is planned for TyPy 0.6", never as a name Python does not define; the table of
those names, each with its release, is ``planned/names.rs``, and the conformance suite
checks it against CPython's ``dir(builtins)``. The names OI-20 leaves unsettled are the
one exception.

A name the module binds anywhere is the module variable everywhere in the module, as
the resolver's table says, also in a call: after ``print = 1``, ``print(2)`` calls the
``int``, which is ``TY2002``, "'int' object is not callable", as CPython raises. A
read of a module variable before the module assigns it is ``TY2007`` with CPython's
message for the ``NameError`` it would raise, "name 'total' is not defined".

7. Statements
-------------

The checker works in three passes over the module, so a function may call one the
module defines later, as Python allows:

1. The signature of each module-level function, from its annotations. Every parameter
   and the return carry an annotation (TYP-03); a missing one is ``TY2003``, and when
   the function returns no value anywhere, its help names ``-> None`` (DIA-05).
2. The module-level statements in order, which fix the type of each module variable at
   its first binding: a ``def``, an assignment or an annotation.
3. The body of each function, in order.

A variable without an annotation takes the type of its first assignment in the order
of the source (TYP-04), and an annotation fixes it at once, so an annotation after the
first assignment, or an assignment of a value not assignable to that type, is refused
with ``TY2005`` (TYP-05), with a label at the binding that fixed it. A value of a
narrower type keeps its own class: ``x: float = 1`` holds an ``int`` (TYP-11), which
the typed tree marks with a ``Widen`` node (section 9).

``True``, ``False`` and ``None`` are constants of ``bool`` and ``NoneType``. A ``bool``
keeps its class where an ``int`` is expected, so ``x: int = True`` makes ``print(x)``
write ``True``; until a place of ``int`` can hold either, as section 8.1 of TyIR's
design tags a ``float`` place an ``int`` reaches, a ``bool`` going to an ``int`` or a
``float`` place, or to an operator of ``int``, and an ``int`` going to a ``float``
place, are refused as planned rather than written ``1`` or held as a double. A
variable whose assignment is refused so is still assigned, so its reads are not
reported again (DIA-07).

In 0.5 a variable holds an ``int``, a ``bool``, a ``float``, a ``str`` or ``None``,
the types TyIR lays out so far; a variable of another type, such as ``object``
(TYP-25) or a union, is refused as planned with its release. A ``float`` constant is
the double the lexer rounds its literal to (NUM-03); the stub declares ``__neg__``,
``__pos__``, ``__bool__``, ``+``, ``-``, ``*``, ``/`` and the comparisons of two
``float`` values, their reflected forms, which an ``int`` on the left reaches, and
plans the rest of its operators for 0.5. An ``int`` reaches a method of ``float``, as
``1.5 + 1`` and ``1 < 1.5`` do, through the promotion of TYP-11; the lowering converts
it for the arithmetic and compares it exactly, as CPython does. An annotation that
names a class of Python's built-ins the stub does not declare yet, such as
``list[int]``, is refused as planned
too, and one that names nothing is ``TY2009``, "name 'amount' is not defined". A
binding the checker refuses gives its variable the type ``Error``, so its reads are not
reported again (DIA-07).

``a += b`` is ``a = a + b`` with ``__iadd__`` tried first, as Python does; the built-in
classes have no ``__iadd__``, so it is the binary operator. ``return value`` is
checked against the declared return; ``return`` alone and the end of the body return
``None``, so a function whose return type does not take ``None`` and whose body can
reach its end is refused with ``TY2008``. ``if`` and ``while`` read the truth of their
test (EXP-10). ``pass``, ``break``, ``continue`` and the ``else`` of a loop are
accepted.

``for`` takes a call of ``range`` alone in 0.5 and binds its target to an ``int`` at
the start of each run of the body, as an assignment of the iterable's value binds it
(``statements/iterables.rs``). The call is checked as any call of a built-in class,
against the two overloads of ``range.__new__`` the stub declares, so ``range()`` is
``TY2001``. Its step is any ``int``, which the loop checks when it starts. A range
anywhere else, such as ``x = range(3)``, is refused as planned
for 0.7 (DAT-17), and a variable of type ``range`` too. An iterable of another class
is refused as planned when its class finds a planned ``__iter__`` in the stub, such
as ``str`` in 0.6 (CST-03), and as CPython's ``TypeError``, ``TY2002``, "'int' object
is not iterable", when it finds none. The target of a refused iterable takes the type
``Error``, so its reads are not reported again.

**Definite assignment.** The checker follows each function's statements with the set
of its locals that are assigned on every path so far, and whether the path has ended,
and refuses a read of a local not in the set (TYP-14, ``TY2007``), once for each
variable. Each branch of an ``if`` and each loop's body is checked from the state
before the statement, and the paths that reach its end are joined after it
(``statements/flow.rs``); ``return``, ``break`` and ``continue`` end a path, and a
``break`` outside a loop is CPython's ``SyntaxError``. A function whose path has not
ended after its last statement can reach its end, which ``TY2008`` refuses when
``None`` is not its result:

- an assignment adds its targets; ``return``, ``break`` and ``continue`` end the path,
  after which every local counts as assigned;
- after ``if``, the set is the intersection of its branches;
- a loop's body may run no time, so after ``while`` or ``for`` the set is what held
  before it, after the ``else`` when there is one, intersected with the set at each
  ``break``; after ``while True:``, whose test is the literal ``True``, only the sets
  at its ``break`` statements count.

The module's own statements follow the same rule, so a module variable read before it
is assigned on every path is refused at module level. A function reads a module
variable whenever it is called, so the checker records the module variables each
function reads and the functions it calls, and proves each call a module statement
makes: the called function, every function it reaches and every module variable they
read must be bound by a statement before the call. A call it cannot prove so is
``TY2007`` with CPython's message for the ``NameError`` it would raise, "name 'g' is
not defined", and a label that says the name is bound only after the call (ADR-0049).
A local read before its assignment is ``TY2007`` with CPython's message for
``UnboundLocalError``, "cannot access local variable 'x' where it is not associated
with a value".

A ``def`` at module level binds its name to the function, whose type the ``def``
fixes, so assigning or annotating the name after it, or a second ``def`` of it, is
``TY2005``. A function's parameters are its first locals. A default that is a
constant, an ``int``, a ``float``, a ``str``, a ``bool`` or ``None``, is accepted when
its type is the parameter's, else it is ``TY2001``, "the default of parameter 'x' of
f() has type 'str', where 'int' is expected" (EXP-16). A ``def`` in a function,
decorators, type parameters, ``*args``, ``**kwargs`` and a default other than a
constant, such as ``-1`` (EXP-20), are refused as planned, with the release that plans
each.

8. Expressions
--------------

Each expression gets one type, fixed when the program is compiled (TYP-13), in the
order of evaluation (EXP-01).

.. list-table::
   :header-rows: 1
   :widths: 30 70

   * - Expression
     - Its type
   * - Constants
     - ``int``, ``float``, ``bool``, ``str`` and ``None``; a ``bytes`` constant is
       planned for 0.6 and an imaginary one for 0.11 (DAT-22)
   * - ``a + b`` and the other binary operators
     - Python's rule: the reflected method of ``b`` first when ``b``'s class is a
       proper subclass of ``a``'s and overrides it, then ``a``'s method, then ``b``'s
       reflected one; the first that accepts the other operand gives the type, and
       none is ``TY2002``. So ``1 + 2.0`` is ``float.__radd__``'s ``float``. An
       operator whose operands a planned method takes, on the operand's class or a
       class it derives from, such as ``int.__truediv__`` or ``str.__add__``, is
       ``TY7000`` with its release, "the operator / on 'int' values is planned for
       TyPy 0.5" (ADR-0051), while ``s + 1``, which CPython refuses too, stays
       ``TY2002``
   * - ``a[b]``
     - The ``__getitem__`` ``a``'s class finds, through the same lookup as the
       operators, on its class or a class it derives from, whose overload takes ``b``:
       ``str.__getitem__`` of an ``int`` is a ``str``. A slice is planned for 0.6, a
       ``bool`` index for 0.5, and a class without ``__getitem__`` is ``TY2002``,
       "'int' object is not subscriptable"; one whose ``__getitem__`` takes no index of
       the type, "string indices must be integers, not 'str'". The typed tree holds it
       as a ``MethodCall`` of the value and the index (``expressions/subscripts.rs``)
   * - ``-a``, ``+a``, ``~a``
     - The class's ``__neg__``, ``__pos__`` or ``__invert__`` that takes the operand
       alone; none is ``TY2002``, "bad operand type for unary -: 'NoneType'". ``not a``
       is a ``Not`` of the operand's truth, a ``bool``
   * - ``a ** b`` on numbers
     - EXP-04: ``int`` when both are ``int`` and the exponent a non-negative integer
       literal, with or without a sign; ``float`` with a ``float`` operand when the
       exponent is an ``int`` or a literal with no fraction, or the base a literal of
       zero or more. The stub declares ``int.__pow__`` to return ``int`` and
       ``float.__pow__`` ``float``, and ``expressions/power.rs`` refuses any other
       exponent as planned for 0.11 until a value can be either: ``int | float``
       (EXP-27) and ``float | complex`` (EXP-31). CPython's
       error names the operator ``** or pow()``, and so does ``TY2002``
   * - ``a == b``, ``a != b``
     - ``bool`` for any two types, through ``__eq__`` and ``__ne__``, which
       ``object`` defines (EXP-06). Operands neither operand's method takes, such as
       ``1 == None``, take ``object``'s at last, which compare their identity, as
       CPython falls back to; a stub whose ``object`` declares none refuses them as
       planned
   * - ``a < b`` and the other orderings
     - The rich comparison and its reflection, as the binary operators, but the
       reflected method is tried for operands of one class too, and first whenever
       the right operand's class derives from the left's, defined anew or not, as
       CPython's ``do_richcompare`` does; none is ``TY2002``, "'<' not supported
       between instances of 'int' and 'NoneType'". A comparison of two operands is a
       ``BinaryOp`` of the typed tree; a chain, ``a < b < c``, is a ``Chain`` of its
       operands and the method of each pair of neighbours, each operand read once
       (EXP-06)
   * - ``a is b``, ``a is not b``
     - ``bool`` (EXP-30)
   * - ``not a``
     - ``bool``, from the truth of ``a``
   * - ``a and b``, ``a or b``
     - The join of the operands' types, as the conditional expression takes it, with
       the truth of that type, its ``__bool__`` or ``__len__``, testing each operand;
       where only the truth is
       read, in a test or under ``not``, each operand's truth in turn, so operands of
       any types may meet (EXP-09)
   * - ``a if c else b``
     - The join of ``a`` and ``b`` (EXP-11), with ``c`` read for its truth. Until
       a ``bool`` goes where an ``int`` is expected, a ``bool`` branch whose join is
       ``int`` is refused as planned, and so is a join that is a union, for 0.6 when
       ``None`` is a member, as ``T | None`` is, else for 0.8
   * - ``f(args)``
     - The return type of the signature the arguments match (section 8.1)
   * - ``s[i]``
     - ``str.__getitem__``: a ``str`` of one character (DAT-05)

An operation on a value of a union type is accepted when it is accepted for every
member, and gives the join of the members' results, so ``(a ** b) + 1`` is
``int | float``. The truth of a value is its class's ``__bool__``, else its
``__len__``, else true (EXP-10).

8.1 Calls
~~~~~~~~~

Arguments are matched to parameters as Python matches them (EXP-16): positional
arguments in order, then keywords by name, then defaults; a missing, a repeated or an
unknown argument is ``TY2006``, with CPython's words, such as "area() missing 1
required positional argument: 'side'". Each argument must be assignable to its
parameter (``TY2001``). A default is evaluated once, when the ``def`` runs, so the
typed tree keeps it with the function, as ``Function::default`` gives it; a constant
never changes, so the lowering gives a call that leaves the parameter out the constant
itself. Calling a class calls its ``__new__``: the
one the class finds, on itself or the nearest class it derives from that declares it,
without its first parameter, ``cls``, which the class fills, and of its overloads the
first that takes the arguments, as for a built-in function. So ``int(7)`` calls
``int.__new__``; ``bool`` declares a ``__new__`` of its own, which hides ``int``'s and
takes a value of any class, and a class that declares none, such as ``object``, is
refused as planned. ``bool.__new__`` reads the truth of its argument, as ``if`` does,
so the call is given that truth, a ``Truth`` of the ``__bool__`` or the ``__len__`` its
class finds, or the argument itself when it is a ``bool``.
``expressions/overloads.rs`` matches the overloads of both kinds of call. A module
variable of a function type is called through its signature.

9. The typed tree
-----------------

``check_module`` gives a ``TypedModule`` (ADR-0038): the module's functions, its
module variables and its statements, each expression with its ``TypeId``, each name
replaced by its binding, each operator by the method it calls, each call by its
arguments matched to parameters, and each place a value changes class marked:

.. list-table::
   :header-rows: 1
   :widths: 30 70

   * - Node
     - Holds
   * - ``Function``
     - Its name, parameters with types and defaults, its locals with their types, its
       return type and its body
   * - ``Local``, ``Global``, ``Builtin``
     - A read of a local by its index, of a module variable by its index, or of a
       built-in by its qualified name
   * - ``Call``
     - The callee: a function, a built-in, a method, or the ``__new__`` of a
       built-in class called, written ``builtins.int.__new__ overload 0``, with the
       arguments in the order they are evaluated and, for each parameter, the argument
       or the default that fills it
   * - ``MethodCall``
     - An operator as the method it calls, such as ``builtins.int.__add__``; on a union
       operand, the method of each member, which the lowering picks by the member the
       value holds
   * - ``Widen``
     - A value going to a place of a wider type: an ``int`` to ``float``, a ``bool``
       to ``int``, or a member to its union
   * - ``Truth``, ``Not``, ``Is``, ``BoolOp``, ``IfExp``, ``Compare``
     - The rules of section 5 that are the language's own
   * - ``ForRange``
     - ``for`` over ``range``: its target, its start, stop and step, its body and its
       ``else``

The text form writes one node a line, indented two spaces a level: its kind and its
fields, then its type after ``:``, and a call's line of what fills each parameter, so
``print(1 + 2)`` is written:

.. code-block:: text

   Expr
     Call builtins.print overload 0 : None
       BinaryOp builtins.int.__add__ overload 0 : int
         Constant 1 : int
         Constant 2 : int
       fills [0], default, default

The form names functions, variables and methods, never addresses or hash orders, so
it is the same on every run (NFR-11). The tree's enums are exhaustive, so a node a
release adds fails to compile wherever a later phase does not handle it yet.

10. Features of later releases
------------------------------

A construct a later release plans is refused with ``TY7000``, whose message names the
feature and the release, such as "classes are planned for TyPy 0.6" (DIA-12, which
this design moves to 0.5 and words without requirement IDs). ``planned.rs`` holds one
row for each:

.. list-table::
   :header-rows: 1
   :widths: 60 15

   * - Feature
     - Release
   * - Lists, tuples, dicts, sets, ``bytes``, slicing, comprehensions, f-strings,
       classes without bases, ``for`` over another iterable, the annotations
       ``list[T]`` and ``T | None``
     - 0.6
   * - ``try``, ``raise``, ``with``, ``assert``, ``del``, ``global``, ``import``
     - 0.7
   * - Inheritance, ``isinstance``, generics, protocols, unions of other types in
       annotations, ``Final``, ``type`` aliases, dataclasses, properties
     - 0.8
   * - Nested functions and closures, ``lambda``, ``nonlocal``, decorators,
       ``*args`` and ``**kwargs``, keyword-only parameters, generators and generator
       expressions, ``match``, ``:=``
     - 0.9
   * - Arithmetic on ``complex`` and imaginary literals (DAT-22), ``object`` in
       annotations, ``async`` and ``await``, and the rest of the language
     - The release of its requirement

The table follows the release plan of the requirements; a test checks that each row's
release is the one the plan gives its requirement. While 0.5 is built, a feature of
0.5 the checker does not take yet is refused in the same way, naming 0.5.

11. Diagnostics
---------------

.. list-table::
   :header-rows: 1
   :widths: 12 58 30

   * - Code
     - Rule
     - Requirement
   * - ``TY2001``
     - A value goes where its type is not assignable: an argument, a return, an
       annotated assignment or a default
     - TYP-01, TYP-02
   * - ``TY2002``
     - No method of either operand accepts the operation, as ``"a" + 1``
     - TYP-01, EXP-02
   * - ``TY2003``
     - A parameter or a return has no annotation
     - TYP-03
   * - ``TY2004``
     - A name has no binding in the module and is no built-in
     - TYP-12
   * - ``TY2005``
     - A variable is given a type other than the one its first binding fixed
     - TYP-04, TYP-05
   * - ``TY2006``
     - A call's arguments do not match the parameters
     - EXP-16
   * - ``TY2007``
     - A variable is read where it may be unassigned
     - TYP-14
   * - ``TY2008``
     - A function that must return a value can reach its end
     - TYP-01
   * - ``TY2009``
     - An annotation names no type TyPy knows
     - TYP-12
   * - ``TY7000``
     - A feature a later release plans
     - DIA-12

The checker goes on after an error and reports every error it finds (CLI-03), but one
for each cause (DIA-07): an expression it refused has type ``Error``, which silences
what follows from it; a variable keeps the type its first binding fixed; and an unset
variable is reported once for each function.

12. Verification
----------------

.. list-table::
   :header-rows: 1
   :widths: 20 35 45

   * - Level
     - Where
     - What it proves
   * - Unit
     - ``src/**/tests.rs`` of the three crates
     - Interning, assignability and the join; each built-in read from the stub; each
       rule of names, statements and expressions; definite assignment on each shape
       of control flow
   * - Programs
     - ``tests/programs.rs``, ``tests/support/programs/``
     - For each requirement of section 1, programs the checker accepts, with the text
       of their typed tree, and programs it refuses, with each diagnostic's code and
       place (NFR-18)
   * - Oracle
     - ``tests/oracle.rs``
     - Each refused program is run by CPython 3.15, and does what the table records:
       raises the exception it records, such as ``TypeError`` for ``"a" + 1``, or runs
       to its end, for a rule TyPy adds, such as a missing annotation
   * - Fuzz
     - ``fuzz/fuzz_targets/check.rs``
     - No module the resolver accepts makes the checker panic, and each diagnostic
       lies inside the source (NFR-12)

The accepted programs are those the conformance suite later builds and runs against
CPython (STD-05). The crates are covered to 100 percent of their lines, functions,
regions and branches, as the resolver is.

13. Risks
---------

.. list-table::
   :header-rows: 1
   :widths: 40 60

   * - Risk
     - Answer
   * - The stubs' signatures drift from CPython's built-ins
     - The programs' tests call each built-in with each accepted form, and the oracle
       runs them under CPython.
   * - Parsing the stubs slows every run
     - They are read once a process, a few hundred lines; the benchmark of the driver
       measures a whole build.
   * - A rule of 0.5 refuses what a later release must accept
     - The rules follow the requirements of later releases already written, such as
       narrowing (TYP-15) and unions in annotations (TYP-16), so a later release
       widens a rule rather than reverses it.

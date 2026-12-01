ADR-0016: Type classes that metaclasses and decorators make from their annotations
==================================================================================

Status
------

Accepted

Date
----

2026-12-01

Context
-------

CLS-63 accepts a metaclass, the keywords of a class statement, and a class decorator
that returns another object than the class it is given. The checker must know the
class each of them makes before the program runs, or it cannot type the uses of that
class (TYP-02). CPython runs this code when the class statement runs, and the code can
do anything: add methods, rename attributes, return an object of another kind.

Options considered
------------------

1. **Read what their annotations promise,** as mypy does. A class decorator's result
   type, and the typed methods and attributes of a metaclass, such as ``__call__``,
   ``__getitem__`` or a class property, say what the class is. Their bodies are checked
   against those annotations like any other code.
2. **Run their code while compiling.** The compiler runs the metaclass or the
   decorator on the class and reads what comes out. It accepts more programs, but
   needs an interpreter of the whole language inside the compiler, and code that has
   the same effect at compile time and at run time.

Decision
--------

Option 1. The checker types a class that a metaclass, class keywords or a decorator
make from their annotations, and checks their bodies against them, so the promise is
kept. The code runs when the class statement runs, as in CPython. An attribute that a
metaclass or a decorator adds without any annotation declaring it is refused when it
is read, since nothing gives its type.

Consequences
------------

- No interpreter in the compiler; the class statement compiles like any other code.
- A metaclass written against the typing specification, as typeshed's stubs describe
  ``enum`` or ``abc``, is accepted; one that adds undeclared attributes is refused
  where they are read, with a diagnostic that names the attribute.
- The classes of ``enum``, ``abc``, ``dataclasses`` and ``typing.NamedTuple`` keep the
  checker's own knowledge of them (CLS-05, CLS-27, CLS-44, CLS-45), as their
  behaviour is fixed by the library.

Related requirements
--------------------

CLS-38, CLS-63, TYP-02.

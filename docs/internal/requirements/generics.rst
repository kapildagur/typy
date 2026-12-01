4.11 Generics and protocols
===========================

.. list-table::
   :header-rows: 1
   :widths: 11 69 10 10

   * - ID
     - Requirement
     - Priority
     - Release
   * - GEN-01
     - Generic functions and classes shall be accepted with PEP 695 type parameter lists, and with ``TypeVar`` and ``Generic`` (GEN-21) (LR 8.10).
     - M
     - 0.8
   * - GEN-02
     - Type parameters with a bound or with constraints shall be accepted and checked (LR 8.10).
     - M
     - 0.8
   * - GEN-03
     - Generics shall compile to one copy per concrete type, with no run-time type information.
     - M
     - 0.8
   * - GEN-04
     - Classes derived from ``typing.Protocol`` shall be satisfied by any class with matching methods, checked when the program is compiled.
     - M
     - 0.8
   * - GEN-05
     - ``isinstance`` with a protocol shall be refused: CPython refuses a protocol that is not runtime-checkable, and for one that is checks only that its attributes exist, which proves nothing of their types (TYP-02).
     - M
     - 0.8
   * - GEN-06
     - ``*Ts`` and ``**P`` type parameters, and defaults of type parameters, shall be accepted (LR 8.10).
     - M
     - 0.8
   * - GEN-07
     - A generic function or class of another module shall be usable, with a copy made for each set of types the program uses it with.
     - M
     - 0.8
   * - GEN-08
     - A generic class shall be accepted with a base other than ``object``, as the base of another class, and with class variables and defaults (LR 8.10).
     - M
     - 0.8
   * - GEN-09
     - Type parameters shall be accepted on a method of a generic class, a special method, a property, a class method, and a method that overrides or is overridden (LR 8.10).
     - M
     - 0.8
   * - GEN-10
     - A protocol shall be usable as the type of a variable, an attribute, a result and a container item outside a parameter, and of a parameter of a special method or a property (LR 8.10).
     - M
     - 0.8
   * - GEN-11
     - An attribute default of a generic class whose annotation names a type parameter of the class shall be accepted when it is a constant of the declared type, every copy sharing it as CPython does; a ``ClassVar`` that names one shall be refused, as PEP 526 has it (LR 8.10).
     - M
     - 0.8
   * - GEN-12
     - A generic class shall be accepted with an exception class as its base (LR 8.10).
     - M
     - 0.8
   * - GEN-13
     - A generic protocol shall be accepted, satisfied by the classes whose members fit it for its type arguments (LR 8.10).
     - M
     - 0.8
   * - GEN-14
     - ``isinstance`` and a class pattern with a generic class shall narrow a variable of a base's type to the copies of the class the program makes (LR 8.10).
     - M
     - 0.8
   * - GEN-15
     - A class derived from a copy of a generic class shall inherit the generic class's class methods, and a dataclass derived from a copy of a generic dataclass its fields (LR 8.10).
     - M
     - 0.8
   * - GEN-16
     - Type parameters shall be accepted on a special method, on a property, and on a method that overrides or is overridden by one with other type parameters or in a generic class, and a class method with type parameters shall be callable through an instance; a type parameter that no value a call passes gives shall take its default (LR 8.10).
     - M
     - 0.8
   * - GEN-17
     - A protocol shall be usable as the base of a class, with properties, static methods, class methods, class variables and defaults, and in the signatures of its own methods; an attribute shall be assignable through a protocol value, and a value of a built-in type shall be held as a protocol (LR 8.10).
     - M
     - 0.8
   * - GEN-18
     - A comparison of values whose type holds a type parameter without a bound shall be accepted in a generic function and checked in each copy the program makes of it.
     - M
     - 0.8
   * - GEN-19
     - A call of a generic class where a copy of that class is declared shall make that copy, its arguments checked against the copy's types, so a call whose arguments give no type parameter, such as ``defaultdict(list)`` where ``defaultdict[str, list[int]]`` is declared, is accepted (LR 8.10).
     - M
     - 0.8
   * - GEN-20
     - ``args`` and ``kwargs`` of ``*args: P.args, **kwargs: P.kwargs`` shall be values as well as passed on: a tuple of the arguments the caller gave by position and a dict of those it gave by name, as CPython makes them (LR 8.10).
     - M
     - 0.8
   * - GEN-21
     - Generic functions and classes written with ``typing.TypeVar`` and ``Generic`` base classes, as code before PEP 695 writes them, shall be accepted with the meaning of the type parameter lists they stand for (LR 8.10).
     - M
     - 0.8

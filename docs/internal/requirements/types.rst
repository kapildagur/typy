4.2 Types and annotations
=========================

.. list-table::
   :header-rows: 1
   :widths: 11 69 10 10

   * - ID
     - Requirement
     - Priority
     - Release
   * - TYP-01
     - Compiled code shall never use a value as a value of another type.
     - M
     - 0.5
   * - TYP-02
     - The checker shall refuse a program where it cannot prove the type of a value at a use, through ``typing.Any``, ``typing.cast``, an override that accepts less than its base, or a dynamic feature, rather than check the value when the program runs.
     - M
     - 0.5
   * - TYP-03
     - Every function parameter except ``self`` and ``cls``, and every function return that TYP-28 does not infer, shall carry a type annotation (LR 8.7).
     - M
     - 0.5
   * - TYP-04
     - A local variable without an annotation shall take the type of its first assignment (LR 7.2).
     - M
     - 0.5
   * - TYP-05
     - Assigning a value of another type to a variable shall be refused (LR 7.2).
     - M
     - 0.5
   * - TYP-06
     - Type inference shall stay within one function; it shall not use the bodies of other functions, except for the results TYP-28 and TYP-35 infer from ``return`` statements.
     - M
     - 0.5
   * - TYP-07
     - An empty list, dict or set display shall take its item types from an annotation, or from its first use as TYP-29 infers them, and one with neither shall be refused (LR 6.2.5).
     - M
     - 0.6
   * - TYP-08
     - The annotations ``list[T]``, ``dict[K, V]``, ``set[T]``, ``tuple[...]`` and ``T | None`` shall be accepted (LR 3.3.5).
     - M
     - 0.6
   * - TYP-09
     - A value of type ``T | None``, or of a union of classes, shall narrow after ``isinstance`` tests.
     - M
     - 0.8
   * - TYP-10
     - A name annotated ``Final`` shall not be assigned again.
     - M
     - 0.8
   * - TYP-11
     - An ``int`` value shall be accepted where a ``float`` is declared, and an ``int`` or a ``float`` where a ``complex`` is declared, as the typing specification has it, and shall keep its own type as CPython keeps it: ``x: float = 1`` prints ``1``. Arithmetic that mixes ``int`` and ``float`` gives a ``float``, as in Python (EXP-02, ADR-0015).
     - M
     - 0.5
   * - TYP-12
     - A value whose type the program gives neither by an annotation nor by inference shall be refused.
     - M
     - 0.5
   * - TYP-13
     - The type of an expression shall be fixed when the program is compiled, and a value shall carry no type information of its own beyond the type object a heap object refers to and the class a value held in a place of a union, or of type ``object``, keeps beside it (ADR-0015, ADR-0036).
     - M
     - 0.5
   * - TYP-14
     - A read of a local variable shall be refused unless the variable is assigned on every path that reaches the read, so ``UnboundLocalError`` cannot occur (LR 4.2.2).
     - M
     - 0.5
   * - TYP-15
     - A local variable or parameter of type ``T | None`` shall narrow to ``T`` where an ``is None`` or ``is not None`` test, or a truth test that holds, shows it is not ``None``, and using it as ``T`` anywhere else shall be refused.
     - M
     - 0.6
   * - TYP-16
     - Annotations that join two or more types other than ``None`` with ``|``, such as ``int | str``, shall be accepted, with narrowing by ``isinstance`` (TYP-09, LR 3.3.5).
     - M
     - 0.8
   * - TYP-17
     - The annotations ``Iterator[T]`` and ``Iterable[T]``, imported from ``collections.abc`` or ``typing``, shall be accepted for iterators and for the built-in iterables of items of type ``T``.
     - M
     - 0.7
   * - TYP-18
     - One value assigned to several targets, as in ``a = b[0] = value``, shall be converted to each target's type, such as the union an item holds (LR 7.2).
     - M
     - 0.8
   * - TYP-19
     - The names ``Iterable`` and ``Iterator`` of ``typing`` and ``collections.abc``, and ``List``, ``Dict``, ``Set``, ``Tuple``, ``Type``, ``Optional[...]`` and ``Union[...]`` of ``typing``, shall be accepted as the classes of ``isinstance`` and of a class pattern, with CPython's answers.
     - M
     - 0.9
   * - TYP-20
     - The names of ``typing`` and ``collections.abc``, alone or given type arguments, a built-in class given type arguments, and a union of types written with ``|``, shall be values of their own: stored, passed, compared and written as CPython writes them, where every oracle from the program's floor writes them alike; so shall a type alias that a function or a class defines, an alias given its type arguments, and an alias's ``__value__`` and ``__type_params__``.
     - M
     - 0.9
   * - TYP-21
     - An operation on a union whose members the runtime cannot tell apart by class or kind, such as two iterators, two file kinds or an iterable, shall be accepted.
     - M
     - 0.9
   * - TYP-22
     - A class whose ``__next__`` returns ``T`` and whose ``__iter__`` returns the instance shall be an ``Iterator[T]``, and a class whose ``__iter__`` returns an ``Iterator[T]`` an ``Iterable[T]``, as ``typing`` reads the protocols, so its instances are held and passed where those are expected.
     - M
     - 0.9
   * - TYP-23
     - ``Generator`` of ``typing`` and ``collections.abc`` shall be accepted as the class of ``isinstance`` and of a class pattern, and a value of type ``Iterable[T]`` shall be testable against ``Iterator`` and ``Generator``, with CPython's answers.
     - M
     - 0.9
   * - TYP-24
     - A typing value shall have the annotations ``types.GenericAlias``, ``types.UnionType`` and ``typing.TypeAliasType`` where every oracle from the program's floor gives it that class, and shall be callable, testable with ``isinstance`` when held in a variable, and read through ``type()``, ``__origin__``, ``__args__``, ``__name__``, ``typing.get_origin`` and ``typing.get_args`` as CPython reads them; so shall the attributes of a type parameter, and an alias a function defines given its type arguments.
     - M
     - 0.11
   * - TYP-25
     - A parameter, variable, attribute, collection item or result annotated ``object`` shall hold a value of any type, support ``==``, ``!=``, ``is``, ``hash``, ``str``, ``repr``, truth, ``type()`` and ``isinstance``, and narrow by ``isinstance``, a class pattern and ``type(x) is C``, as Java narrows ``Object`` (LR 3.1).
     - M
     - 0.11
   * - TYP-26
     - ``typing.cast(T, value)`` shall be accepted where the checker proves that ``value`` is a ``T``, and refused elsewhere (TYP-02), as CPython does not check a cast when the program runs.
     - M
     - 0.11
   * - TYP-28
     - A module-level function or an instance method without a result annotation, other than a generator function, one that calls itself, a method that overrides or is overridden, a special method, a property, a method of a generic class or of a protocol, and a function a library exports, shall return the type its ``return`` statements give (LR 8.7).
     - M
     - 0.11
   * - TYP-29
     - An unannotated local variable assigned an empty list, dict or set display shall take its item types from the first statement of the same function that adds to it (LR 7.2).
     - M
     - 0.11
   * - TYP-30
     - ``typing.Literal`` of ``int``, ``str``, ``bytes``, ``bool`` and ``None`` constants shall be accepted, a constant passing for its literal type and ``==``, ``in`` and ``match`` narrowing to it.
     - M
     - 0.11
   * - TYP-31
     - ``typing.overload`` shall be accepted on module functions and instance methods, each call checked against the first signature that takes its arguments and the body against every signature.
     - M
     - 0.11
   * - TYP-32
     - ``typing.Self`` shall be accepted in the parameters and the result of an instance or a class method as the class the method is called through.
     - M
     - 0.11
   * - TYP-33
     - A module function annotated to return ``typing.TypeGuard[T]`` or ``typing.TypeIs[T]``, of a ``T`` a test of the value's class tells apart, shall narrow its first argument, a variable, where a call of it is tested, as CPython's type system reads them; a guard whose body the checker cannot prove returns ``True`` only for a ``T`` shall be refused (TYP-02).
     - M
     - 0.11
   * - TYP-34
     - A class derived from ``typing.TypedDict`` shall be accepted, its instances being dicts whose keys it names and whose values it types, with ``total``, ``Required``, ``NotRequired`` and ``ReadOnly``.
     - M
     - 0.11
   * - TYP-35
     - A nested function without a result annotation shall return the type its ``return`` statements give where its ``def`` runs, unless it is a generator function, calls itself, has type parameters of its own or reads a name assigned only after its ``def`` (LR 8.7).
     - M
     - 0.11
   * - TYP-36
     - A statement that cannot run, because one before it in its block leaves the block or because a test of ``True``, ``False``, ``isinstance``, a class pattern, ``is None`` or ``is not None`` that the static types decide rules it out, shall be neither checked nor compiled, as CPython runs the program (LR 8.7).
     - M
     - 0.11
   * - TYP-37
     - ``typing.overload`` shall be accepted on static, class and special methods, inside functions and blocks, with decorated or generic implementations, in generic and protocol classes, on a method a derived class overrides, and in calls that unpack with ``*`` or ``**``.
     - M
     - 0.11
   * - TYP-38
     - ``typing.Self`` shall be accepted in a static method, in a generic or a protocol class, in an attribute's annotation, and inside another type such as ``list[Self]``.
     - M
     - 0.11
   * - TYP-39
     - ``TypeGuard[T]`` and ``TypeIs[T]`` shall be accepted of a ``T`` a test of the value's class does not tell apart, such as ``list[int]``, and as a method's result.
     - M
     - 0.11
   * - TYP-40
     - Each narrowing of an optional value that ``mypy --strict`` applies, such as in a loop over linked nodes, shall narrow the value in TyPy as well.
     - M
     - 0.11
   * - TYP-41
     - A string inside an annotation, such as ``list["Node"]`` or ``"Node" | None``, shall be read as the annotation it holds, as a string that is a whole annotation is.
     - M
     - 0.11
   * - TYP-43
     - The functional form ``TypedDict(name, fields)``, a generic class derived from ``typing.TypedDict``, and ``**`` of a mapping in a call of a ``TypedDict`` class shall be accepted, as CPython makes and reads them.
     - M
     - 0.11
   * - TYP-44
     - The items of a list, set or dict display and the results of a comprehension that mix ``bool``, ``int`` and ``float`` shall take the wider type, ``int`` for ``bool`` and ``int`` and ``float`` once any is a ``float``, as mypy joins them.
     - M
     - 0.11
   * - TYP-45
     - The two branches of a conditional expression and the values of ``and`` and ``or`` that mix ``bool``, ``int`` and ``float`` shall take the wider type, ``int`` for ``bool`` and ``int`` and ``float`` once any is a ``float``, as mypy joins them, each value keeping its own class, as CPython keeps it.
     - M
     - 0.5
   * - TYP-46
     - A ``bool`` value shall be accepted where an ``int`` or a ``float`` is declared, and shall keep its own class, as CPython keeps it: ``x: int = True`` prints ``True``, and ``x + 1`` is ``2``.
     - M
     - 0.5

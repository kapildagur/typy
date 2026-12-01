4.10 Classes
============

.. list-table::
   :header-rows: 1
   :widths: 11 69 10 10

   * - ID
     - Requirement
     - Priority
     - Release
   * - CLS-01
     - Classes with methods and an ``__init__`` shall be accepted, each instance attribute declared in the class body or by an assignment to ``self`` in a method of the class, as mypy reads them, and a read of an attribute not yet assigned shall raise CPython's ``AttributeError`` (LR 8.8).
     - M
     - 0.6
   * - CLS-02
     - Adding an attribute that the class does not declare shall be refused (LR 3.3.2).
     - M
     - 0.6
   * - CLS-03
     - Classes derived from ``Exception`` and its subclasses shall be accepted (LR 8.8).
     - M
     - 0.7
   * - CLS-04
     - Single inheritance between user classes shall be accepted, with overriding methods type checked against the base (LR 8.8).
     - M
     - 0.8
   * - CLS-05
     - ``@dataclass``, including ``frozen``, ``order`` and ``field(default=...)``, shall be accepted.
     - M
     - 0.8
   * - CLS-06
     - ``@property``, ``@staticmethod`` and ``@classmethod`` shall be accepted (LR 3.3.2).
     - M
     - 0.8
   * - CLS-07
     - Operator methods such as ``__add__``, ``__eq__``, ``__lt__``, ``__len__``, ``__getitem__`` and ``__contains__`` shall be called for the matching operators (LR 3.3).
     - M
     - 0.8
   * - CLS-08
     - ``__str__`` and ``__repr__`` shall be used by ``str()``, ``repr()``, ``print()`` and f-strings (LR 3.3.1).
     - M
     - 0.6
   * - CLS-09
     - ``isinstance`` shall be accepted with a class or a tuple of classes.
     - M
     - 0.8
   * - CLS-10
     - Every type, built in or a class, shall have a type object that names it and its base, and the chain of bases of every type shall end at ``object``.
     - M
     - 0.6
   * - CLS-11
     - Class variables, given a value in the class body, shall be accepted.
     - M
     - 0.8
   * - CLS-12
     - ``type(x)`` shall give the type object of the value ``x``, and a class name or the name of a built-in type shall be its type object as a value; a type object shall print as ``<class 'name'>``, give its name as ``__name__``, and compare with ``is``, ``is not``, ``==`` and ``!=``.
     - M
     - 0.6
   * - CLS-13
     - A class derived from an exception class shall be accepted with new methods and attributes and with its own ``__init__``, ``__str__`` and ``__repr__`` (LR 8.8).
     - M
     - 0.8
   * - CLS-14
     - ``super().__init__(...)`` shall be accepted in the ``__init__`` of an exception class and shall set the exception's arguments.
     - M
     - 0.7
   * - CLS-15
     - ``field(default_factory=f)`` in a dataclass shall call ``f``, a class or a function that takes no arguments, for each instance whose ``__init__`` is given no value for the field.
     - M
     - 0.8
   * - CLS-16
     - A dataclass that is frozen with ``eq=True``, or given ``unsafe_hash=True``, shall hash as the tuple of its fields, and one with ``eq=True`` that is neither shall be unhashable, as CPython's ``dataclasses`` writes ``__hash__``.
     - M
     - 0.8
   * - CLS-17
     - ``@dataclass`` shall accept the options ``init``, ``repr``, ``unsafe_hash`` and ``slots``.
     - M
     - 0.8
   * - CLS-18
     - A value of type ``type[C]`` shall hold ``C`` or a class derived from it, and ``isinstance`` and a class pattern shall accept a class held in a variable or computed.
     - M
     - 0.8
   * - CLS-19
     - ``issubclass`` shall be accepted with a class or a tuple of classes.
     - M
     - 0.8
   * - CLS-20
     - An augmented assignment to an instance shall call the class's in-place method, such as ``__iadd__``, and the binary method when the class has none, as CPython does.
     - M
     - 0.8
   * - CLS-21
     - An operator or comparison method that returns ``NotImplemented`` shall give way to the reflected method, and then to CPython's default or its ``TypeError``.
     - M
     - 0.8
   * - CLS-22
     - Comparison and hash methods that may raise, a chain such as ``a < b < c`` of instances, and an operator whose method and reflected method return different types shall be accepted.
     - M
     - 0.8
   * - CLS-23
     - ``in`` on an instance whose class has no ``__contains__`` shall iterate it, and an instance shall be sliced through its ``__getitem__``, as CPython does.
     - M
     - 0.8
   * - CLS-24
     - The truth of an instance shall come from the ``__bool__`` or ``__len__`` of its own class, also where its static type is a base or a union that tests truth otherwise, and in ``any`` and ``all``.
     - M
     - 0.8
   * - CLS-25
     - A class method shall be callable through an instance and through a subclass defined in another module, a class variable shall be assignable through a subclass, and a static method shall be callable through any expression that gives its class or an instance.
     - M
     - 0.8
   * - CLS-26
     - ``super(Class, instance)`` shall be accepted with any class of the instance's chain of bases.
     - M
     - 0.8
   * - CLS-27
     - A class derived from ``typing.NamedTuple`` shall be accepted, its fields read by name and by position, and its values compared, hashed and written as CPython's are.
     - M
     - 0.11
   * - CLS-28
     - ``@dataclass`` shall accept the options ``kw_only`` and ``weakref_slot`` and options given other than as ``True`` or ``False``, ``field`` its options ``init``, ``repr``, ``hash``, ``compare``, ``kw_only`` and ``metadata``, and a generic dataclass a field with a ``default_factory``.
     - M
     - 0.11
   * - CLS-29
     - ``super(Class, instance)`` shall be accepted with an instance other than the method's own, and outside a method.
     - M
     - 0.11
   * - CLS-30
     - A class method of a generic class shall be callable through an instance.
     - M
     - 0.11
   * - CLS-31
     - A class variable shall be assignable through a variable that holds a class derived from the class that gives it, such as ``cls`` in a class method, giving that class one of its own.
     - M
     - 0.11
   * - CLS-32
     - An augmented assignment shall call the in-place method that only a class derived from its target's class defines, when the target holds an instance of that class.
     - M
     - 0.11
   * - CLS-33
     - An operator or comparison method that may return both ``None`` and ``NotImplemented`` shall be accepted.
     - M
     - 0.11
   * - CLS-34
     - An override whose parameter is held otherwise than its base method's, such as ``int | None`` for ``int``, shall be accepted with a default of its own for that parameter.
     - M
     - 0.11
   * - CLS-35
     - A static method that overrides a method, or a method that overrides a static method, shall be accepted with a parameter or result held otherwise than the one it overrides.
     - M
     - 0.11
   * - CLS-36
     - ``super()`` shall be usable as a value: held in a variable, passed and returned.
     - M
     - 0.11
   * - CLS-37
     - A class derived from an abstract collection of ``collections.abc``, such as ``Sequence``, shall be accepted, with the mixin methods it inherits.
     - M
     - 0.11
   * - CLS-38
     - A class decorator other than ``@dataclass`` shall be accepted when its type shows that it returns the class it is given, such as ``def register[T](cls: T) -> T``.
     - M
     - 0.11
   * - CLS-39
     - A value of type ``type[C]`` that may hold a class derived from ``C`` shall be callable, and its class methods and class variables reachable through it, as CPython reaches those of the class it holds.
     - M
     - 0.11
   * - CLS-40
     - A class pattern with a class held in a variable shall accept positional sub-patterns, read by the ``__match_args__`` of the class it holds.
     - M
     - 0.11
   * - CLS-41
     - A named tuple made by a call, such as ``NamedTuple("P", [("x", int)])``, a subclass of a named tuple with ``__new__``, ``__init__`` or attributes of its own, and a named tuple whose class defines ``__len__``, ``__getitem__``, ``__iter__`` or ``__contains__`` shall be accepted.
     - M
     - 0.11
   * - CLS-42
     - A named tuple shall be accepted where a plain tuple type or an abstract collection is expected, keeping its class.
     - M
     - 0.11
   * - CLS-43
     - A named tuple shall have ``_make`` and ``_field_defaults``, and its ``_replace`` shall be a value, be called through its class and take ``**`` arguments, as CPython's are and do.
     - M
     - 0.11
   * - CLS-44
     - A class derived from ``enum.Enum``, ``IntEnum``, ``StrEnum``, ``Flag`` or ``IntFlag`` shall be accepted, with its members, ``name``, ``value``, ``auto()``, iteration, ``len``, lookup by value and by name, comparison, hashing and the ``Flag`` operators as CPython gives them.
     - M
     - 0.11
   * - CLS-45
     - A class derived from ``abc.ABC`` shall accept ``@abstractmethod``, and making an instance of a class that leaves an abstract method without an override shall be refused where the class is named and raise CPython's ``TypeError`` otherwise; a call through ``super()`` or the class of an abstract method whose body gives no value, where its result does not hold ``None``, shall be refused.
     - M
     - 0.11
   * - CLS-46
     - A class method called through ``super()`` shall run with the class of the instance as ``cls`` also when a class derived from the class of the enclosing method defines the class method again.
     - M
     - 0.11
   * - CLS-47
     - An enum class with a member annotated, assigned with several targets or a tuple of names, or of ``auto(value)``, an ``IntEnum`` member of a ``str`` ``int()`` reads, ``_ignore_`` and ``_order_``, a flag member of several bits or of ``0``, a class derived from ``str`` or ``int`` and ``Enum``, ``@unique``, ``_missing_``, and a class derived from an enum class without members that is no flag shall be accepted as CPython gives it, and a ``_sunder_`` member name refused with CPython's error.
     - M
     - 0.11
   * - CLS-48
     - A class shall be accepted with ``dict[K, V]`` or ``list[T]`` as its base, its instances dicts or lists with the base's methods, held where the base is declared (CLS-49); it shall define ``__missing__``, ``__init__`` and methods of its own.
     - M
     - 0.11
   * - CLS-49
     - A class derived from ``dict`` or ``list`` shall define the methods and operators of its base again, each called where CPython calls it (CLS-58), and an instance of such a class shall be accepted where its base is declared (ADR-0017).
     - M
     - 0.11
   * - CLS-50
     - A class shall define ``__float__``, ``__int__``, ``__round__``, ``__floor__``, ``__ceil__``, ``__trunc__``, ``__divmod__``, ``__rdivmod__`` and ``__format__``, which ``float()``, ``int()``, ``round()``, ``math.floor``, ``math.ceil``, ``math.trunc``, ``divmod()`` and formatting call as CPython calls them.
     - M
     - 0.11
   * - CLS-51
     - A class variable shall be declared in the class body as ``ClassVar[T]`` without a value and assigned at module level after the class statement, as CPython's ``datetime`` assigns ``date.min``; a read in a function before that assignment shall raise CPython's ``AttributeError``, and one at module level shall be refused as a module variable's is.
     - M
     - 0.11
   * - CLS-52
     - An override shall take parameters after its base method's when each has a default or is ``*args`` or ``**kwargs``, and a call through the base shall leave them to their defaults.
     - M
     - 0.11
   * - CLS-53
     - A class shall define ``__fspath__``, returning a ``str`` or a ``bytes``, which ``os.fspath``, the functions of ``os.path`` and ``open`` call as CPython does, and an instance of it shall be held where ``os.PathLike`` is declared; ``open`` shall take a ``bytes`` path too, read as ``os.fsdecode`` reads it.
     - M
     - 0.11
   * - CLS-54
     - A class body shall accept the statements CPython runs there: assignments to several names or by unpacking, ``if``, ``for``, ``while``, ``try`` and expression statements, each name they bind becoming a class variable (LR 8.8).
     - M
     - 0.11
   * - CLS-55
     - A class defined inside a function, a class or a block shall be accepted, a new class object made each time its ``class`` statement runs, as in CPython (LR 8.8).
     - M
     - 0.11
   * - CLS-56
     - ``__del__`` shall be called when an instance's last reference goes, and by the cycle collector for an instance in a cycle, as CPython calls it (LR 3.3.1).
     - M
     - 0.11
   * - CLS-57
     - ``__call__``, ``__index__``, ``__reversed__``, ``__bytes__``, ``__complex__``, ``__length_hint__``, ``__init_subclass__``, ``__set_name__`` and ``__class_getitem__`` shall be accepted and called where CPython calls them (LR 3.3).
     - M
     - 0.11
   * - CLS-58
     - A class derived from ``dict`` or ``list`` shall define ``__eq__`` without ``__ne__``, and ``__bool__``, ``__iter__``, ``__len__``, ``__contains__``, ``__getitem__`` and ``__setitem__`` again, each called where CPython calls it (CLS-49, LR 3.3).
     - M
     - 0.11
   * - CLS-59
     - A class with several bases shall be accepted, with CPython's method resolution order, ``super()`` following it, and instances laid out so the methods of each base read their attributes (ADR-0018, LR 8.8).
     - M
     - 0.12
   * - CLS-60
     - ``__get__``, ``__set__`` and ``__delete__`` of the class of a class attribute shall be called when an instance or the class reads, assigns or deletes the attribute, as CPython calls a descriptor's methods (LR 3.3.2).
     - M
     - 0.11
   * - CLS-61
     - ``__getattr__``, ``__getattribute__``, ``__setattr__`` and ``__delattr__`` shall be called where CPython calls them (ADR-0019, LR 3.3.2).
     - M
     - 0.12
   * - CLS-62
     - An attribute its class declares shall be deleted from an instance or a class by ``del`` or ``delattr``, after which a read raises CPython's ``AttributeError`` (ADR-0019); adding an attribute the class does not declare (CLS-02), or replacing a method of a class while the program runs, shall be refused, since no annotation gives what a read then finds (LR 3.3.2).
     - M
     - 0.12
   * - CLS-63
     - A metaclass, the keywords of a class statement, and a class decorator that returns another object than the class it is given shall be accepted where the checker knows the class they make, each class made as CPython makes it (ADR-0016); ``type()`` with three arguments shall be refused, since no annotation gives the attributes of the class it makes (LR 3.3.3).
     - M
     - 0.12
   * - CLS-64
     - An enum class with members of other values than constants, such as a ``float`` or a computed value, with ``__init__``, ``__new__`` or ``_generate_next_value_``, with members named ``name`` or ``value``, with other decorators than ``@unique`` or with type parameters, derived from ``ReprEnum``, with the ``boundary`` keyword, with other bases than one ``str`` or ``int`` mixin, or derived from a flag without members, and the names ``member``, ``nonmember`` and ``verify`` of ``enum``, shall be accepted as CPython gives them.
     - M
     - 0.11
   * - CLS-65
     - Every other method whose name begins and ends with two underscores shall be accepted, and called where CPython calls it, such as ``__post_init__`` of a dataclass, ``__replace__``, ``__sizeof__``, ``__dir__``, ``__getstate__``, ``__setstate__`` and ``__reduce__``.
     - M
     - 0.11

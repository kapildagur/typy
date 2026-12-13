4.7 Expressions
===============

.. list-table::
   :header-rows: 1
   :widths: 11 69 10 10

   * - ID
     - Requirement
     - Priority
     - Release
   * - EXP-01
     - Expressions shall evaluate in the order the Language Reference defines (LR 6.16).
     - M
     - 0.5
   * - EXP-02
     - ``+``, ``-``, ``*``, ``/``, ``//``, ``%`` and ``**`` shall give Python's results for ``int`` and ``float``, including ``/`` on two ``int`` values returning ``float`` and ``%`` taking the sign of the divisor (LR 6.7).
     - M
     - 0.5
   * - EXP-03
     - Division or modulo by zero, for ``int`` and for ``float``, shall raise ``ZeroDivisionError`` (LR 6.7).
     - M
     - 0.5
   * - EXP-04
     - ``x ** y`` shall have the type of CPython's result where it is one class: for ``int`` operands an ``int`` when the exponent is a non-negative integer literal, and with a ``float`` operand a ``float`` when the exponent is an ``int`` or a literal with no fraction, or the base a literal of zero or more; other exponents are accepted by EXP-27 and EXP-31 (LR 6.5).
     - M
     - 0.5
   * - EXP-05
     - Shifts and bitwise operators shall give Python's results for ``int``, and a negative shift count shall raise ``ValueError`` (LR 6.8).
     - M
     - 0.5
   * - EXP-06
     - ``==`` and ``!=`` shall compare values of any two types, and ``<``, ``<=``, ``>`` and ``>=`` values whose types order them, with CPython's results, and a chained comparison shall evaluate each operand once (LR 6.10).
     - M
     - 0.5
   * - EXP-07
     - ``in`` and ``not in`` shall be accepted on ``str``, ``bytes``, ``list``, ``tuple``, ``dict`` and ``set`` (LR 6.10.2).
     - M
     - 0.6
   * - EXP-09
     - ``and`` and ``or`` shall short-circuit and return one of their operands, typed as the union of the types each operand can give, as mypy types them; where only the truth of the result is read, in a condition or under ``not``, each operand shall be tested for its truth in turn (LR 6.11).
     - M
     - 0.5
   * - EXP-10
     - Every value shall have CPython's truth: ``bool``, the numbers, ``str``, ``bytes``, the built-in containers and ``None`` as CPython defines it, an instance by its class's ``__bool__`` or ``__len__``, and any other object true (LR 6.11).
     - M
     - 0.5
   * - EXP-11
     - A conditional expression ``x if c else y`` shall be accepted, typed as the wider number type where its branches mix ``bool``, ``int`` and ``float`` (TYP-44), and as the union of the types of its branches otherwise (LR 6.13).
     - M
     - 0.5
   * - EXP-12
     - List, dict and set comprehensions shall be accepted, each with its own scope (LR 6.2.6).
     - M
     - 0.6
   * - EXP-13
     - Assignment expressions ``:=`` shall be accepted (LR 6.12).
     - M
     - 0.9
   * - EXP-14
     - ``lambda`` expressions shall be accepted where the expected type is a ``Callable`` (LR 6.14).
     - M
     - 0.9
   * - EXP-15
     - Generator expressions shall be accepted, evaluating the first iterable where the expression runs and the rest as the generator runs, as CPython does (LR 6.2.7).
     - M
     - 0.9
   * - EXP-16
     - Calls with positional, keyword and default arguments shall be accepted, and default values shall be evaluated once, when the function is defined (LR 6.3.3).
     - M
     - 0.5
   * - EXP-17
     - ``*args`` and ``**kwargs`` parameters with annotated element types shall be accepted, and so shall unpacking with ``*`` and ``**`` in calls of the program's functions, methods and classes and with ``*`` in calls of ``print``, binding as CPython binds them, in list, tuple, set and dict displays, and in assignment targets (LR 8.7).
     - M
     - 0.9
   * - EXP-18
     - An assignment expression inside a generator expression shall bind the variable of the function around it, as CPython binds it (LR 6.12).
     - M
     - 0.9
   * - EXP-19
     - ``*`` of a tuple display or of a variable that holds a fixed tuple, and ``**`` of a dict display whose keys are ``str`` literals, shall be accepted in a call of a built-in function or method, of a function value, of a method through a protocol value and of an exception class, binding as CPython binds them (LR 6.3.3).
     - M
     - 0.9
   * - EXP-20
     - A default value other than a constant, such as ``-1``, a tuple or a call, shall be accepted and evaluated once, when the function is defined (LR 6.3.3).
     - M
     - 0.9
   * - EXP-21
     - ``**`` shall be accepted in a call of a function value, binding the keywords by the names of the function the value holds, as CPython binds them (LR 6.3.3).
     - M
     - 0.9
   * - EXP-22
     - ``*`` of any iterable shall be accepted in a call of a built-in function or method, of a function of a built-in module, of a function value, of a method through a protocol value and of an exception class, and ``**`` of any ``dict[str, V]`` in a call of ``print``, of a method through a protocol value and of an exception class, binding when the program runs as CPython binds them (LR 6.3.3).
     - M
     - 0.9
   * - EXP-23
     - A list, set or generator comprehension whose element is ``*iterable``, and a dict comprehension whose element is ``**mapping`` (PEP 798), shall unpack each into the result (LR 6.2.6.3).
     - M
     - 0.9
   * - EXP-24
     - ``**`` of any ``dict[str, V]`` shall be accepted in a call of a built-in function or method other than ``print`` and of a function of a built-in module, each key binding the keyword it names when the program runs, with CPython's error for a value its parameter does not take (LR 6.3.3).
     - M
     - 0.9
   * - EXP-25
     - The ``@`` and ``@=`` operators shall call ``__matmul__``, ``__rmatmul__`` and ``__imatmul__`` of a class that defines them, as the other binary operators call theirs (CLS-07, LR 6.7).
     - M
     - 0.11
   * - EXP-26
     - ``...`` shall be a value, the one ``Ellipsis`` object, with CPython's type and ``repr`` (LR 3.2.3).
     - M
     - 0.11
   * - EXP-27
     - ``int ** int`` whose exponent is not a non-negative integer literal shall be accepted with the type ``int | float``, giving CPython's ``int`` for an exponent of zero or more and its ``float`` for a negative one (LR 6.5).
     - M
     - 0.11
   * - EXP-28
     - A tuple shall repeat by ``*`` with an ``int``; a list or a tuple shall compare by ``==`` and ``!=`` with any list or tuple, and order by ``<``, ``<=``, ``>`` and ``>=`` with one of any length whose items order; and ``is`` and ``is not`` shall compare any two objects; each with CPython's results (LR 6.10).
     - M
     - 0.11
   * - EXP-29
     - A template string (PEP 750) shall evaluate to a ``string.templatelib.Template`` whose ``strings``, ``interpolations`` and ``values``, iteration and ``+`` are CPython's (LR 2.5.8).
     - M
     - 0.11
   * - EXP-31
     - ``x ** y`` with a ``float`` operand whose base may be negative and whose exponent may have a fraction shall be accepted with the type ``float | complex``, giving CPython's ``complex`` for a negative base and a finite exponent with a fraction, as ``(-8.0) ** (1 / 3)`` is ``(1.0000000000000002+1.7320508075688772j)`` (LR 6.5).
     - M
     - 0.11
   * - EXP-30
     - ``x is y`` shall be ``True`` exactly when ``x`` and ``y`` are one object; two values held without a heap allocation are one object when they have the same class and the same bits, so ``0.0 is -0.0`` is ``False`` and a NaN is itself (ADR-0036, LR 3.1).
     - M
     - 0.5

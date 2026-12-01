4.9 Functions
=============

.. list-table::
   :header-rows: 1
   :widths: 11 69 10 10

   * - ID
     - Requirement
     - Priority
     - Release
   * - FUN-01
     - Module-level function definitions shall be accepted (LR 8.7).
     - M
     - 0.5
   * - FUN-02
     - Recursion shall be accepted. Exhausting the stack shall end the program with ``RecursionError`` on standard error and exit status 1 (LR 8.7).
     - M
     - 0.5
   * - FUN-03
     - Keyword-only and positional-only parameters shall be accepted (LR 8.7).
     - M
     - 0.9
   * - FUN-04
     - Nested functions and closures shall be accepted, capturing variables as Python does (LR 4.2).
     - M
     - 0.9
   * - FUN-05
     - A function, nested function, ``lambda`` or method the program defines shall be a value of type ``Callable[[A, ...], R]``, stored, passed, returned, called and compared as CPython's are, and the ``key`` argument of ``sorted``, ``list.sort``, ``min`` and ``max`` shall take one; the methods of FUN-09 are excepted (LR 3.2.8).
     - M
     - 0.9
   * - FUN-06
     - User-defined decorators whose types can be checked shall be accepted on module-level and nested functions, the name bound to what the decorators return (LR 8.7).
     - M
     - 0.9
   * - FUN-07
     - A generator function shall be annotated to return ``Generator[Y, S, R]``, ``Iterator[Y]`` or ``Iterable[Y]`` of ``typing`` or ``collections.abc``, and a call of it shall give a generator object of that type; only ``Generator`` shall offer ``send``, ``throw`` and ``close``, and a result of type ``R``, as ``typing`` reads them; a generator suspended inside an ``except`` clause shall keep the exception it handles from its caller, as CPython does (LR 8.7).
     - M
     - 0.9
   * - FUN-08
     - A built-in function, a function of a standard library module TyPy provides other than ``ctypes`` (FFI-10), or a method of a built-in type shall be a value where a ``Callable`` is expected, such as ``sorted(words, key=len)``, with CPython's identity and text (LR 3.2.8).
     - M
     - 0.9
   * - FUN-09
     - A class method read as a value, a static method read through an instance whose subclasses define it again, a method read through a protocol value, and a method read through an instance whose subclass overrides it with parameters or a result held otherwise, shall be values as CPython's are (LR 3.2.8).
     - M
     - 0.9
   * - FUN-10
     - A nested function, ``lambda`` or generator expression inside a generic function or a function with a protocol parameter shall be accepted, with a copy for each set of types (LR 8.10).
     - M
     - 0.9
   * - FUN-11
     - A generator closed, or freed while it is suspended, shall raise ``GeneratorExit`` at its ``yield`` and run its ``except`` and ``finally`` clauses when CPython does; one that yields again then shall raise ``RuntimeError``, and one never started shall run nothing (LR 8.7).
     - M
     - 0.9
   * - FUN-12
     - A ``yield`` or ``yield from`` inside a larger expression, such as ``print((yield value))``, shall be accepted (LR 6.2.8).
     - M
     - 0.9
   * - FUN-13
     - A function of a module with ``*args`` or ``**kwargs`` parameters, or with parameters that have defaults, shall be a value where a ``Callable`` its parameters fit is expected, taking the arguments the ``Callable`` passes (LR 3.2.8).
     - M
     - 0.9
   * - FUN-14
     - A built-in type whose call TyPy types, such as ``int``, ``str`` or ``list``, shall be a value where a ``Callable`` is expected, such as ``map(int, words)`` or ``sorted(numbers, key=str)`` (LR 3.2.8).
     - M
     - 0.9
   * - FUN-15
     - User-defined decorators shall be accepted on methods, alone and together with ``@staticmethod``, ``@classmethod`` and ``@property`` (LR 8.7).
     - M
     - 0.9
   * - FUN-16
     - A class of the program or an exception class shall be a value where a ``Callable`` is expected, such as ``make: Callable[[int], Box] = Box``, its ``__init__`` taking the arguments the ``Callable`` passes (LR 3.2.8).
     - M
     - 0.9
   * - FUN-17
     - ``property``, ``staticmethod`` and ``classmethod``, and the objects they make, such as a property read through its class, shall be values as CPython's are (LR 3.2.8).
     - M
     - 0.9
   * - FUN-18
     - A nested function with type parameters of its own shall be accepted, with a copy for each set of types its calls give (LR 8.10).
     - M
     - 0.9
   * - FUN-19
     - A nested function, a method or a ``lambda`` with ``*args`` or ``**kwargs`` parameters, or with parameters that have defaults, shall be a value where a ``Callable`` its parameters fit is expected, taking the arguments the ``Callable`` passes (LR 3.2.8).
     - M
     - 0.9
   * - FUN-20
     - A function defined inside an ``if``, ``for``, ``while``, ``try`` or ``with`` block of a module shall be accepted, its name bound when its ``def`` statement runs (LR 8.7).
     - M
     - 0.9
   * - FUN-21
     - ``async def``, ``await``, ``async for``, ``async with``, asynchronous generators and asynchronous comprehensions shall be accepted, with an ``asyncio`` that gives its event loop, tasks, ``gather``, ``sleep``, queues and locks (LR 8.9).
     - M
     - 0.12

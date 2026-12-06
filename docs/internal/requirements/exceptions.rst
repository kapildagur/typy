4.12 Exceptions
===============

.. list-table::
   :header-rows: 1
   :widths: 11 69 10 10

   * - ID
     - Requirement
     - Priority
     - Release
   * - EXC-01
     - Raising and catching exceptions shall follow the Language Reference, including matching on base classes (LR 4.3).
     - M
     - 0.7
   * - EXC-02
     - The built-in exception classes the runtime raises shall exist with their Python names: ``ArithmeticError``, ``AssertionError``, ``EOFError``, ``IndexError``, ``KeyError``, ``OverflowError``, ``RecursionError``, ``RuntimeError``, ``StopIteration``, ``SystemExit``, ``TypeError``, ``UnicodeDecodeError``, ``UnicodeEncodeError``, ``ValueError``, ``ZeroDivisionError``, ``OSError`` with each of its subclasses, and their bases (LR 4.3).
     - M
     - 0.7
   * - EXC-03
     - An exception that is not raised shall cost no more than a compare and branch at each call that may raise.
     - M
     - 0.7
   * - EXC-04
     - Exception chaining with ``from`` and the implicit context shall be kept, and shown in the uncaught exception output (LR 7.8).
     - M
     - 0.7
   * - EXC-05
     - An exception shall not cross a function exported to C (FFI-05): a ``SystemExit`` shall end the process with its status, and any other exception shall abort it with the exception printed.
     - M
     - 0.10
   * - EXC-06
     - A ``return``, ``break`` or ``continue`` that leaves a ``finally`` block shall be refused, as PEP 765 has CPython warn about it (LR 8.4.4).
     - M
     - 0.7
   * - EXC-07
     - A ``raise`` without an expression shall re-raise the exception being handled, and raise CPython's ``RuntimeError`` where none is (LR 7.8).
     - M
     - 0.7
   * - EXC-08
     - ``str()``, ``repr()``, ``print()`` and f-strings of an exception shall give CPython's text, computed from the arguments it was built with.
     - M
     - 0.7
   * - EXC-09
     - An ``except`` clause shall name an exception class, a tuple of them, or an expression of the type of either, with or without ``as``, or nothing for a bare ``except`` (LR 8.4.1).
     - M
     - 0.7
   * - EXC-10
     - ``NotImplementedError`` and ``AttributeError`` shall exist with their Python names and bases, for programs to raise.
     - M
     - 0.7
   * - EXC-11
     - The ``args`` attribute of an exception shall give the tuple of its arguments.
     - M
     - 0.7
   * - EXC-13
     - The ``code`` attribute of ``SystemExit`` shall give the argument it was built with, or ``None`` without one.
     - M
     - 0.7
   * - EXC-14
     - ``OSError`` and its subclasses built with two to five arguments shall give the subclass for the ``errno``, and the attributes ``errno``, ``strerror`` and ``filename``, as CPython does.
     - M
     - 0.8
   * - EXC-15
     - ``args`` of an exception and ``code`` of a ``SystemExit`` shall be values of their own: stored, passed, indexed and iterated.
     - M
     - 0.8
   * - EXC-16
     - An ``OSError`` shall take arguments of any type, more than five of them, and two or more through ``super().__init__``, as CPython does.
     - M
     - 0.8
   * - EXC-17
     - ``args`` of an exception shall hold the ``args`` of an exception of a related class, a type that nests without end, as CPython allows.
     - M
     - 0.11
   * - EXC-18
     - ``characters_written`` of a ``BlockingIOError``, and a number as the third argument of ``OSError`` or ``BlockingIOError``, shall behave as CPython's do.
     - M
     - 0.11
   * - EXC-19
     - The text and the class of an ``OSError`` the C library reports shall be those CPython gives on the program's operating system: on macOS, ``strerror``'s text and macOS's error numbers.
     - M
     - 0.10
   * - EXC-20
     - The special methods an exception class of the program defines, such as ``__eq__``, ``__lt__``, ``__hash__`` and ``__len__``, shall be called by the operators and the built-in functions as they are for other classes.
     - M
     - 0.11
   * - EXC-21
     - ``ExceptionGroup``, ``BaseExceptionGroup`` and ``except*`` clauses shall be accepted, with CPython's matching, splitting and nesting of groups and its report of an uncaught group (LR 8.4).
     - M
     - 0.11
   * - EXC-22
     - The built-in exception classes ``BufferError``, ``FloatingPointError``, ``IndentationError``, ``KeyboardInterrupt``, ``MemoryError``, ``ModuleNotFoundError``, ``ReferenceError``, ``StopAsyncIteration``, ``SyntaxError``, ``SystemError``, ``TabError``, ``UnboundLocalError``, ``UnicodeTranslateError``, ``PythonFinalizationError`` and ``ImportCycleError`` shall exist with CPython's bases, and ``UnicodeDecodeError``, ``UnicodeEncodeError`` and ``UnicodeTranslateError`` shall be made from the arguments CPython takes (LR 4.3).
     - M
     - 0.11
   * - EXC-23
     - An exception shall have ``args``, ``with_traceback``, ``add_note`` and ``__notes__``; ``StopIteration`` its ``value``, ``SystemExit`` its ``code``, ``ImportError`` its ``msg``, ``name``, ``path`` and ``name_from``, ``AttributeError`` its ``name`` and ``obj``, ``NameError`` its ``name``, and ``SyntaxError`` its ``msg``, ``filename``, ``lineno``, ``offset``, ``text``, ``end_lineno`` and ``end_offset``; each given by the positional or keyword arguments CPython takes (LR 4.3).
     - M
     - 0.11
   * - EXC-24
     - An uncaught exception shall be written to standard error as CPython writes its traceback: ``Traceback (most recent call last):``, then for each frame from the outermost its line ``File "PATH", line N, in NAME``, then the exception's line (STD-07); the source line and its markers are left out (ADR-0041).
     - M
     - 0.5
   * - EXC-25
     - Every built-in exception and warning class of Python 3.15 shall exist with its name and its bases, for programs to raise, catch and derive from.
     - M
     - 0.7

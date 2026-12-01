4.8 Statements
==============

4.8.1 Simple statements
-----------------------

.. list-table::
   :header-rows: 1
   :widths: 11 69 10 10

   * - ID
     - Requirement
     - Priority
     - Release
   * - SMT-01
     - Assignment, annotated assignment and augmented assignment shall be accepted (LR 7.2).
     - M
     - 0.5
   * - SMT-02
     - Unpacking assignment to several targets shall be accepted for tuples and lists (LR 7.2).
     - M
     - 0.6
   * - SMT-03
     - ``pass``, ``return``, ``break`` and ``continue`` shall be accepted (LR 7.4).
     - M
     - 0.5
   * - SMT-04
     - ``assert`` shall raise ``AssertionError`` when its test is false, in every build mode (LR 7.3).
     - M
     - 0.7
   * - SMT-05
     - ``del`` shall be accepted on items and slices of lists, keys of dicts, attributes (CLS-62) and names (SMT-15), as CPython deletes each (LR 7.5).
     - M
     - 0.7
   * - SMT-06
     - ``raise`` shall be accepted with an exception instance or class, with and without ``from`` (LR 7.8).
     - M
     - 0.7
   * - SMT-07
     - ``import`` and ``from ... import`` shall be accepted for TyPy modules and for the supported standard library (LIB) (LR 7.11).
     - M
     - 0.7
   * - SMT-08
     - ``global`` shall be accepted for module-level variables (LR 7.12).
     - M
     - 0.7
   * - SMT-09
     - ``nonlocal`` shall be accepted in nested functions (LR 7.13).
     - M
     - 0.9
   * - SMT-10
     - The ``type`` statement shall define a type alias, with or without type parameters (LR 7.14).
     - M
     - 0.8
   * - SMT-11
     - ``yield`` and ``yield from`` shall be accepted in generator functions as statements: ``yield value``, ``yield from iterable``, and an assignment of either, such as ``received = yield value``, whose ``yield`` shall give ``S | None`` of a ``Generator[Y, S, R]`` (LR 7.7).
     - M
     - 0.9
   * - SMT-12
     - A type alias shall be usable from another module, readable as a value as CPython's ``TypeAliasType``, definable inside a function, a class or a block, and given type parameters with a bound or constraints (LR 7.14).
     - M
     - 0.8
   * - SMT-13
     - An augmented assignment to a slice, such as ``a[1:3] += [x]``, shall be accepted with CPython's meaning (LR 7.2.1).
     - M
     - 0.9
   * - SMT-14
     - A ``type`` alias that names itself, directly or through another alias, such as the type of a JSON value, shall be accepted (LR 7.14).
     - M
     - 0.9
   * - SMT-15
     - ``del name`` shall unbind a variable, after which reading it raises ``NameError`` or ``UnboundLocalError`` as in CPython (LR 7.5).
     - M
     - 0.9

4.8.2 Compound statements
-------------------------

.. list-table::
   :header-rows: 1
   :widths: 11 69 10 10

   * - ID
     - Requirement
     - Priority
     - Release
   * - CST-01
     - ``if``, ``elif`` and ``else`` shall be accepted (LR 8.1).
     - M
     - 0.5
   * - CST-02
     - ``while`` and ``for``, each with an optional ``else`` clause, shall be accepted (LR 8.2).
     - M
     - 0.5
   * - CST-03
     - ``for`` shall iterate over ``range``, ``str``, ``bytes``, ``list``, ``tuple``, ``dict`` and ``set`` (LR 8.3).
     - M
     - 0.6
   * - CST-04
     - ``try`` with ``except``, ``else`` and ``finally`` clauses shall be accepted, and ``finally`` shall run on ``return``, ``break``, ``continue`` and exceptions (LR 8.4).
     - M
     - 0.7
   * - CST-05
     - ``with`` shall call ``__enter__`` and ``__exit__`` as the Language Reference defines, also when the block exits early (LR 8.5).
     - M
     - 0.7
   * - CST-06
     - ``match`` shall be accepted with literal, capture, wildcard, value, sequence, mapping and class patterns, guards and ``|`` alternatives (LR 8.6).
     - M
     - 0.9
   * - CST-07
     - A ``match`` whose cases without a guard leave a member of the subject's union, optional or ``bool`` type unmatched shall report a warning that names the members (LR 8.6).
     - S
     - 0.9
   * - CST-08
     - ``for`` shall iterate over any class with ``__iter__`` and ``__next__``, and end when ``__next__`` raises ``StopIteration`` (LR 8.3).
     - M
     - 0.7
   * - CST-09
     - ``iter`` and ``next``, with and without a default, shall be available for the built-in iterables (LR 8.3).
     - M
     - 0.7
   * - CST-10
     - The parameters of ``__exit__`` after ``self`` may be left without annotations, and shall then have the types ``type[BaseException] | None``, ``BaseException | None`` and ``TracebackType | None``; the traceback shall be one object of type ``traceback``, written as CPython writes one, which holds no frames.
     - M
     - 0.7
   * - CST-11
     - A class with ``__getitem__`` and no ``__iter__`` shall be iterable through ``__getitem__`` with the positions 0, 1, 2 and so on until it raises ``IndexError``, in ``for``, ``in`` and every builtin that iterates, as CPython's sequence protocol does.
     - M
     - 0.9

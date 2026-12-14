4.6 Built-in types and values
=============================

.. list-table::
   :header-rows: 1
   :widths: 11 69 10 10

   * - ID
     - Requirement
     - Priority
     - Release
   * - DAT-01
     - ``int`` shall be an integer without a size limit, as in Python. A value that fits in 63 bits shall be held inline, without a heap allocation (LR 3.2.4).
     - M
     - 0.5
   * - DAT-02
     - ``float`` shall be an IEEE 754 double, and ``str()`` and ``repr()`` of a ``float`` shall give the same text as CPython (LR 3.2.4).
     - M
     - 0.5
   * - DAT-03
     - ``bool`` shall have the values ``True`` and ``False``, and ``&``, ``|``, ``^`` and ``not`` shall be accepted on them (LR 3.2.4).
     - M
     - 0.5
   * - DAT-04
     - ``None`` shall be the only value of its type (LR 3.2.1).
     - M
     - 0.5
   * - DAT-05
     - ``str`` shall be an immutable sequence of Unicode code points. ``len()`` and indexing shall count code points, and indexing shall return a ``str`` of length 1 (LR 3.2.5).
     - M
     - 0.5
   * - DAT-06
     - ``bytes`` shall be an immutable sequence of integers from 0 to 255 (LR 3.2.5).
     - M
     - 0.6
   * - DAT-07
     - ``list[T]`` shall be a mutable sequence. Assigning a list to a second name shall share the one list, so a change through either name is seen through both (LR 3.2.5).
     - M
     - 0.6
   * - DAT-08
     - ``tuple[...]`` shall be an immutable sequence with a fixed number of items, each with its own type (LR 3.2.5).
     - M
     - 0.6
   * - DAT-09
     - ``dict[K, V]`` shall be a mutable mapping that iterates in insertion order (LR 3.2.7).
     - M
     - 0.6
   * - DAT-10
     - ``set[T]`` shall be a mutable set (LR 3.2.6).
     - M
     - 0.6
   * - DAT-11
     - Indexing a sequence with a negative index shall count from the end, and an index outside the sequence shall raise ``IndexError`` (LR 6.3.2).
     - M
     - 0.6
   * - DAT-12
     - Slicing shall return a new object with the items selected by start, stop and step, each an ``int`` or ``None``, as in Python (LR 6.3.2.1).
     - M
     - 0.6
   * - DAT-13
     - Assigning to a slice of a list shall replace the selected items with the items of a list, as in Python (LR 7.2).
     - M
     - 0.7
   * - DAT-14
     - ``tuple[T, ...]`` shall be an immutable sequence of any number of items of type ``T``, and a tuple of a fixed number of items of type ``T`` shall be accepted where one is expected (LR 3.2.5).
     - M
     - 0.6
   * - DAT-15
     - The methods of ``set`` that combine a set with others, ``union``, ``intersection``, ``difference``, ``symmetric_difference``, ``update``, ``intersection_update``, ``difference_update``, ``symmetric_difference_update``, ``issubset``, ``issuperset`` and ``isdisjoint``, shall accept any iterable of the set's item type, and as many arguments as CPython accepts, with CPython's results and order (LR 3.2.6).
     - M
     - 0.6
   * - DAT-16
     - ``reversed`` of a dict and of its views, ``dict`` with keyword arguments, ``dict.fromkeys``, and the comparisons and set operations of ``dict.keys()`` and ``dict.items()`` shall be available with Python's results (LR 3.2.7).
     - M
     - 0.7
   * - DAT-17
     - ``range`` shall be a value as well as a loop source: a sequence of ``int`` with ``len``, indexing, slicing, ``in``, ``==`` and ``repr``, as in Python (LR 3.2.5).
     - M
     - 0.7
   * - DAT-18
     - ``frozendict`` (PEP 814) shall be an immutable, hashable mapping with CPython's methods, ``|`` and text (LR 3.2.7.2).
     - M
     - 0.11
   * - DAT-19
     - Arithmetic on ``bool`` operands, and ``abs`` of one, shall give CPython's results, a ``bool`` taken as the ``int`` 0 or 1, such as ``True + 1 == 2`` and ``-True == -1``; ``~`` of a ``bool``, which CPython deprecates, shall be refused; ``round`` and ``sum`` of them come with those functions (LR 3.2.4).
     - M
     - 0.5
   * - DAT-20
     - ``frozenset`` shall be an immutable, hashable set with CPython's methods, operators, comparisons and text (LR 3.2.6).
     - M
     - 0.11
   * - DAT-21
     - ``memoryview`` of a ``bytes`` or a ``bytearray`` shall be accepted with CPython's attributes, methods, indexing, slicing, release and ``cast`` to the one-byte formats.
     - M
     - 0.11
   * - DAT-22
     - An imaginary literal shall be a ``complex`` value, and ``complex`` shall be accepted with CPython's arithmetic, comparisons, ``abs``, ``repr``, ``complex()`` and the ``cmath`` module (LR 2.6.3, 3.2.4).
     - M
     - 0.11
   * - DAT-23
     - A ``complex`` value that ``**`` gives (EXP-31) shall be held, written by ``str()``, ``repr()`` and ``print`` as CPython writes it, compared by ``==`` and ``!=``, and tested for its truth; its arithmetic and the rest of DAT-22 are planned with it.
     - M
     - 0.11
   * - DAT-24
     - ``str()``, ``repr()`` and ``print`` of an ``int`` of more than 4300 decimal digits, and ``int()`` of a ``str`` of more than 4300 digits in a base that is not a power of two, shall raise ``ValueError`` with CPython's message, as ``sys.get_int_max_str_digits()`` limits them by default.
     - M
     - 0.5
   * - DAT-25
     - A ``bool`` shall compare with an ``int`` or a ``float``, and index a ``str``, as the ``int`` 0 or 1, as CPython's do: ``True == 1``, ``True < 2.5`` and ``'ab'[True]`` (LR 3.2.4).
     - M
     - 0.5

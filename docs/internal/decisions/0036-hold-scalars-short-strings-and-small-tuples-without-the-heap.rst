ADR-0036: Hold scalars, short strings and small tuples without the heap
=======================================================================

Status
------

Accepted

Date
----

2026-12-05

Context
-------

In Python every value is an object with a class: ``type(x)``, ``isinstance``,
``is``, operator methods and ``str()`` work on an ``int`` as on an instance of a
program's class (CLS-10, CLS-12). CPython allocates almost every value on the heap
to give it that: an ``int`` is an object of 28 bytes, a ``float`` of 24, and a tuple
of two numbers takes 64 bytes and points to two more objects.

TyPy keeps Python's object model and saves the memory. The requirements already hold
an ``int`` that fits in 63 bits inline (DAT-01), and ``float``, ``bool`` and inline
``int`` values without a heap allocation in variables, fields and containers
(MEM-02). An ``int`` that can reach a place declared ``float`` carries a tag there
(ADR-0015).

Python leaves the identity of immutable values to the implementation: an operation
may return a new object or any existing one of the same type and value (LR 3.1), so
``is`` and ``id()`` on two equal numbers, strings or tuples may answer either way,
and STD-06 leaves ``id()`` values out of what must match CPython. Mutable objects are
another matter: after ``b = a``, ``b.append(1)`` changes ``a``, so a list, a dict, a
set or an instance that is shared, or outlives its function, lives in one place, and
its size can grow while the program runs.

Options considered
------------------

1. **Scalars only:** ``int`` up to 63 bits, ``float``, ``bool`` and ``None`` without
   the heap; every ``str`` and tuple a heap object, as in CPython.
2. **Scalars, short strings and small tuples without the heap;** mutable objects,
   instances and large values on the heap.
3. **Only instances of the program's classes on the heap,** lists, dicts and sets
   held by value. Assigning one would copy it, so ``b.append(1)`` would not change
   ``a``: this breaks Python's semantics, and a list that grows cannot live in a
   fixed place.

Decision
--------

Option 2. These values never take a heap allocation of their own, in a variable, an
argument, a return value, a field, a closure's capture or an item of a container:

.. list-table::
   :header-rows: 1
   :widths: 30 70

   * - Value
     - Held as
   * - ``int`` that fits in 63 bits
     - 8 bytes; a larger one refers to its limbs on the heap (DAT-01)
   * - ``float``
     - 8 bytes, the IEEE 754 double
   * - ``bool``, ``None``
     - their value; ``None`` takes no storage where its type is ``None`` alone
   * - ``str``
     - 16 bytes: a text of 15 bytes or less in its representation is held in them;
       a longer one is held on the heap and the 16 bytes refer to it. The design of
       ``str`` fixes the representation, and so how many characters fit
   * - tuple of a fixed number of items
     - its items one after another, when each is a value of this table and they take
       64 bytes or less; any other tuple is a heap object

Instances of the program's classes, including subclasses of built-in types, lists,
dicts, sets, bytearrays, an ``int`` beyond 63 bits, the text of a longer ``str`` and
the other tuples live on the heap, unless the compiler proves one does not outlive
its function (MEM-03, MEM-10).

Where the static type of a place does not fix the value's class, such as ``object``
or a union, the value is held with its class beside it, as ADR-0015 tags an ``int``
in a ``float`` place. A value too large to sit there with its class, such as a
tuple in a field of type ``object``, is held in a box on the heap: the one case where
a value of the table above takes a heap allocation. The design of the runtime fixes
these layouts.

Consequences
------------

- A ``list[tuple[int, float]]`` keeps 16 bytes per item and a ``list[str]`` of short
  names 16 bytes per name, with no object behind them.
- Passing, returning or storing such a value copies its bytes, at most 64, and counts
  no reference (MEM-04).
- ``x is y`` between two such values compares their classes and their bits (EXP-30):
  two equal ``int`` values that fit in 63 bits, or two equal short strings, are the
  same object, ``0.0 is -0.0`` is ``False`` and a NaN is itself. A longer ``str`` or
  a larger ``int`` is the same object as another only when both refer to one heap
  object. When ``id()`` arrives, it gives such a value an
  ``int`` computed from its class and its bits, so two values have one ``id`` exactly
  when ``is`` holds between them, and none equals the ``id`` of a heap object.
- ``type()``, ``isinstance``, methods and ``str()`` work on these values as on any
  object: the compiler knows their class from the type, or reads it beside the value.
- A ``str`` place takes 16 bytes where CPython's takes 8, so a list of long strings
  takes 8 bytes more per item, and its texts are on the heap as before.
- Sizes are TyPy's own; ``sys.getsizeof`` does not give CPython's numbers.

Related requirements
--------------------

DAT-01, DAT-05, DAT-06, MEM-02, MEM-04, MEM-13, MEM-14, EXP-30, STD-06.

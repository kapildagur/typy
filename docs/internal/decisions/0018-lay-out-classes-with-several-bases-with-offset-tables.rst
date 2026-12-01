ADR-0018: Lay out classes with several bases with offset tables
===============================================================

Status
------

Accepted

Date
----

2026-12-01

Context
-------

CLS-59 accepts classes with several bases in 1.0, with CPython's method resolution
order and ``super()``. TyPy stores attributes at fixed offsets (NFR-25) and compiles a
method once for the class that defines it. With single inheritance a derived class
keeps its base's attributes at the same offsets, so the base's methods read them
directly. With several bases, the attributes of two bases cannot all keep their
offsets in one instance.

Options considered
------------------

1. **Offset tables.** An instance keeps the attributes of the first base, and of its
   first bases in turn, at their own offsets. A method of another base reads the
   offset of each attribute from a table that the instance's class holds for that
   base, one load more than a direct read.
2. **Sub-objects, as C++ lays them out.** Each base's attributes sit in a part of the
   instance at its own offset, and ``self`` moves to that part when a method of the
   base is called. Reads stay direct, but identity, ``is``, and Python's diamond-shaped
   method resolution order need shared parts and pointer adjustments.
3. **A dictionary per instance** for classes with several bases, as CPython keeps
   attributes. Simple, and slow for those classes.

Decision
--------

Option 1. Each class has, for each base whose attributes it cannot keep at that
base's offsets, a table of the offsets of that base's attributes in the class. A
method compiled for a base that some class of the program extends in such a way reads
its attributes through the table of the instance's class; every other method reads
them directly. The method resolution order is CPython's C3 linearisation, and
``super()`` follows it.

Consequences
------------

- A class with one base, and every method no class with several bases inherits, is
  unaffected.
- An object has one address, so ``is``, ``id()`` and the object header stay as they
  are.
- A method of a base that a class with several bases extends pays one extra load per
  attribute read; the optimiser removes it where it knows the exact class.
- The bases CPython refuses to combine, such as two built-in types with conflicting
  layouts, are refused with CPython's ``TypeError`` message.

Related requirements
--------------------

CLS-59, NFR-25.

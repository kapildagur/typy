ADR-0017: Reach the methods of list and dict subclasses by an exact-type check
==============================================================================

Status
------

Accepted

Date
----

2026-12-01

Context
-------

A class derived from ``list`` or ``dict`` may define ``__getitem__``, ``__iter__``,
``__len__`` and the other methods of its base again (CLS-49, CLS-58), and an instance
of it is accepted where its base is declared. Code compiled for ``list`` reads an item
inline, at a fixed offset; for an instance of such a class, CPython calls the method
the class defines. Most programs define no such class, and the inline path is a large
part of TyPy's speed on lists and dicts.

Options considered
------------------

1. **An exact-type check.** Where the program defines such a class, an operation on a
   value declared ``list`` or ``dict`` first compares the object's type with the base:
   equal takes the inline path, any other type calls the method of its class.
2. **Always dispatch** through the class's method table. One path, but every list and
   dict operation pays for a call.
3. **Refuse such an instance where its base is declared,** as typy-lang did. Fast, but
   it refuses typeable programs, against ADR-0012.

Decision
--------

Option 1. The compiler sees the whole program, so it knows which methods of ``list``
and ``dict`` any class of the program defines again. An operation that such a method
could change gets the exact-type check; every other operation, and every operation in
a program without such classes, stays inline.

Consequences
------------

- A program without subclasses that redefine methods of ``list`` or ``dict`` pays
  nothing.
- A program with one pays one comparison of a type pointer on each affected
  operation, which the optimiser removes where it proves the exact type.
- A library built separately (MOD-16) cannot see the classes of its users, so its
  operations on ``list`` and ``dict`` parameters always carry the check.

Related requirements
--------------------

CLS-48, CLS-49, CLS-58, NFR-08, NFR-09.

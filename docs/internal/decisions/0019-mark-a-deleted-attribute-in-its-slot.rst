ADR-0019: Mark a deleted attribute in its slot
==============================================

Status
------

Accepted

Date
----

2026-12-01

Context
-------

In 1.0 an attribute its class declares can be deleted with ``del`` or ``delattr``
(CLS-62, SMT-05), after which a read raises ``AttributeError``; a class can define
``__getattr__``, which CPython calls when the normal lookup fails (CLS-61); and
``vars()`` lists an instance's attributes (LIB-47). TyPy keeps attributes in fixed
slots, and a read is one load. Most classes never meet any of these features.

Options considered
------------------

1. **An unset marker in the slot.** Deleting an attribute stores a marker value in its
   slot; a read tests for the marker only in classes where the program deletes an
   attribute or defines ``__getattr__``. ``vars()`` builds its dict from the class's
   table of attribute names and slots.
2. **A dictionary for those classes,** as CPython keeps attributes. Simple, but such a
   class loses its fixed offsets, and the methods of its bases that read them.

Decision
--------

Option 1. The compiler sees the whole program, so it knows the classes whose
instances can have an unset attribute: those it deletes from, those that define
``__getattr__`` or ``__getattribute__``, and the classes derived from them. A read of
an attribute of such a class tests the slot; when it holds the marker, the read
calls ``__getattr__`` or raises CPython's ``AttributeError``. A slot is unset from the
allocation of the instance until its first assignment, so a read before
``__init__`` assigns it behaves the same way (CLS-01).

Consequences
------------

- A class that no deletion or ``__getattr__`` reaches reads its attributes with one
  load, as before.
- The marker is a value no Python object can be; a slot of a value held without an
  object, such as a ``float``, gains a tag only in the classes this rule names.
- A library built separately (MOD-16) cannot see deletions in its users, so its
  classes test their slots unless the class is declared ``@final``.

Related requirements
--------------------

CLS-01, CLS-61, CLS-62, LIB-47, SMT-05.

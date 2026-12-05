ADR-0037: Keep each small object within one cache line
======================================================

Status
------

Accepted

Date
----

2026-12-05

Context
-------

A processor reads memory a cache line at a time: 64 bytes on x86-64 and on most
AArch64 processors, 128 on Apple silicon. An object that spans two lines costs two
reads when the program touches it, and a cache that holds the lines of fewer objects.

TyPy saves memory as well (ADR-0036): an object header takes at most 8 bytes
(NFR-19), a ``list[int]`` of a million small values at most 8.5 MB (NFR-20), and an
instance stores its attributes in decreasing order of alignment, so its fields need no
padding (MEM-11). Most heap objects are small: a header and a few fields of 8 bytes,
16 to 64 bytes in all. A project may replace the allocator with its own three C
functions (MEM-08).

Options considered
------------------

1. **Natural alignment,** 8 or 16 bytes, as CPython's allocator gives: the densest
   memory, but an object of 24 bytes or more may span two lines.
2. **Every object on a line of its own:** no object ever spans two lines or shares
   one, which threads will value (ADR-0020), but an object of 24 bytes takes 64, more
   than 2.6 times its size.
3. **Slots aligned to their size up to 64 bytes,** larger objects at the start of a
   line: an object of 64 bytes or less never spans two lines, for the rounding of
   its size to 16, 32 or 64.

Decision
--------

Option 3. An object of 64 bytes or less takes the smallest slot of 16, 32 or 64 bytes
that holds it, at an address that is a multiple of the slot's size, so it lies within
one 64-byte line, and within one line of any larger size. Every larger heap
allocation of the runtime, such as a large instance, the items of a list, the table
of a dict or a set, or the text of a long ``str``, starts at a line boundary of the
target: 64 bytes, or 128 on Apple silicon.

The compiler knows the size of each class, so it chooses the slot when it compiles
the program, and the runtime keeps one free list for each slot size. An allocator a
project names (MEM-08) is asked for each allocation's alignment, and its memory must
have it.

Consequences
------------

- Reading any field of an object of 64 bytes or less costs one line, and a list's
  items begin a line, so a loop over them reads whole lines.
- An object is rounded up to its slot: one of 24 bytes takes 32, and one of 40 to 64
  bytes takes 64. A header with one, three or seven 8-byte fields fills its slot
  exactly; a header with two, four, five or six leaves 8 to 24 bytes. The layout tests
  of NFR-41 measure it.
- Two small objects may share a line, as with natural alignment. When threads
  arrive (ADR-0020), objects that several threads write may need lines of their own,
  which a later decision settles.
- A large allocation costs at most one line of padding for its alignment: under 2
  percent of the items of a list of a thousand 8-byte values.

Related requirements
--------------------

NFR-19, NFR-20, NFR-41, MEM-08, MEM-11.

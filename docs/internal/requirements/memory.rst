4.14 Memory management
======================

.. list-table::
   :header-rows: 1
   :widths: 11 69 10 10

   * - ID
     - Requirement
     - Priority
     - Release
   * - MEM-01
     - An object shall be freed when its last reference goes, with no tracing garbage collector and no pause.
     - M
     - 1.0
   * - MEM-02
     - ``float``, ``bool`` and inline ``int`` values shall be held without a heap allocation in variables, fields and containers, so a ``list[float]`` into which no ``int`` is stored holds 8 bytes per item (ADR-0015).
     - M
     - 1.0
   * - MEM-03
     - An instance of a class of the program, other than an exception, that the compiler proves does not outlive its function shall be allocated without a heap call.
     - S
     - 1.0
   * - MEM-04
     - Passing a variable or a constant as an argument shall cost no reference count operation, and returning a variable shall move its value to the caller.
     - M
     - 1.0
   * - MEM-05
     - Freed memory of one object shall be reused for a new object of the same size in the same function when the compiler can prove it safe.
     - C
     - 1.0
   * - MEM-06
     - Reference cycles shall be collected, without a background thread, and only objects whose class can be part of a cycle shall pay for cycle tracking.
     - S
     - 1.0
   * - MEM-07
     - ``weakref.ref`` shall be available.
     - S
     - 1.0
   * - MEM-08
     - The allocator shall be replaceable per project through three C functions, allocate, reallocate and free, that ``typy.toml`` names.
     - S
     - 1.0
   * - MEM-09
     - The last use of a variable in an assignment, or as an item a collection stores, shall move its value instead of counting it.
     - S
     - 1.0
   * - MEM-10
     - A list, dict, set, string or exception object that the compiler proves does not outlive its function shall be allocated without a heap call.
     - C
     - 1.0
   * - MEM-11
     - The attributes of an instance and the items of a tuple, a closure's captures and a cell's value shall be stored in decreasing order of alignment, while the program reads, writes, compares, hashes and writes out each in its declared order.
     - M
     - 1.0
   * - MEM-12
     - Each object's header shall hold the thread that owns it and a shared reference count, so a count changes with plain instructions in the owning thread and atomically in others, ready for threads that run in parallel over shared objects.
     - S
     - 1.0

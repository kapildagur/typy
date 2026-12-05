4.15 Memory management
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
     - 0.5
   * - MEM-02
     - ``float``, ``bool`` and inline ``int`` values shall be held without a heap allocation in variables, fields and containers, so a ``list[float]`` into which no ``int`` is stored holds 8 bytes per item (ADR-0015).
     - M
     - 0.6
   * - MEM-03
     - An instance of a class of the program, other than an exception, that the compiler proves does not outlive its function shall be allocated without a heap call.
     - S
     - 0.10
   * - MEM-04
     - Passing a variable or a constant as an argument shall cost no reference count operation, and returning a variable shall move its value to the caller.
     - M
     - 0.6
   * - MEM-05
     - Freed memory of one object shall be reused for a new object of the same size in the same function when the compiler can prove it safe.
     - C
     - 0.12
   * - MEM-06
     - Reference cycles shall be collected without a background thread, an exception traced with all it keeps: its arguments, cause, context, notes and the variables of the frames kept with it; only objects whose class can be part of a cycle shall pay for cycle tracking.
     - S
     - 0.12
   * - MEM-07
     - ``weakref.ref`` shall be available.
     - S
     - 0.12
   * - MEM-08
     - The allocator shall be replaceable per project through three C functions, allocate, reallocate and free, that ``typy.toml`` names, each giving memory with the alignment the runtime asks for (ADR-0037).
     - S
     - 0.10
   * - MEM-09
     - The last use of a variable in an assignment, or as an item a collection stores, shall move its value instead of counting it.
     - S
     - 0.6
   * - MEM-10
     - A list, dict, set, string or exception object that the compiler proves does not outlive its function shall be allocated without a heap call.
     - C
     - 0.12
   * - MEM-11
     - The attributes of an instance and the items of a tuple, a closure's captures and a cell's value shall be stored in decreasing order of alignment, while the program reads, writes, compares, hashes and writes out each in its declared order.
     - M
     - 0.9
   * - MEM-12
     - Each object's header shall hold the thread that owns it and a shared reference count, so a count changes with plain instructions in the owning thread and atomically in others, ready for threads that run in parallel over shared objects.
     - S
     - 0.12
   * - MEM-13
     - A ``str`` shall take 16 bytes in a variable, a field or a container, and a ``str`` whose text takes 15 bytes or less of its representation shall be held in them without a heap allocation (ADR-0036).
     - M
     - 0.6
   * - MEM-14
     - A tuple of a fixed number of items, each held without a heap allocation of its own, that takes 64 bytes or less shall be held without a heap allocation in a variable, a field or a container, its items one after another (ADR-0036).
     - M
     - 0.6

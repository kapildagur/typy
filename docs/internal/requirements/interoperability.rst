4.16 C interoperability
=======================

C interoperability uses the standard ``ctypes`` module, so a program that calls C also
runs under CPython. TyPy compiles the declarations below into direct calls and links the
library when the program is built.

.. list-table::
   :header-rows: 1
   :widths: 11 69 10 10

   * - ID
     - Requirement
     - Priority
     - Release
   * - FFI-01
     - A module-level ``ctypes.CDLL`` or ``ctypes.cdll.LoadLibrary`` call with a string literal shall link the named library.
     - M
     - 0.10
   * - FFI-02
     - A C function shall be callable when its ``argtypes`` and ``restype`` are assigned at module level, with ctypes types, before its first call. A call to a function without both shall be refused.
     - M
     - 0.10
   * - FFI-03
     - The ctypes types ``c_int8`` to ``c_uint64``, ``c_int``, ``c_long``, ``c_size_t``, ``c_ssize_t``, ``c_float``, ``c_double``, ``c_bool``, ``c_char_p``, ``c_void_p``, ``POINTER(T)`` and ``Structure`` subclasses with a literal ``_fields_`` list shall be accepted, with the conversions and the wrap-around that ctypes defines.
     - M
     - 0.10
   * - FFI-04
     - Whether a library is linked statically or dynamically shall be set in ``typy.toml``, not in the source.
     - M
     - 0.10
   * - FFI-05
     - A function that ``__all__`` of a module built with ``--lib`` lists shall be exported with an unmangled C symbol and the C types its annotations give, and the build shall write a matching C header.
     - M
     - 0.10
   * - FFI-06
     - ``ctypes.CFUNCTYPE`` callbacks shall be accepted.
     - C
     - 0.10
   * - FFI-07
     - A C header shall be convertible into a module of ctypes declarations.
     - C
     - 0.10
   * - FFI-08
     - A library build shall write, beside the library and its C header, a ``.pyi`` stub of its exported functions and a ``ctypes`` module that loads the library and declares them, so CPython and TyPy programs call it with the same source.
     - S
     - 0.10
   * - FFI-09
     - A library a ``ctypes`` declaration loads, and its functions, shall be values a program stores, passes and prints.
     - C
     - 0.10
   * - FFI-10
     - The ctypes names ``c_char``, ``c_wchar``, ``c_wchar_p``, ``create_string_buffer``, ``cast`` and ``addressof``, pointers to and arrays of pointers and arrays, arrays whose length is not an integer literal, array slices, ``byref`` other than as a C function's argument, assigning a pointer's ``contents``, ctypes classes as values, in annotations, ``isinstance`` and ``type``, and ``POINTER``, ``pointer``, ``byref``, ``sizeof``, ``CDLL`` and ``cdll`` as values shall be accepted.
     - C
     - 0.10
   * - FFI-11
     - Methods and class attributes other than one ``_fields_`` list in a ``Structure`` subclass, ``_fields_`` assigned after the class statement, bit fields, a subclass of a ``Structure`` subclass, and ``ctypes.Union`` shall be accepted.
     - C
     - 0.10
   * - FFI-12
     - A ``ctypes`` structure passed to or returned from a C function by value shall follow the C calling convention of the target: System V on x86_64 Linux and AAPCS64 on AArch64 Linux.
     - M
     - 0.10
   * - FFI-13
     - A ``ctypes`` call shall pass each integer and ``c_bool`` argument as ``libffi`` passes it on the target, a 64-bit word widened by its type in a register and, on Apple's arm64, its own size on the stack, so a C function reads the values it reads under CPython.
     - M
     - 0.10
   * - FFI-14
     - A module-level ``ctypes.CDLL(None)`` or ``ctypes.cdll.LoadLibrary(None)`` shall declare the C library and the C maths library that every program links, whose functions it calls on every target, with no other library linked.
     - M
     - 0.10
   * - FFI-15
     - A TyPy library shall raise ``RecursionError``, never overflow its stack, on any thread its host calls it from, also one created with a stack smaller than ``RLIMIT_STACK``.
     - S
     - 0.10
   * - FFI-16
     - The other names of ``ctypes``, such as ``memmove``, ``memset``, ``string_at``, ``wstring_at``, ``create_unicode_buffer``, ``resize``, ``alignment``, ``get_errno``, ``set_errno``, ``c_longdouble``, ``LittleEndianStructure`` and ``BigEndianStructure``, the module ``ctypes.util``, assigning a slice of an array, ``ctypes.Structure`` and ``ctypes.Union`` as values, the field descriptors of a structure class such as ``Point.y.offset``, and, in a structure class, decorators, keywords and type parameters of the class, special methods other than ``__init__``, ``__repr__`` and ``__str__``, a member a derived class or the class itself defines again, decorators on a method other than ``staticmethod``, ``classmethod`` and ``property``, a method held as a value and ``super()`` other than for ``__init__`` and a base's method, a C function read through a ``ctypes.CDLL`` value, a call through one that libraries declare differently, ``argtypes``, ``restype``, ``errcheck`` and ``_handle`` read as values, a callback of a function that captures variables, a bound method or a function value, a callback that takes a structure or returns a structure, a pointer, a string or a character, and the ``use_errno`` and ``use_last_error`` keywords of ``CFUNCTYPE`` shall be accepted; ``pydll``, ``PyDLL``, ``pythonapi``, ``py_object`` and ``PYFUNCTYPE``, which reach CPython's C API, shall be refused.
     - C
     - 0.10

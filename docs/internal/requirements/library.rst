4.14 Built-in functions and standard library
============================================

.. list-table::
   :header-rows: 1
   :widths: 11 69 10 10

   * - ID
     - Requirement
     - Priority
     - Release
   * - LIB-01
     - ``print`` with ``sep`` and ``end``, ``len``, ``range``, ``abs``, ``min``, ``max``, ``int``, ``float``, ``str``, ``bool``, ``repr``, ``ord`` and ``chr`` shall be available.
     - M
     - 0.5
   * - LIB-02
     - ``list``, ``dict``, ``set``, ``tuple``, ``sorted``, ``reversed``, ``enumerate``, ``zip``, ``sum``, ``any``, ``all`` and ``round`` shall be available.
     - M
     - 0.6
   * - LIB-03
     - The methods of ``str``, ``bytes``, ``list``, ``dict`` and ``set`` listed in the detailed design shall be available with Python's results.
     - M
     - 0.6
   * - LIB-04
     - ``sys.argv``, ``sys.exit``, ``sys.stdout``, ``sys.stderr``, the ``file`` argument of ``print``, ``input`` and ``open`` for text files shall be available.
     - M
     - 0.7
   * - LIB-05
     - The ``math`` module shall be available with its constants and its functions of numbers, with CPython's results and errors; a name the module gained after the program's floor shall be refused.
     - M
     - 0.7
   * - LIB-06
     - The ``dataclasses`` names in CLS-05 and the ``typing`` names in TYP and GEN shall be available.
     - M
     - 0.8
   * - LIB-07
     - ``os.environ`` and the names of ``os`` that LIB-42 does not give shall be available; ``os.path`` comes with LIB-35.
     - S
     - 0.11
   * - LIB-08
     - Importing a standard library module that TyPy does not provide shall be refused with the list of modules it provides.
     - M
     - 0.7
   * - LIB-09
     - Each standard library module TyPy provides shall be TyPy's own implementation, with the names and results the Python library documentation defines.
     - M
     - 0.5
   * - LIB-10
     - ``str % values``, printf-style formatting of a string literal with a value, a tuple of values or a dict of named values, shall be accepted with Python's results, and a format that does not fit its values shall be refused with CPython's message.
     - S
     - 0.7
   * - LIB-11
     - ``format % values`` shall be accepted with a format that is not a string literal, and with a ``tuple[T, ...]`` of values.
     - S
     - 0.8
   * - LIB-12
     - ``math.fsum``, ``math.prod``, ``math.sumprod``, ``math.dist``, ``math.gamma`` and ``math.lgamma`` shall be available.
     - S
     - 0.8
   * - LIB-13
     - ``sys.maxsize``, ``sys.byteorder``, ``sys.platform``, ``sys.version``, ``sys.version_info``, ``sys.hexversion``, ``sys.maxunicode``, ``sys.getrecursionlimit``, ``sys.setrecursionlimit`` and ``sys.stdin`` shall be available.
     - S
     - 0.8
   * - LIB-14
     - ``open`` shall accept binary modes, ``+`` modes, a mode that is not a literal, a file descriptor as the file, the encodings ``ascii`` and ``latin-1``, and the arguments ``buffering``, ``errors``, ``newline`` and ``closefd``; a text file shall have ``seek``, ``tell``, ``truncate``, ``fileno``, ``isatty``, ``readable``, ``writable`` and ``seekable``, and the attributes ``name``, ``mode`` and ``closed``; closing ``sys.stdout`` or ``sys.stderr`` shall close it.
     - S
     - 0.8
   * - LIB-15
     - ``math.fsum``, ``math.dist``, ``math.prod`` and ``math.sumprod`` shall take items of a union of number types, and ``math.prod`` a ``bool`` start.
     - C
     - 0.8
   * - LIB-16
     - ``sys.version_info`` shall be a value as CPython's: printed, stored, passed and imported with ``from sys import version_info``.
     - C
     - 0.8
   * - LIB-17
     - The names ``Optional``, ``Union``, ``List``, ``Dict``, ``Set``, ``Tuple`` and ``Type`` of ``typing`` shall be accepted in annotations as the types they spell; ``Callable`` follows function values (FUN-05).
     - S
     - 0.8
   * - LIB-18
     - ``open`` shall accept a callable ``opener``, which opens the file and returns its descriptor.
     - C
     - 0.11
   * - LIB-19
     - ``open`` with a binary mode shall accept a ``buffering`` that is not a literal, giving a ``typing.BinaryIO``.
     - C
     - 0.11
   * - LIB-20
     - The abstract collections of ``collections.abc`` and ``typing``, such as ``Sequence``, ``Mapping``, ``MutableSequence`` and ``Collection``, shall be accepted as types holding the built-in types CPython registers with them.
     - S
     - 0.11
   * - LIB-21
     - ``math.prod`` shall take items and a start other than numbers, multiplying them in turn as CPython does.
     - C
     - 0.11
   * - LIB-22
     - ``sys.platform`` shall be ``"darwin"`` in a program built for macOS and ``"linux"`` in one built for Linux.
     - M
     - 0.10
   * - LIB-23
     - ``map``, ``filter`` and ``callable`` shall be available, ``map`` and ``filter`` giving iterators that go on after the function raises, as CPython's do.
     - S
     - 0.11
   * - LIB-24
     - ``Sized``, ``Hashable`` and ``MappingView`` shall be accepted as types, and a class of the program with the methods of ``Collection``, ``Container`` or ``Reversible`` shall be accepted where that collection is expected.
     - C
     - 0.11
   * - LIB-25
     - ``map`` and ``filter`` themselves shall be values, held in a variable, passed, written and given to ``isinstance``, and ``map`` shall take ``*`` arguments, as CPython's classes are and do.
     - C
     - 0.11
   * - LIB-26
     - ``math.integer`` (PEP 791) shall be available with ``comb``, ``factorial``, ``gcd``, ``isqrt``, ``lcm`` and ``perm``.
     - S
     - 0.11
   * - LIB-27
     - ``textwrap``, ``base64`` with the ``binascii`` functions it uses, ``heapq``, ``bisect`` and ``string`` shall be available, written in typed Python that CPython also runs, with signatures a test compares with typeshed's.
     - S
     - 0.11
   * - LIB-28
     - The builtins ``divmod``, ``bin``, ``hex``, ``oct``, ``pow``, ``format`` and ``bytearray`` shall be available, as CPython gives them.
     - S
     - 0.11
   * - LIB-29
     - ``from __future__ import annotations`` shall be accepted and shall defer the module's annotations, as CPython does; the other features of ``__future__`` that Python 3 already has shall be accepted and change nothing; and a future import CPython's compiler refuses shall be refused with CPython's message.
     - S
     - 0.11
   * - LIB-30
     - ``statistics``, ``time`` and ``random`` shall be available, written in typed Python that CPython also runs, with the operating system reached through the private module ``_typy`` and signatures a test compares with typeshed's.
     - S
     - 0.11
   * - LIB-31
     - The rest of ``binascii``, ``a2b_uu``, ``b2a_uu``, ``a2b_qp``, ``b2a_qp`` and ``crc_hqx``, shall be available, written in typed Python that CPython also runs.
     - C
     - 0.11
   * - LIB-32
     - A standard library module written in typed Python shall give the functions, classes, methods and parameters of CPython 3.15's module, such as ``base64.z85encode`` and ``heapq.heapify_max``, and a name a later CPython version adds only under that floor or a later one, as LIB-05 does for ``math``.
     - S
     - 0.11
   * - LIB-33
     - ``copy.copy`` and ``copy.deepcopy`` shall be available for a value of any type, with the ``memo`` of ``deepcopy`` and a class's own ``__copy__`` and ``__deepcopy__``, given by the compiler since they read each object's class.
     - S
     - 0.11
   * - LIB-34
     - ``hash`` shall be available for a value of every type that has a hash, giving the hash a set or a dict keeps it by, CPython's for an ``int``, a ``float``, a ``bool``, ``None`` and tuples of them and what ``__hash__`` returns for an instance, and shall refuse a value of a type that has none.
     - S
     - 0.11
   * - LIB-35
     - ``itertools``, ``collections``, ``datetime``, ``pathlib``, ``os.path``, ``fractions`` and ``re`` shall be available, written in typed Python that CPython also runs, reaching the operating system through the private module ``_typy`` where they need it, with signatures a test compares with typeshed's.
     - S
     - 0.11
   * - LIB-36
     - ``json``, ``functools``, ``argparse``, ``logging`` and ``csv`` shall be available, written in typed Python that CPython also runs, with signatures a test compares with typeshed's.
     - S
     - 0.11
   * - LIB-37
     - ``tuple.count``, ``tuple.index``, ``int.bit_length``, ``int.bit_count``, ``int.to_bytes``, ``int.from_bytes``, ``int.as_integer_ratio``, ``float.as_integer_ratio`` and ``float.is_integer`` shall be available with CPython's results and errors.
     - S
     - 0.11
   * - LIB-38
     - ``warnings.warn`` shall be available with the warning categories, writing CPython's text of a warning, ``file:line: Category: message`` and the source line, to standard error once for each place under the default filter, and a standard library module TyPy writes in Python shall warn where CPython's does.
     - S
     - 0.11
   * - LIB-39
     - ``count``, ``find``, ``rfind``, ``index`` and ``rindex`` of ``bytes`` and of a bytearray shall take an ``int`` as the one byte it is, with CPython's ``ValueError: byte must be in range(0, 256)`` for one outside 0 to 255.
     - S
     - 0.11
   * - LIB-40
     - ``start``, ``stop`` and ``step`` of a range, and its ``index`` and ``count`` of an ``int``, shall be available with CPython's results and errors.
     - S
     - 0.11
   * - LIB-41
     - ``collections.ChainMap``, ``UserDict``, ``UserList``, ``UserString`` and ``namedtuple`` shall be available, the first four derived from the abstract collections of ``collections.abc`` (CLS-37), and ``deque`` shall be a ``MutableSequence``, as CPython registers it.
     - S
     - 0.11
   * - LIB-42
     - ``import os`` shall give ``os.path``, ``os.fspath``, ``os.PathLike`` and the constants ``sep``, ``altsep``, ``extsep``, ``pathsep``, ``curdir``, ``pardir``, ``defpath``, ``devnull`` and ``linesep``; the other names of ``os`` are LIB-07.
     - S
     - 0.11
   * - LIB-43
     - ``pathlib`` shall give ``PureWindowsPath`` and ``WindowsPath``, ``Path.open``, ``stat`` and ``lstat``, ``chmod`` and ``lchmod``, ``owner`` and ``group``, ``symlink_to`` and ``hardlink_to``, ``copy``, ``copy_into``, ``move`` and ``move_into``, ``info``, ``as_uri`` and ``from_uri``, and ``parents`` as a sequence of its own, as CPython 3.15 does.
     - S
     - 0.11
   * - LIB-44
     - A pattern of ``str`` shall read a ``\N{name}`` escape, and ``unicodedata`` shall give ``lookup`` and ``name``, from the Unicode character names of CPython 3.15.
     - S
     - 0.11
   * - LIB-45
     - ``enumerate``, ``zip`` and ``reversed`` objects shall be values a program stores, passes and steps with ``next``, of CPython's types, as well as in a loop, a comprehension or an argument.
     - S
     - 0.11
   * - LIB-46
     - ``threading``, ``queue`` and ``concurrent.futures`` shall run threads in parallel over shared objects, with biased reference counts (MEM-12) and no memory corrupted by a race (ADR-0020).
     - S
     - 1.1
   * - LIB-47
     - ``globals()``, ``locals()`` and ``vars()`` shall give CPython's names and values, as a ``dict[str, object]``, and ``getattr``, ``hasattr`` and ``delattr`` of a name known only when the program runs CPython's results, the value as an ``object`` (ADR-0019); ``setattr`` of such a name, and a write through the mapping that ``globals()`` or ``vars()`` returns, shall be refused, since either could give a variable or an attribute a value of another type.
     - C
     - 0.12
   * - LIB-48
     - ``doctest`` shall run the examples of a module's docstrings as CPython runs them, compiled from the docstrings when the program is built.
     - C
     - 2.0
   * - LIB-49
     - ``unittest`` shall find and run a module's test cases, their test methods and their results as CPython's ``unittest`` does.
     - S
     - 0.11
   * - LIB-50
     - A ``stacklevel`` of ``warnings.warn`` of 3 or more, or computed when the program runs, its ``skip_file_prefixes``, a call of it with ``stacklevel=2`` inside a ``lambda``, and a function that warns for its caller read as a value shall be accepted, naming the place CPython names, and ``re`` shall give the ``FutureWarning`` CPython gives for a doubtful set in a pattern, such as ``[[a]``, at the program's call.
     - C
     - 0.11
   * - LIB-51
     - A standard library module written in typed Python shall give the names and parameters Python 3.15 adds to it, such as ``padded`` and ``wrapcol`` of ``base64.b64encode``, the alphabets and the base 32 and base 85 functions of ``binascii``, ``re.prefixmatch`` and ``^`` of ``collections.Counter``, and shall give ``warnings.deprecated``, a class with ``__call__`` (CLS-57), and ``copy.replace``, with the ``__replace__`` of dataclasses, named tuples and the classes of ``datetime``.
     - S
     - 0.11
   * - LIB-52
     - ``str.encode``, ``bytes.decode`` and ``open`` shall take the codec and the error handler from a variable, raising ``LookupError`` for a codec TyPy does not give, as CPython does for an unknown one.
     - C
     - 0.11
   * - LIB-53
     - ``int`` and ``float`` shall have ``real``, ``imag``, ``conjugate()`` and ``is_integer()``, ``int`` shall have ``numerator`` and ``denominator``, and ``float`` shall have ``hex()``, ``float.fromhex()`` and ``float.from_number()``, each with CPython's result.
     - S
     - 0.11
   * - LIB-54
     - ``str.format`` and ``str.format_map`` shall give CPython's text and errors for automatic, numbered and named fields, conversions, nested format specifications, and the attribute and index lookups of a field.
     - S
     - 0.11
   * - LIB-55
     - ``str.maketrans`` and ``str.translate``, and ``maketrans`` and ``translate`` of ``bytes`` and ``bytearray``, with characters or bytes to delete, shall give CPython's results.
     - S
     - 0.11
   * - LIB-56
     - ``bytes.fromhex`` and ``bytearray.fromhex``, ``hex`` of ``bytes`` and ``bytearray`` with a separator and a group size, ``%`` formatting of ``bytes`` and ``bytearray``, ``str`` of a ``bytes`` or ``bytearray`` with an encoding and an error handler, ``bytes`` and ``bytearray`` of any iterable of ``int``, and ``bytearray.resize`` and ``bytearray.take_bytes`` shall give CPython's results.
     - S
     - 0.11
   * - LIB-57
     - ``ascii``, ``object()``, ``type.mro()``, and ``getattr``, ``hasattr`` and ``setattr`` of an attribute named by a string literal, ``getattr`` with a default included, shall give CPython's results.
     - S
     - 0.11
   * - LIB-58
     - ``list.extend`` and ``+=`` of a list shall take any iterable of the list's item type, and ``dict.update`` keyword arguments and an iterable of key and value pairs, as CPython does.
     - S
     - 0.11
   * - LIB-59
     - ``dir()`` of a module, a class, an instance or a value of a built-in type shall give CPython's sorted list of names.
     - C
     - 0.11
   * - LIB-60
     - ``sentinel`` shall make an object of its own whose text is the name it is given.
     - C
     - 0.11
   * - LIB-61
     - ``exit`` and ``quit`` shall end the program as ``sys.exit`` does, with the status or the message they are given.
     - S
     - 0.7
   * - LIB-62
     - ``slice`` shall make a slice, which indexing a sequence takes as it takes ``start:stop:step``.
     - S
     - 0.6
   * - LIB-63
     - ``aiter`` and ``anext`` shall be available for asynchronous iterators.
     - S
     - 0.12
   * - LIB-64
     - ``id`` shall give a value unique to each object while it lives, as CPython's does.
     - S
     - 0.11

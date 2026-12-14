Detailed design of the runtime
==============================

.. list-table::
   :widths: 25 75

   * - Document
     - Detailed design of the runtime
   * - Version
     - 0.25
   * - Status
     - Draft
   * - Owner
     - TyPy contributors
   * - Last updated
     - 2026-12-13

1. Purpose and scope
--------------------

This document describes the crate ``typy-runtime`` in release 0.5: the code linked
into every compiled program, which lays out its values, allocates and frees memory,
does the arithmetic and the text work that is too large to emit inline, writes output,
and carries exceptions to the program's end. It follows
:doc:`ADR-0036 <../decisions/0036-hold-scalars-short-strings-and-small-tuples-without-the-heap>`,
:doc:`ADR-0037 <../decisions/0037-keep-each-small-object-within-one-cache-line>`,
:doc:`ADR-0041 <../decisions/0041-carry-exceptions-by-error-return>`,
:doc:`ADR-0042 <../decisions/0042-link-programs-statically-with-musl-by-default>`,
:doc:`ADR-0043 <../decisions/0043-hold-a-strings-text-as-utf-8-with-an-ascii-flag>`,
:doc:`ADR-0052 <../decisions/0052-take-the-runtimes-unicode-properties-from-cpythons-data>`
and :doc:`ADR-0053 <../decisions/0053-write-a-floats-shortest-digits-with-ryu>`,
and builds on :doc:`TyIR's design <ir>`, whose types it lays out.

Its requirements are DAT-01 to DAT-05 and DAT-24, the runtime's part of EXP-02,
EXP-03, EXP-05, EXP-06 and EXP-30, the built-ins of LIB-01, MEM-01, FUN-02, STD-07,
EXC-24, NFR-10, NFR-13, NFR-17, NFR-19 and NFR-41.

2. Constraints
--------------

- **Rust without its standard library.** The crate is ``#![no_std]`` and depends on
  nothing but ``core`` (architecture, section 4.3), so a program carries no
  allocator, formatter or I/O it does not use. It calls the C library through a few
  declarations of its own: ``write``, ``isatty``, ``aligned_alloc``, ``free``,
  ``getrlimit`` and ``exit``. Its tests build with the standard library.
- **Unsafe code where it stands.** The workspace forbids unsafe code; the runtime, the
  one crate that handles memory itself, lists its own lints, which deny it, and each
  module that needs it allows it with its reason, each unsafe block with a ``SAFETY``
  comment.
- **A static archive for each target.** The crate builds as a ``staticlib`` with
  ``panic = "abort"`` and one codegen unit. With several, an edit anywhere in the
  crate repartitions it and changes what is inlined, so the size of a program moved
  by whole pages with code it does not use. With one, the linker keeps each function
  a program calls and drops the rest; only the unit's pools of 8- and 16-byte
  constants are kept whole, so a constant added anywhere adds its bytes to every
  program. Being free of the standard library, the archive built for
  ``x86_64-unknown-linux-gnu`` links unchanged against musl, so no other Rust target
  is installed.
- **One thread.** Programs run on one thread until 1.0 (ADR-0014), so the runtime's
  state is plain statics, without locks.
- **The C ABI.** Every function the generated code calls is ``extern "C"`` and named
  ``typy_``. A function that can raise returns ``true`` when it raised, and gives its
  result through a pointer (ADR-0041).

3. Package layout
-----------------

.. list-table::
   :header-rows: 1
   :widths: 30 70

   * - Path
     - Holds
   * - ``src/libc.rs``
     - The declarations of the C functions the runtime calls
   * - ``src/state.rs``
     - ``Global``, a static of the runtime's state, which one thread reaches
   * - ``src/alloc.rs``, ``src/alloc/``
     - The slots of 16, 32 and 64 bytes and the larger allocations of ADR-0037
   * - ``src/object.rs``
     - The header of a heap object, its reference count, and immortal objects
   * - ``src/int.rs``, ``src/int/``
     - ``int``: the inline form, the limbs on the heap, ``scratch``, the area a result
       is built in, on the stack when two limbs hold it, and ``arith``, ``compare``,
       ``divide``, ``shift``, ``power`` and ``bits``; ``bits`` reads a negative value
       in the infinite two's complement form Python gives it; and ``float``, an
       ``int`` with a ``float``: ``typy_float_from_int``, the nearest double from the 64
       highest bits with a last bit set when any bit below them is, ``OverflowError``
       past the largest; ``typy_float_compare_int``, the exact order of the two, by
       their bit lengths and then the double's whole part as limbs; and
       ``typy_int_from_float``, ``int()`` of a ``float``, its mantissa shifted to its
       whole part, which raises ``OverflowError: cannot convert float infinity to
       integer`` and ``ValueError: cannot convert float NaN to integer``; and ``truediv``,
       ``typy_int_truediv``, CPython's ``long_true_divide``: the dividend shifted so
       the quotient keeps two or three bits past a double's, or fewer below the
       smallest normal one, divided, rounded to even with whether anything was left
       over, and scaled exactly
   * - ``src/float.rs``, ``src/float/``
     - ``float``: the shortest decimal digits of a double, which Ryu finds with the
       tables ``scripts/generate-float-tables.py`` writes (ADR-0053);
       ``typy_float_truediv``, which the generated code calls only for a divisor of
       zero, to raise ``ZeroDivisionError: division by zero``;
       ``typy_float_floordiv`` and ``typy_float_mod``, CPython's ``_float_div_mod``,
       which raise the same; ``floor`` and an exact ``fmod``, computed in
       ``float/math.rs``, as the archive's ``compiler_builtins`` defines both too
       and its ``fmod`` brings in Rust's unwinding, which the link cannot resolve;
       and its parsing
   * - ``src/float/power.rs``, ``src/float/power/``
     - ``typy_float_pow``, CPython's ``float_pow``, which raises
       ``ZeroDivisionError: zero to a negative power`` and ``OverflowError: (34,
       'Numerical result out of range')``; Arm's ``pow`` in ``power/arm.rs``, in the
       plain and the fused variant ``power/variant.rs`` chooses by the CPU's features
       as glibc does, with the tables ``scripts/generate-pow-tables.py`` derives
       (ADR-0055)
   * - ``src/str.rs``, ``src/str/``
     - ``str``: the 16-byte value, the heap text, ``index``, ``concat``,
       ``compare`` and ``from``, the text of each value, ``repr``, and ``to_int`` and
       ``to_float``, the ``int`` and the ``float`` a text writes, here as ``str``
       takes the numbers' values and not the other way
   * - ``src/unicode.rs``, ``src/unicode/``
     - The Unicode properties of code points, in tables of ranges that
       ``scripts/generate-unicode-tables.py`` writes from CPython 3.15's data
       (ADR-0052): what is printable, what is white space, and the value of each
       decimal digit
   * - ``src/builtins.rs``
     - ``len``, ``abs``, ``min``, ``max``, ``ord``, ``chr``, ``int()``, ``float()``,
       ``str()``, ``bool()`` and ``repr()``
   * - ``src/io.rs``
     - Standard output's buffer, and writes to standard error
   * - ``src/exception.rs``, ``src/exception/``
     - The exception being raised, its traceback, and the report of an uncaught one
   * - ``src/entry.rs``
     - ``typy_start`` and ``typy_finish``, which a program's ``main`` calls
   * - ``Makefile``, ``make archive``
     - The static archive, built with ``cargo rustc --crate-type staticlib``, the
       features ``archive``, which adds the panic handler, and ``leak-check`` when
       asked, ``-C panic=abort`` and ``-C codegen-units=1``, into ``build/home/lib/typy/<target>/``

4. Values
---------

Each TyIR type has one layout, which the code generator and the runtime share:

.. list-table::
   :header-rows: 1
   :widths: 20 80

   * - Type
     - Layout
   * - ``Int``
     - A 64-bit word. When its lowest bit is 0 it is the value shifted left by one, a
       signed integer of 63 bits; when it is 1 it is the address of a big integer, with
       that bit set. Big integers hold their sign, their length and their 64-bit limbs,
       least significant first, with no high zero limb, as the lexer's ``Integer`` does
       (ADR-0021), so each value has one form and two ints are equal when their words
       are, or their limbs are
   * - ``Float``
     - An IEEE 754 double
   * - ``Bool``
     - One byte, 0 or 1
   * - ``None``
     - Nothing; a ``None`` result returns no value
   * - ``Str``
     - 16 bytes (section 4.1)
   * - ``Complex``
     - Two doubles, real then imaginary
   * - ``Union``
     - The member's tag in one byte, then the member's layout, aligned as the widest
       member

A heap object starts with an 8-byte header (NFR-19): a 32-bit reference count and a
32-bit kind. A big integer follows it with its length in limbs, negative for a negative
number, as a signed 32-bit number, and the limbs it has room for as an unsigned one,
then its limbs; a text with its length in bytes, its length in code points and whether
it is all ASCII, each a machine word, then its bytes. An object compiled into the program, such as the text of a long ``str``
constant, has an immortal count, which ``retain`` and ``release`` leave alone, so it
is never freed.

4.1 Strings
~~~~~~~~~~~

A ``str`` is UTF-8 that keeps lone surrogates, as the lexer keeps them (ADR-0022,
ADR-0043). Its 16 bytes hold either:

- **inline text**: up to 15 bytes of text, and in the last byte the length, a flag
  that the text is inline and a flag that it is all ASCII; or
- **a reference**: the address of a heap text, then its length in bytes, whose last
  byte is below ``0x80``, so the inline flag is clear.

A heap text holds its header, its flags and its bytes, which start on a cache line
when the object is larger than 64 bytes (ADR-0037). The length in code points is
counted once, when the text is made, so ``len()`` is constant time. Indexing an ASCII
text is constant time, and another walks it from the start; ``s[-1]`` walks from the
end. Equality compares bytes, and ordering compares bytes too, which in UTF-8 orders
code points, lone surrogates included. Output writes the bytes as they are, with a
lone surrogate written as CPython's ``strict`` error handler refuses it:
``UnicodeEncodeError``.

5. Memory
---------

Allocation follows ADR-0037: an object of 64 bytes or less takes a slot of 16, 32 or
64 bytes from a page of 4 KiB carved into slots of one size, aligned to the slot, and
each size keeps a list of free slots; a larger one comes from ``aligned_alloc`` at a
64-byte boundary. Pages are released when the program finishes. ``retain`` adds a
reference, and a count that reaches the immortal one stays there, so an object with more
than four billion references is never freed rather than freed while in use.
``release`` frees an object when its count reaches zero, and releases what it holds
first (MEM-01). A
failed allocation writes ``MemoryError`` to standard error and exits with status 1
(section 7 of TyIR's design).

A program without cycles frees everything before it exits (NFR-17): ``typy_finish``
releases the module's variables in the reverse order of their first binding, as
CPython clears a module, then the pages. The allocator counts the allocations not yet
freed; with the feature ``leak-check``, ``typy_finish`` reports any left to standard
error, with status 3, and the conformance suite runs every program with it. The unit
tests check the count after each operation, so a leak fails the test that makes it.

With ``leak-check`` the allocator also counts every allocation the program makes and
the most bytes it holds at once, each allocation counted at the size of its slot or
its run of cache lines, the memory it takes. When the program ends, ``typy_finish``
writes them, with the peak resident memory, the line ``VmHWM`` of
``/proc/self/status``, to file descriptor 3, when it is open:

.. code-block:: text

   allocations 1
   peak-heap-bytes 32
   peak-rss-kib 36

The conformance suite opens it to read them (ADR-0046, NFR-42); a program started
without it writes nothing, as the write fails. ``VmHWM`` is the peak of the
program's own memory, which ``exec`` starts afresh; ``getrusage`` keeps the peak of
what the process ran before ``exec``, such as the shell that started the program, so
it does not serve. Without ``leak-check`` the runtime
counts nothing, so a program pays nothing for the figures.

6. Numbers
----------

The code generator emits the fast paths inline: adding, subtracting, multiplying and
comparing two inline ints, with an overflow test, and float arithmetic, which LLVM
does. The runtime takes the rest:

- the absolute value of a big integer, which for one that is not negative is the same
  object with a new reference, as CPython gives it, so only a negative one is copied;
- the order of two ints when either is a big integer: ``typy_int_compare`` returns a
  C ``int`` below, at or above zero, as ``memcmp`` does, which the code generator
  compares with zero, so one function serves the six comparisons; and
  ``typy_int_pow``, an ``int`` to the power of one of zero or more, by squaring, as
  CPython's ``long_pow`` does, which the generated code always calls;
  ``typy_int_min`` and ``typy_int_max``, which give the chosen operand itself with a
  new reference, the left of equal values, and so never allocate;
- big integers: the four operations, floor division and modulo with Python's rounding
  toward negative infinity, power, shifts and the bitwise operations on the two's
  complement of a negative number, with schoolbook and Karatsuba multiplication;
- ``ZeroDivisionError`` with CPython 3.15's messages, ``division by zero`` and ``zero
  to a negative power`` (EXP-03), and ``ValueError: negative shift count`` (EXP-05);
- floor division and modulo, ``typy_int_floordiv`` and ``typy_int_mod``, which write
  the result to the address they take last and return whether they raised: the
  quotient and the remainder of the magnitudes, by one division of a 128-bit number for
  a divisor of one limb, else by Knuth's algorithm D, then rounded towards negative
  infinity, so the remainder takes the divisor's sign;
- the shifts, ``typy_int_lshift`` and ``typy_int_rshift``, which write the result to
  the address they take last and return whether they raised: a negative count raises
  ``ValueError``; a count of 2^63 or more raises ``OverflowError: too many digits in
  integer`` on a left shift of a value other than zero, and a smaller count whose
  result needs more limbs than a big integer holds, 2^31 - 1, raises ``MemoryError``.
  CPython raises ``OverflowError`` from a count 37 below 2^63, so the counts between
  raise ``MemoryError`` here. A right shift by a count past the value's bits gives 0,
  or -1 for a negative value;
- the ``str`` of two joined, ``typy_str_concat``, a new text inline when its 15 bytes
  hold it, else on the heap, written in place, or the other operand itself with a new
  reference when one is empty, as CPython gives it back; and the order of two,
  ``typy_str_compare``, by their bytes, which in generalized UTF-8 is the order of
  their code points, a surrogate's three bytes included;
- the code point at an index, ``typy_str_getitem``, a ``str`` of one, counted from the
  end for a negative index: by its byte in a text of ASCII, else by walking the code
  points, which ADR-0043 accepts for indexing a text that is not ASCII;
  ``IndexError: string index out of range`` outside the text, and ``IndexError: cannot
  fit 'int' into an index-sized integer`` past a machine word;
- ``ord`` and ``chr``, ``typy_str_ord`` and ``typy_str_chr``, with CPython's
  ``TypeError: ord() expected a character, but string of length 2 found`` and
  ``ValueError: chr() arg not in range(0x110000)``; and the write of a ``str``,
  ``typy_str_write``, which refuses a lone surrogate with ``UnicodeEncodeError: 'utf-8'
  codec can't encode character '\ud800' in position 1: surrogates not allowed``,
  writing none of the text, as CPython encodes a text whole before it writes it;
- the ``repr`` of a ``str``, ``typy_str_repr``, as CPython's ``unicode_repr`` writes it:
  the text between single quotes, or double quotes when it holds a single quote and no
  double one; a backslash before each backslash and each quote like those around it;
  ``\t``, ``\n`` and ``\r``; and ``\xhh``, ``\uhhhh`` or ``\Uhhhhhhhh``, in lowercase
  digits, for each other code point ``unicode::printable`` refuses, a lone surrogate
  among them. It measures the result in one pass and writes it in a second; a quote is
  one ASCII byte, which no other code point's UTF-8 holds, so a search of the bytes
  chooses the quotes first;
- the ``str`` repeated, ``typy_str_repeat``, which writes the result to the address it
  takes last and returns whether it raised: the empty text for a count of zero or
  less, the text itself for 1, ``OverflowError: cannot fit 'int' into an index-sized
  integer`` for a count outside a signed word, ``OverflowError: repeated string is too
  long`` for more code points than one counts, and ``MemoryError`` when the text's
  memory cannot be had, which ``alloc::try_allocate`` tells rather than end the
  program;
- the text of an ``int`` in decimal, ``typy_str_from_int``, which is ``str``'s, as
  ``str`` takes ``int``'s values and not the other way. It writes the result to the
  address it takes last and raises CPython's ``ValueError: Exceeds the limit (4300
  digits) for integer string conversion`` past 4,300 digits, not counting the sign, as
  ``sys.get_int_max_str_digits()`` limits it by default (DAT-24); a magnitude of 14,286 bits or
  more has more digits, and is refused before it is divided. ``typy_str_from_int_whole``
  writes every digit, for the instruction TyIR deprecates until 0.6;
- the ``repr`` of a ``float``, ``typy_str_from_float``: the shortest digits that read
  back the same, the closest of them, and of two as close the one whose last digit is
  even, as Ryu finds them (ADR-0053), laid out as CPython's ``format_float_short``
  lays them out in mode ``'r'``: an exponent with its sign and two digits or more when
  the point falls 16 places or more after the first digit or four or more before it,
  ``.0`` after a whole number, as in ``1e+16``, ``1.5e-05``, ``100.0`` and ``-0.0``,
  and ``inf``, ``-inf`` and ``nan`` (DAT-02);
- ``int()`` of a ``str``, ``typy_str_to_int``, which takes the base, 10 for a text
  alone, and writes the result to the address it takes last, as CPython's
  ``PyLong_FromUnicodeObject`` reads it: each code point is first an ASCII byte,
  itself when ASCII, a space for white space and its digit for a decimal digit, as
  ``unicode`` gives them, then come spaces, a sign, the base's prefix, which a base of
  0 takes the base from, digits with single underscores between them, and spaces. A
  base other than 0 and 2 to 36 raises ``ValueError: int() base must be >= 2 and <=
  36, or 0``; a text it does not read raises ``ValueError: invalid literal for int()
  with base 10: 'x'``, quoting 200 code points of its ``repr``; more than 4,300 digits
  in a base that is not a power of two raise CPython's ``ValueError: Exceeds the limit
  (4300 digits) for integer string conversion`` (DAT-24). The value is built in ``scratch``: in
  a base that is a power of two each digit's bits go to their place, in linear time,
  and in another the limbs are multiplied by the base to the power of as many digits
  as a word holds, and those digits added;
- ``float()`` of a ``str``, ``typy_str_to_float``, as CPython's
  ``PyFloat_FromString`` reads it: each code point read as an ASCII byte as for
  ``int()``, into a scratch area on the stack for 64 bytes or fewer and allocated for
  more; ASCII white space dropped at either end, then single underscores between
  digits; and the rest a decimal number, ``inf``, ``infinity`` or ``nan`` in any case,
  with a sign or without, which ``core``'s parser rounds to the nearest double, a tie
  to the even one, as CPython's ``dtoa`` does. A text it does not read raises
  ``ValueError: could not convert string to float: 'x'``, quoting the whole ``repr()``
  of the text. The tests compare it with CPython's answers for texts of the characters
  the grammar turns on, for decimals of up to 25 digits and exponents to 350 either
  way, and for exact midpoints between two doubles.

7. Output
---------

``print`` writes each value's ``str``, joined by ``sep`` and ended by ``end``
(LIB-01). Standard output is buffered as CPython buffers it: by line when it is a
terminal, by blocks of 8 KiB otherwise. Standard error is not buffered. ``typy_finish``
flushes standard output after any traceback is written, so the order of the two
streams on a pipe is CPython's.

8. Exceptions
-------------

The runtime keeps the exception being raised: the name of its built-in class, such as
``ZeroDivisionError``, its message, and its traceback. ``typy_raise(class, message)``
sets it, each a ``Text``, the address and the length of a constant, so raising
allocates nothing but for a long message, and a raising function then returns
``true``. Each frame the
exception leaves adds a line to its traceback before it returns:
``typy_traceback_add(site)`` takes a ``Site``, a constant the code generator lays out
for each raising site with the source's path, the function's name, ``<module>`` for
the module's code, and the line (EXC-24).

A message that holds a value, such as the length ``ord`` names, is built by
``raise_built`` from its parts into a buffer of 1,024 bytes that lives as long as the
program, which each such message fits, the longest being ``int()``'s for an invalid
literal, which quotes 200 code points of a ``repr()``. ``float()``'s message quotes the
whole text, so ``raise_allocated`` writes it to an allocation of its length, with the
function that frees it, which the exception calls once it is written or when another
replaces it, so the leak check finds nothing live. Only a program that makes such a
message links that function.

The traceback keeps runs, a place and the number of frames in a row at it, as a
recursion repeats one place, compared by path, line and function as CPython compares
them. It holds 1,024 runs, which any program CPython runs without ``RecursionError``
fits, as such a program is fewer than 1,000 frames deep; past that, the outermost
frame takes the last run's place, so the frame of the module's code stays last.

An uncaught exception reaches the program's ``main``, which calls
``typy_report_uncaught``. It writes, as CPython writes its traceback:

.. code-block:: text

   Traceback (most recent call last):
     File "/home/ada/average.py", line 9, in <module>
     File "/home/ada/average.py", line 4, in average
   ZeroDivisionError: division by zero

A run of more than three frames is written as three lines and ``[Previous line
repeated N more times]``, and an exception without a message as its class alone, as
CPython writes them. ``typy_finish`` then flushes standard output and returns the exit
status 1 (STD-07). The path is the source's absolute path, as CPython writes the path
of the script it runs. The source line and the markers CPython adds under it are left
out, as the program does not carry its source.

**Recursion.** Each function's entry compares the address of its frame with
``typy_stack_limit``, a word the runtime exports, and calls ``typy_raise_recursion``,
which raises ``RecursionError: maximum recursion depth exceeded``, when it is below
(FUN-02). ``typy_start`` sets the limit from the address of its own frame and the size
the process may grow its stack to, ``getrlimit``'s ``RLIMIT_STACK``, or 8 MiB when that
is unlimited, less a margin of 64 KiB for the runtime's own frames and for what lies
above ``typy_start``'s frame: ``main``'s, the arguments and the environment. The limit
depends on the stack, not on a count of calls, so a program may recurse deeper than
CPython's limit of 1,000 allows, which STD-06 leaves free: a function of two ``int``
parameters recurses about 100,000 times on a stack of 8 MiB.

9. Entry and exit
-----------------

The code generator writes the program's ``main``: it calls ``typy_start()``, which
records the stack limit and whether standard output is a terminal; then ``__main__``;
then ``typy_report_uncaught`` when ``__main__`` raised; then ``typy_finish``, which
releases the module and the pages, flushes the output, and returns 0, or 1 after an
uncaught exception.

10. Verification
----------------

.. list-table::
   :header-rows: 1
   :widths: 20 35 45

   * - Level
     - Where
     - What it proves
   * - Unit
     - ``src/**/tests.rs``, built with the standard library for the tests
     - The allocator's slots and alignment (NFR-41), each operation of big integers
       against a reference written with ``u128`` and with property tests, the text of
       every number against CPython's for a table of values, strings' layout,
       indexing and comparison, the ``repr`` of every code point against the
       checksums of CPython's that ``make unicode-tables`` writes (ADR-0052), and the
       ``repr`` of 262,144 pseudo-random doubles, of the ends of each binary exponent,
       of ties and of the powers of ten against those ``make float-tables`` writes
       (ADR-0053)
   * - Miri
     - ``make miri``
     - The unit tests under Miri, which finds undefined behaviour in the runtime's
       unsafe code (NFR-10)
   * - Oracle
     - ``tests/oracle.rs``
     - The text and arithmetic of generated big integers equal CPython's
   * - Conformance
     - ``typy-conformance``
     - Every accepted program runs with output, error stream and status equal to
       CPython's, without a leak (STD-05, STD-07, NFR-17), with its recorded
       allocations, peak heap bytes and resident memory (NFR-42), and a hello world
       built with ``--release-small`` is under 100 KB (NFR-13)

The crate is covered to 100 percent of its lines, functions, regions and branches, as
the resolver is.

11. Risks
---------

.. list-table::
   :header-rows: 1
   :widths: 40 60

   * - Risk
     - Answer
   * - Big-integer arithmetic is slow or wrong
     - Property tests against ``u128`` and the oracle against CPython; Karatsuba from
       the size where it pays, as measured.
   * - Unsafe code in the runtime breaks memory safety
     - Miri runs the unit tests, the conformance suite checks for leaks, and every
       line is covered.
   * - Indexing a long non-ASCII string is slow
     - It walks the text, as PyPy did before it kept an index; an index of every
       64th code point is the remedy if a benchmark shows the need.
   * - The Unicode tables grow the programs that read them
     - The printable table is 5,920 bytes, linked only where ``repr`` of a ``str`` is;
       once several properties are needed, one two-stage table for all of them takes
       less, as ADR-0052 records.

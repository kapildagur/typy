Architecture decision records
=============================

.. list-table::
   :widths: 25 75

   * - Document
     - Architecture decision records
   * - Version
     - 0.14
   * - Status
     - Draft
   * - Owner
     - TyPy contributors
   * - Last updated
     - 2026-12-13

Each record states one decision, the options weighed, and why one was chosen. An
accepted record is not rewritten; a later record supersedes it.

.. list-table::
   :header-rows: 1
   :widths: 15 55 15 15

   * - Record
     - Decision
     - Status
     - Date
   * - :doc:`ADR-0001 <0001-write-the-lexer-following-cpythons-tokenizer>`
     - Write the lexer following CPython's tokenizer
     - Accepted
     - 2026-11-30
   * - :doc:`ADR-0002 <0002-give-cpythons-token-stream-with-lossless-f-string-middles>`
     - Give CPython's token stream, with lossless f-string middles
     - Accepted
     - 2026-11-30
   * - :doc:`ADR-0003 <0003-run-typy-langs-development-image>`
     - Run typy-lang's development image
     - Superseded by ADR-0009
     - 2026-11-30
   * - :doc:`ADR-0004 <0004-take-name-characters-from-cpythons-unicode-data>`
     - Take name characters from CPython's Unicode data
     - Accepted
     - 2026-11-30
   * - :doc:`ADR-0005 <0005-classify-type-comments-as-cpythons-tokenizer-does>`
     - Classify type comments as CPython's tokenizer does
     - Accepted
     - 2026-11-30
   * - :doc:`ADR-0006 <0006-follow-python-3-15-alone>`
     - Follow Python 3.15 alone
     - Superseded by ADR-0013
     - 2026-11-30
   * - :doc:`ADR-0007 <0007-run-ci-on-the-runner-without-the-development-image>`
     - Run CI on the runner without the development image
     - Accepted
     - 2026-12-01
   * - :doc:`ADR-0008 <0008-enforce-module-and-folder-limits-in-the-gate>`
     - Enforce module and folder limits in the gate
     - Accepted
     - 2026-12-01
   * - :doc:`ADR-0009 <0009-keep-the-development-container-out-of-the-repository>`
     - Keep the development container out of the repository
     - Superseded by ADR-0010
     - 2026-12-01
   * - :doc:`ADR-0010 <0010-build-a-minimal-development-image-from-this-repository>`
     - Build a minimal development image from this repository
     - Accepted
     - 2026-12-01
   * - :doc:`ADR-0011 <0011-build-the-compiler-as-the-phases-of-a-compiler-one-crate-each>`
     - Build the compiler as the phases of a compiler, one crate each
     - Accepted
     - 2026-12-01
   * - :doc:`ADR-0012 <0012-accept-the-whole-language-and-refuse-what-cannot-be-typed>`
     - Accept the whole language and refuse what cannot be typed
     - Accepted
     - 2026-12-01
   * - :doc:`ADR-0013 <0013-follow-python-3-15-and-every-later-version>`
     - Follow Python 3.15 and every later version
     - Accepted
     - 2026-12-01
   * - :doc:`ADR-0014 <0014-run-programs-on-one-thread-until-1-0>`
     - Run programs on one thread until 1.0
     - Accepted
     - 2026-12-01
   * - :doc:`ADR-0015 <0015-accept-an-int-where-a-float-is-declared>`
     - Accept an int where a float is declared
     - Accepted
     - 2026-12-01
   * - :doc:`ADR-0016 <0016-type-classes-that-metaclasses-and-decorators-make-from-their-annotations>`
     - Type classes that metaclasses and decorators make from their annotations
     - Accepted
     - 2026-12-01
   * - :doc:`ADR-0017 <0017-reach-the-methods-of-list-and-dict-subclasses-by-an-exact-type-check>`
     - Reach the methods of list and dict subclasses by an exact-type check
     - Accepted
     - 2026-12-01
   * - :doc:`ADR-0018 <0018-lay-out-classes-with-several-bases-with-offset-tables>`
     - Lay out classes with several bases with offset tables
     - Accepted
     - 2026-12-01
   * - :doc:`ADR-0019 <0019-mark-a-deleted-attribute-in-its-slot>`
     - Mark a deleted attribute in its slot
     - Accepted
     - 2026-12-01
   * - :doc:`ADR-0020 <0020-run-threads-from-1-1-and-verify-them-under-threadsanitizer>`
     - Run threads from 1.1 and verify them under ThreadSanitizer
     - Accepted
     - 2026-12-01
   * - :doc:`ADR-0021 <0021-hold-integer-literals-in-the-runtimes-layout>`
     - Hold integer literals in the runtime's layout
     - Accepted
     - 2026-12-01
   * - :doc:`ADR-0022 <0022-hold-string-values-as-generalized-utf-8>`
     - Hold string values as generalized UTF-8
     - Accepted
     - 2026-12-01
   * - :doc:`ADR-0023 <0023-generate-unicode-names-and-normalization-tables-from-cpython>`
     - Generate Unicode names and normalization tables from CPython
     - Superseded by ADR-0025
     - 2026-12-01
   * - :doc:`ADR-0024 <0024-decode-literal-values-with-functions-of-the-lexer>`
     - Decode literal values with functions of the lexer
     - Accepted
     - 2026-12-01
   * - :doc:`ADR-0025 <0025-keep-character-names-as-sorted-lines-of-text>`
     - Keep character names as sorted lines of text
     - Accepted
     - 2026-12-01
   * - :doc:`ADR-0026 <0026-generate-the-parser-from-cpythons-peg-grammar>`
     - Generate the parser from CPython's PEG grammar
     - Accepted
     - 2026-12-01
   * - :doc:`ADR-0027 <0027-generate-the-syntax-tree-from-cpythons-asdl>`
     - Generate the syntax tree from CPython's ASDL
     - Accepted
     - 2026-12-01
   * - :doc:`ADR-0028 <0028-stop-at-the-first-syntax-error-as-cpython-does>`
     - Stop at the first syntax error, as CPython does
     - Accepted
     - 2026-12-01
   * - :doc:`ADR-0029 <0029-share-each-node-of-the-syntax-tree-behind-an-arc>`
     - Share each node of the syntax tree behind an Arc
     - Accepted
     - 2026-12-01
   * - :doc:`ADR-0030 <0030-port-cpythons-symbol-table-into-the-resolve-crate>`
     - Port CPython's symbol table into the resolve crate
     - Accepted
     - 2026-12-01
   * - :doc:`ADR-0031 <0031-check-the-code-generators-errors-in-the-resolve-crate>`
     - Check the code generator's errors in the resolve crate
     - Accepted
     - 2026-12-01
   * - :doc:`ADR-0032 <0032-read-a-load-of-debug-as-a-constant-before-the-symbol-table>`
     - Read a load of ``__debug__`` as a constant before the symbol table
     - Accepted
     - 2026-12-01
   * - :doc:`ADR-0033 <0033-report-the-errors-after-parsing-as-the-parsers-syntax-error>`
     - Report the errors after parsing as the parser's SyntaxError
     - Accepted
     - 2026-12-01
   * - :doc:`ADR-0034 <0034-let-an-error-after-parsing-have-no-place>`
     - Let an error after parsing have no place
     - Accepted
     - 2026-12-02
   * - :doc:`ADR-0035 <0035-answer-what-a-name-is-with-questions-its-symbol-answers>`
     - Answer what a name is with questions its symbol answers
     - Accepted
     - 2026-12-05
   * - :doc:`ADR-0036 <0036-hold-scalars-short-strings-and-small-tuples-without-the-heap>`
     - Hold scalars, short strings and small tuples without the heap
     - Accepted
     - 2026-12-05
   * - :doc:`ADR-0037 <0037-keep-each-small-object-within-one-cache-line>`
     - Keep each small object within one cache line
     - Accepted
     - 2026-12-05
   * - :doc:`ADR-0038 <0038-give-the-middle-phases-a-typed-tree-of-the-checkers-own>`
     - Give the middle phases a typed tree of the checker's own
     - Accepted
     - 2026-12-05
   * - :doc:`ADR-0039 <0039-declare-the-built-ins-in-typed-python-stubs>`
     - Declare the built-ins in typed Python stubs
     - Accepted
     - 2026-12-05
   * - :doc:`ADR-0040 <0040-give-each-rule-one-diagnostic-code>`
     - Give each rule one diagnostic code
     - Accepted
     - 2026-12-05
   * - :doc:`ADR-0041 <0041-carry-exceptions-by-error-return>`
     - Carry exceptions by error return
     - Accepted
     - 2026-12-05
   * - :doc:`ADR-0042 <0042-link-programs-statically-with-musl-by-default>`
     - Link programs statically with musl by default
     - Accepted
     - 2026-12-05
   * - :doc:`ADR-0043 <0043-hold-a-strings-text-as-utf-8-with-an-ascii-flag>`
     - Hold a string's text as UTF-8 with an ASCII flag
     - Accepted
     - 2026-12-05
   * - :doc:`ADR-0044 <0044-parse-the-command-line-with-clap>`
     - Parse the command line with clap
     - Accepted
     - 2026-12-05
   * - :doc:`ADR-0045 <0045-report-a-broken-installation-with-ty8-codes-and-status-1>`
     - Report a broken installation with TY8 codes and status 1
     - Accepted
     - 2026-12-05
   * - :doc:`ADR-0046 <0046-measure-each-conformance-program-s-memory-instructions-and-size>`
     - Measure each conformance program's memory, instructions and size
     - Superseded by ADR-0048
     - 2026-12-05
   * - :doc:`ADR-0047 <0047-hold-peak-resident-memory-within-5-percent-or-8-kib>`
     - Hold peak resident memory within 5 percent or 8 KiB
     - Accepted
     - 2026-12-05
   * - :doc:`ADR-0048 <0048-commit-each-program-s-memory-figures-and-keep-its-machine-figures-in-the-build>`
     - Commit each program's memory figures and keep its machine figures in the build
     - Accepted
     - 2026-12-05
   * - :doc:`ADR-0049 <0049-prove-that-each-call-finds-what-it-reaches-bound>`
     - Prove that each call finds what it reaches bound
     - Accepted
     - 2026-12-06
   * - :doc:`ADR-0050 <0050-hold-each-built-in-class-to-its-whole-python-3-15-surface>`
     - Hold each built-in class to its whole Python 3.15 surface
     - Accepted
     - 2026-12-06
   * - :doc:`ADR-0051 <0051-declare-what-the-built-ins-plan-in-the-stub-with-its-release>`
     - Declare what the built-ins plan in the stub, with its release
     - Accepted
     - 2026-12-07
   * - :doc:`ADR-0052 <0052-take-the-runtimes-unicode-properties-from-cpythons-data>`
     - Take the runtime's Unicode properties from CPython's data
     - Accepted
     - 2026-12-09
   * - :doc:`ADR-0053 <0053-write-a-floats-shortest-digits-with-ryu>`
     - Write a float's shortest digits with Ryu
     - Accepted
     - 2026-12-10
   * - :doc:`ADR-0054 <0054-reuse-cpythons-instruction-count-while-the-program-and-interpreter-are-unchanged>`
     - Reuse CPython's instruction count while the program and the interpreter are
       unchanged
     - Accepted
     - 2026-12-12
   * - :doc:`ADR-0055 <0055-raise-a-float-to-a-power-as-glibc-does-on-the-same-cpu>`
     - Raise a float to a power as glibc does on the same CPU
     - Accepted
     - 2026-12-13
   * - :doc:`ADR-0056 <0056-take-a-programs-peak-resident-memory-as-the-least-of-three-runs>`
     - Take a program's peak resident memory as the least of three runs
     - Accepted
     - 2026-12-13
   * - :doc:`ADR-0057 <0057-mark-a-member-typy-refuses-as-a-later-cpython-does>`
     - Mark a member TyPy refuses as a later CPython does
     - Accepted
     - 2026-12-14
   * - :doc:`ADR-0058 <0058-credit-a-requirement-no-program-can-show-to-the-test-that-shows-it>`
     - Credit a requirement no program can show to the test that shows it
     - Accepted
     - 2026-12-15

.. toctree::
   :hidden:
   :glob:

   0*

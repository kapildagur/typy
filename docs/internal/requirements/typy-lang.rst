Appendix A. Requirements of typy-lang
=====================================

typy-lang, TyPy's earlier implementation, stated its requirements in its software
requirements specification, version 1.187 of 2026-11-30. This specification takes in
each of them. A requirement keeps its typy-lang ID and text except as this appendix
says, and every requirement takes three changes:

- The release is the one TyPy's release plan gives the requirement (section 8), not
  typy-lang's.
- A requirement of the language areas, TYP, DAT, EXP, SMT, CST, FUN, CLS, GEN, EXC and
  MOD, is M, as TyPy 1.0 accepts the whole typeable language (STD-01).
- The numbers of typy-lang's decision records and of its settled issues are left out,
  "reject" reads "refuse", and a Language Reference section is the section of the same
  title in the reference for Python 3.15.

A.1 Requirements with another ID
--------------------------------

typy-lang's TYP-n is TyPy's TYP-(n+2), after TYP-01 and TYP-02, and its DIA-n is TyPy's
DIA-(n+3), after the lexical diagnostics DIA-01 to DIA-03. The other areas whose IDs
TyPy already used take these IDs:

.. list-table::
   :header-rows: 1

   * - typy-lang ID
     - TyPy ID
   * - STD-01
     - SYN-01
   * - STD-02
     - STD-05
   * - STD-03
     - STD-06
   * - STD-05
     - STD-07
   * - STD-06
     - STD-08
   * - STD-08
     - STD-09
   * - LEX-01
     - SRC-05
   * - LEX-05
     - STR-04
   * - LEX-07
     - FTS-04
   * - LEX-10
     - STR-05
   * - LEX-11
     - SYN-02
   * - LEX-12
     - EXP-29
   * - LEX-13
     - DAT-22
   * - NFR-01
     - NFR-13
   * - NFR-02
     - NFR-14
   * - NFR-03
     - NFR-09
   * - NFR-04
     - NFR-15
   * - NFR-05
     - NFR-16
   * - NFR-06
     - NFR-11
   * - NFR-07
     - NFR-10
   * - NFR-08
     - NFR-17
   * - NFR-09
     - NFR-12
   * - NFR-10
     - NFR-18
   * - NFR-11
     - NFR-04
   * - NFR-12
     - NFR-19
   * - NFR-13
     - NFR-20
   * - NFR-14
     - NFR-21
   * - NFR-15
     - NFR-22
   * - NFR-16
     - NFR-23
   * - NFR-17
     - NFR-24
   * - NFR-18
     - NFR-25
   * - NFR-19
     - NFR-26
   * - NFR-20
     - NFR-27
   * - NFR-21
     - NFR-08
   * - NFR-24
     - NFR-28
   * - NFR-25
     - NFR-29
   * - NFR-26
     - NFR-30
   * - NFR-27
     - NFR-31
   * - NFR-29
     - NFR-32
   * - NFR-30
     - NFR-33
   * - NFR-31
     - NFR-34
   * - C-01
     - C-01
   * - C-03
     - C-04
   * - C-04
     - C-05
   * - C-05
     - C-06
   * - A-01
     - A-04
   * - A-02
     - A-02
   * - A-03
     - A-03
   * - A-04
     - A-05
   * - OI-52
     - OI-09
   * - OI-56
     - OI-10
   * - OI-57
     - OI-11
   * - OI-60
     - OI-16
   * - OI-61
     - OI-12

A.2 Requirements taken with a change
------------------------------------

.. list-table::
   :header-rows: 1
   :widths: 16 12 72

   * - typy-lang ID
     - TyPy ID
     - Change
   * - CLI-02
     - CLI-02
     - Without typy-lang's release of ``sys.argv``.
   * - CLI-04
     - CLI-04
     - The phases of TyPy's architecture: the tokens added, typy-lang's ``tyir-mem`` not kept.
   * - CLI-05
     - CLI-05
     - One rule with CLI-20.
   * - CLI-12
     - CLI-12
     - The floors of ADR-0013.
   * - CLS-01
     - CLS-01
     - typy-lang declared attributes only in ``__init__`` and the class body; mypy reads an assignment in any method, so such a class is typeable (ADR-0012).
   * - CLS-13
     - CLS-13
     - The refusal of other overrides before single inheritance is not kept (CLS-04).
   * - CLS-14
     - CLS-14
     - The refusal of other uses of ``super()`` is not kept (CLS-26, CLS-29, CLS-36).
   * - CLS-48
     - CLS-48
     - One rule with CLS-49.
   * - CLS-49
     - CLS-49
     - typy-lang refused an instance whose class defines a method again where its base is declared; CPython accepts it, so it is typeable (ADR-0012), and ``Any`` is not a type TyPy holds (TYP-02).
   * - CLS-50
     - CLS-50
     - The clause on values held as ``Any`` is not kept (TYP-02).
   * - CLS-59
     - CLS-59
     - typy-lang planned it for 2.0, after the layouts of 1.0 were fixed; it is typeable, so STD-01 needs it by 1.0 (ADR-0018).
   * - CLS-61
     - CLS-61
     - typy-lang planned it for 2.0; it is typeable, so STD-01 needs it by 1.0 (ADR-0019).
   * - CLS-62
     - CLS-62
     - typy-lang planned attributes added and replaced at run time for 2.0; ADR-0012 keeps what is typeable, the deletion, and refuses the rest.
   * - CLS-63
     - CLS-63
     - typy-lang planned all of these for 2.0; ADR-0012 accepts the typeable forms by 1.0.
   * - DAT-18
     - DAT-18
     - Every floor has ``frozendict`` (ADR-0013).
   * - DAT-19
     - DAT-19
     - Wording only.
   * - DIA-08
     - DIA-11
     - Names no CPython version.
   * - EXC-06
     - EXC-06
     - Every floor warns (ADR-0013).
   * - EXC-07
     - EXC-07
     - typy-lang refused a bare ``raise`` outside an ``except`` clause; a function called from a handler re-raises with it, so it is typeable (ADR-0012).
   * - EXC-09
     - EXC-09
     - typy-lang refused other expressions; their type is known, so they are typeable (ADR-0012).
   * - EXC-22
     - EXC-22
     - Every floor has ``PythonFinalizationError`` and ``ImportCycleError`` (ADR-0013).
   * - EXP-04
     - EXP-04
     - typy-lang refused the forms whose result has two types; with ``complex`` (DAT-22) and unions they are typeable (ADR-0012).
   * - EXP-06
     - EXP-06
     - typy-lang compared only values of one type, or ``int`` with ``float``; ADR-0012 accepts every comparison CPython defines.
   * - EXP-09
     - EXP-09
     - typy-lang required both operands to have one type; a union is typeable (ADR-0012).
   * - EXP-10
     - EXP-10
     - typy-lang refused the truth of other objects; CPython defines it, so it is typeable (ADR-0012).
   * - EXP-11
     - EXP-11
     - typy-lang required both branches to have one type; a union is typeable (ADR-0012).
   * - EXP-23
     - EXP-23
     - Every floor has PEP 798 (ADR-0013).
   * - FUN-21
     - FUN-21
     - typy-lang planned it for 1.1; it is typeable, so STD-01 needs it by 1.0.
   * - GEN-01
     - GEN-01
     - The refusal of ``TypeVar`` before GEN-21 is not kept.
   * - GEN-05
     - GEN-05
     - Gives the reason for the refusal.
   * - GEN-07
     - GEN-07
     - Without typy-lang's interface files.
   * - GEN-21
     - GEN-21
     - Wording only.
   * - LEX-01
     - SRC-05
     - Moved to the source text of the lexical areas.
   * - LEX-05
     - STR-04
     - The literals themselves are STR-01; their concatenation is kept.
   * - LEX-07
     - FTS-04
     - The tokens are FTS-01; the evaluation is kept, with self-documenting fields named.
   * - LEX-10
     - STR-05
     - Part of the decoded literal values of release 0.2.
   * - LEX-11
     - SYN-02
     - Brackets and blocks are LAY-04; the depth of other nesting follows CPython's parser, where typy-lang fixed 25,000, so that no program CPython refuses is accepted (SYN-01).
   * - LEX-12
     - EXP-29
     - Every floor has t-strings (ADR-0013).
   * - LEX-13
     - DAT-22
     - Moved to the built-in types; LEX-08's refusal before it is not kept.
   * - LIB-03
     - LIB-03
     - Names the document.
   * - LIB-26
     - LIB-26
     - Every floor has ``math.integer`` (ADR-0013).
   * - LIB-29
     - LIB-29
     - Without typy-lang's diagnostic code.
   * - LIB-32
     - LIB-32
     - The names 3.13 and 3.14 add are in every floor (ADR-0013).
   * - LIB-42
     - LIB-42
     - The refusal of the other names before LIB-07 is not kept.
   * - LIB-46
     - LIB-46
     - ADR-0014 adds memory safety under races, and ADR-0020 sets the release.
   * - LIB-47
     - LIB-47
     - typy-lang planned these for 2.0; ADR-0012 accepts the typeable reads by 1.0 and refuses the writes.
   * - LIB-48
     - LIB-48
     - Says how an ahead-of-time compiler runs them, without typy-lang's open issues.
   * - LIB-51
     - LIB-51
     - Names no older version.
   * - LIB-53
     - LIB-53
     - Every floor has ``float.from_number`` (ADR-0013).
   * - LIB-56
     - LIB-56
     - Every floor has ``resize`` and ``take_bytes`` (ADR-0013).
   * - LIB-60
     - LIB-60
     - Every floor has ``sentinel`` (ADR-0013).
   * - MEM-02
     - MEM-02
     - Only a list that receives no ``int`` keeps 8 bytes per item, since ADR-0015 accepts an ``int`` where a ``float`` is declared.
   * - MEM-06
     - MEM-06
     - Traces what an exception keeps, so a cycle through a generator's frame is freed (OI-09).
   * - MOD-03
     - MOD-03
     - Names no CPython version.
   * - MOD-05
     - MOD-05
     - typy-lang refused every cycle; CPython runs those that read no name early, which are typeable (ADR-0012).
   * - MOD-06
     - MOD-06
     - Every floor has lazy imports (ADR-0013).
   * - MOD-07
     - MOD-07
     - Every floor has lazy imports (ADR-0013).
   * - MOD-09
     - MOD-09
     - typy-lang refused them; their types are known, so they are typeable (ADR-0012).
   * - MOD-10
     - MOD-10
     - Gives the reason for the one difference from CPython's text.
   * - MOD-18
     - MOD-18
     - Without typy-lang's diagnostic code.
   * - MOD-19
     - MOD-19
     - Every floor has ``PurePath.parser`` (ADR-0013).
   * - NFR-11
     - NFR-04
     - Every line, function, region and branch, where typy-lang asked for 96 percent of lines and branches.
   * - NFR-31
     - NFR-34
     - Reported from 1.0, where typy-lang began in 2.0, as 1.0 accepts the whole typeable language (STD-01).
   * - SMT-05
     - SMT-05
     - typy-lang refused ``del`` of attributes and names until later releases.
   * - STD-01
     - SYN-01
     - Adds CPython's message, as the lexer's diagnostics have it (DIA-01).
   * - STD-08
     - STD-09
     - The part on new versions is STD-04 (ADR-0013); the part on end of life is kept.
   * - TYP-04
     - TYP-06
     - Names the inference of results as the exception it is.
   * - TYP-05
     - TYP-07
     - One rule with TYP-29, which infers the item types typy-lang first required annotated.
   * - TYP-09
     - TYP-11
     - typy-lang refused an ``int`` where a ``float`` is declared; ADR-0015 accepts it, as the typing specification does, and keeps the value an ``int``.
   * - TYP-24
     - TYP-26
     - typy-lang checked a cast when the program runs; ADR-0012 refuses what cannot be proved.
   * - TYP-31
     - TYP-33
     - typy-lang raised ``TypeError`` where a guard lied; ADR-0012 refuses what cannot be proved, and every floor has ``TypeIs``.
   * - TYP-34
     - TYP-36
     - One rule, without the release typy-lang added the tests of ``None`` in.
   * - TYP-38
     - TYP-40
     - Every narrowing ``mypy --strict`` applies, not those of one corpus run.
   * - TYP-39
     - TYP-41
     - Every floor defers annotations, so the refusal below 3.14 does not arise (ADR-0013).

A.3 Requirements not taken
--------------------------

.. list-table::
   :header-rows: 1
   :widths: 16 84

   * - typy-lang ID
     - Reason
   * - STD-04
     - STD-02 states it.
   * - STD-07
     - STD-03 and LIB-08 state it.
   * - LEX-02
     - LAY-01 to LAY-03 and CMT-01 state it.
   * - LEX-03
     - NUM-01 states it.
   * - LEX-04
     - NUM-01 states it.
   * - LEX-06
     - STR-01 states it.
   * - LEX-08
     - DAT-22 accepts imaginary literals.
   * - LEX-09
     - SRC-01 states it.
   * - TYP-25
     - ADR-0012: a value of type ``Any`` is refused where it is used (TYP-02).
   * - TYP-40
     - ADR-0012: a value without a known type is refused (TYP-12).
   * - EXP-08
     - EXP-28 accepts ``is`` and ``is not`` on any two objects.
   * - EXC-12
     - EXC-22 makes them from CPython's arguments, and CLS-03 accepts classes derived from them.
   * - NFR-22
     - The speed targets of the releases before 1.0 belong to the release plan (section 8).
   * - NFR-23
     - The speed targets of the releases before 1.0 belong to the release plan (section 8).
   * - NFR-28
     - It states how typy-lang's benchmark tool runs in parallel, not a quality of TyPy.
   * - C-02
     - TyPy reads Python with its own lexer and parser (ADR-0001, ADR-0011).
   * - OI-53
     - TYP-25 is not taken.
   * - OI-54
     - ADR-0012 refuses ``eval`` and ``exec`` of text made while the program runs (section 6).
   * - OI-55
     - CPython's extension modules are out of scope (section 6).

typy-lang's release plan is not taken: TyPy's own is section 8 of this document.

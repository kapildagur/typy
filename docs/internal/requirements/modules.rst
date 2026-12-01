4.13 Modules and imports
========================

.. list-table::
   :header-rows: 1
   :widths: 11 69 10 10

   * - ID
     - Requirement
     - Priority
     - Release
   * - MOD-01
     - A program shall be built from several ``.py`` files, found from the main file's directory and from paths set in ``typy.toml`` (LR 5.3).
     - M
     - 0.7
   * - MOD-02
     - Packages with ``__init__.py`` and relative imports shall be accepted (LR 5.7).
     - M
     - 0.7
   * - MOD-03
     - Each module shall be initialised once: at its first eager import, or at the first use of a name bound by a lazy import, in the order CPython initialises it (LR 5.4).
     - M
     - 0.7
   * - MOD-04
     - An import whose name is computed at run time shall be refused (LR 5.1).
     - M
     - 0.7
   * - MOD-05
     - A circular import shall be accepted where no module reads a name of another before that module binds it, and refused otherwise with the cycle shown (LR 5.4).
     - M
     - 0.7
   * - MOD-06
     - ``lazy import`` and ``lazy from ... import`` (PEP 810) shall be accepted at module level, and shall bind the name without initialising the module (LR 7.11.1).
     - M
     - 0.7
   * - MOD-07
     - A module-level ``__lazy_modules__`` list of string literals shall make the listed imports of that module lazy, as PEP 810 defines (LR 7.11.1.1).
     - M
     - 0.7
   * - MOD-08
     - An exception raised while a lazily imported module initialises shall be raised at the first use of the name, and a later use shall try the initialisation again, as PEP 810 defines.
     - M
     - 0.7
   * - MOD-09
     - ``sys.set_lazy_imports``, ``sys.set_lazy_imports_filter``, ``sys.get_lazy_imports``, ``sys.get_lazy_imports_filter`` and ``sys.lazy_modules`` shall set and report how the program's imports run, as CPython's do.
     - M
     - 0.7
   * - MOD-10
     - An imported module shall be an object of type ``module`` whose attributes are its module-level names: ``m.x`` shall read and ``m.x = v`` assign them, the object may be bound to other names and compared with ``is``, and its text shall name its path from the project root, not the absolute path CPython shows, so a build does not depend on its directory (NFR-11) (LR 5.3).
     - M
     - 0.7
   * - MOD-11
     - A name a module binds by a lazy import shall be usable from another module, a module variable shall be assignable as ``m.x = v`` through a lazily imported module ``m``, and a name shall be bindable by more than one lazy import of the module.
     - M
     - 0.7
   * - MOD-12
     - A function or a class shall be bindable by more than one import of a module, eager or lazy, and by an import inside a block, a call running the one the import that ran last bound, and raising ``NameError`` when none has run.
     - M
     - 0.7
   * - MOD-13
     - A module shall be importable inside a function of a module that it imports at module level.
     - M
     - 0.7
   * - MOD-14
     - A name that imports bind to more than one function or class shall be usable as a value, in an annotation and from another module.
     - M
     - 0.11
   * - MOD-15
     - An ``__init__`` shall be able to import a module that imports its own module at module level.
     - M
     - 0.11
   * - MOD-16
     - From 1.0, TyPy modules shall link to each other as shared libraries against one shared runtime, through a stable ABI of object layouts, exception state and type identity that every 1.x release keeps.
     - S
     - 1.0
   * - MOD-17
     - ``from module import *`` shall bind the names the module's ``__all__`` lists, or else its names that do not start with an underscore, as CPython binds them (LR 7.11).
     - M
     - 0.11
   * - MOD-18
     - A module of the program named like a standard module shall be read where CPython reads it: never for a module every CPython build has before it reads the script's directory, such as ``sys``, ``os`` and ``time``; in place of the standard module, also where a standard module imports it, for one CPython writes in Python, such as ``random``; and a module that some CPython builds build in, such as ``math``, shall be refused (LR 5.3).
     - M
     - 0.11
   * - MOD-19
     - A module object held other than by a name, such as in a class variable ``parser = os.path``, shall give its module-level names as attributes, as MOD-10 gives them through a name, and ``pathlib.PurePath.parser`` shall be such a module object (LR 5.3).
     - M
     - 0.11

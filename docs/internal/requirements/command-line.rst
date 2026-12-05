4.18 Command line and builds
============================

.. list-table::
   :header-rows: 1
   :widths: 11 69 10 10

   * - ID
     - Requirement
     - Priority
     - Release
   * - CLI-01
     - ``typy build FILE`` shall produce a native executable for the host.
     - M
     - 0.5
   * - CLI-02
     - ``typy run FILE [-- ARGS]`` shall build and run the program, starting it with ``ARGS`` as its command-line arguments, which it reads as ``sys.argv[1:]`` (LIB-04).
     - M
     - 0.5
   * - CLI-03
     - ``typy check PATH`` shall report every diagnostic without generating code.
     - M
     - 0.5
   * - CLI-04
     - ``typy build --emit=STAGE`` shall write the output of one phase as deterministic text, for ``tokens``, ``ast``, ``typed-ast``, ``tyir``, ``llvm-ir`` and ``asm``, and as an object file for ``obj``.
     - M
     - 0.5
   * - CLI-05
     - ``typy build`` shall offer the modes ``debug``, the default, ``--release`` and ``--release-small``, which stand for ``-O0``, ``-O2`` and ``-Oz`` (CLI-20).
     - M
     - 0.5
   * - CLI-06
     - The exit status of ``typy`` shall be 0 on success, 1 when the program has errors or cannot be built, 2 on wrong command usage, and 101 on an internal compiler error (ADR-0045).
     - M
     - 0.5
   * - CLI-07
     - Project settings shall be read from ``typy.toml``, and a command line flag shall override the same setting in the file.
     - S
     - 0.7
   * - CLI-08
     - ``typy build --target TRIPLE`` and ``typy check --target TRIPLE`` shall build and check for each target the host supports, each Linux target on a Linux host and ``aarch64-apple-darwin`` on a macOS host, and another triple shall be a usage error that lists the host's targets.
     - S
     - 0.10
   * - CLI-09
     - ``typy build --lib static`` shall produce a static library and ``--lib shared`` a shared library.
     - M
     - 0.10
   * - CLI-10
     - ``typy explain CODE`` shall print an explanation of the diagnostic with a wrong and a corrected example.
     - S
     - 0.7
   * - CLI-11
     - ``typy`` shall read no environment variable that changes the output, except ``TYPY_HOME``; ``NO_COLOR``, which only takes the colour from diagnostics on a terminal (CLI-26); and ``RUST_BACKTRACE``, which only adds a backtrace to Rust's report of an internal error.
     - M
     - 0.5
   * - CLI-12
     - The setting ``python-floor`` in ``typy.toml`` shall set the program's floor to ``3.15`` or a later CPython version TyPy supports, and any other value shall be refused (STD-04).
     - S
     - 0.7
   * - CLI-13
     - A library build shall carry the release of the version that its module's ``__version__``, or else ``version`` in ``typy.toml``, gives in its file names, as Linux names libraries: ``libNAME.so.X.Y`` with the soname ``libNAME.so.X``, and ``libNAME.X.Y.a``, each with links of the names a linker finds.
     - S
     - 0.10
   * - CLI-14
     - The C linker driver, ``ar`` and ``objcopy`` that build for a target shall be the host's own tools for the host's target and the tools named after the target's GNU triple for another, such as ``aarch64-linux-gnu-gcc``, unless ``typy.toml`` names others for that target.
     - S
     - 0.10
   * - CLI-15
     - ``typy`` shall run on macOS 11 or later on Apple silicon and build executables and libraries for ``aarch64-apple-darwin`` that run on macOS 11 or later.
     - M
     - 0.10
   * - CLI-16
     - A library built for macOS shall be named as macOS names libraries: ``libNAME.X.dylib``, whose install name is that file name and whose compatibility and current versions are its release, with a link ``libNAME.dylib``, and ``libNAME.a``.
     - S
     - 0.10
   * - CLI-17
     - A development build shall compile each module of the standard library TyPy provides once for each release, target and mode, keep it in the user's cache directory, and link it from there in later builds.
     - C
     - 0.11
   * - CLI-18
     - ``typy`` shall run on Windows on x86-64 and build executables and libraries for ``x86_64-pc-windows-msvc`` that run on Windows 10 or later.
     - S
     - 0.12
   * - CLI-19
     - ``typy`` shall build programs for WebAssembly with WASI 0.2, ``wasm32-wasip2``, on each host it runs on.
     - C
     - 0.12
   * - CLI-20
     - ``typy build`` and ``typy run`` shall take ``-O0``, ``-O1``, ``-O2``, ``-O3``, ``-Os`` and ``-Oz``, each selecting LLVM's pipeline of that level, with ``--release`` standing for ``-O2`` and ``--release-small`` for ``-Oz``.
     - S
     - 0.11
   * - CLI-21
     - ``--target-cpu NAME`` shall build for the processor NAME of the target, ``native`` for the build host's, and a build without it shall target the baseline processor of its triple (NFR-11).
     - S
     - 0.11
   * - CLI-22
     - ``--timings`` shall write to standard error the time each stage of the command took.
     - S
     - 0.11
   * - CLI-23
     - ``-v`` shall write to standard error each command ``typy`` runs, such as the C linker driver with its arguments, before it runs it.
     - S
     - 0.11
   * - CLI-24
     - ``--save-temps`` shall keep a build's object files and other intermediate files beside its output.
     - S
     - 0.11
   * - CLI-25
     - ``typy print WHAT`` shall write what ``typy`` would use: ``targets``, ``target-cpus`` of a target, ``host``, ``paths`` of the runtime archives and the cache, ``settings`` of a project and its command line, and ``version``.
     - S
     - 0.11
   * - CLI-26
     - ``--color auto``, ``always`` or ``never`` shall decide whether diagnostics written as text are coloured, ``auto`` colouring them only on a terminal and when ``NO_COLOR`` is not set.
     - S
     - 0.11
   * - CLI-27
     - ``-W CODE``, ``-A CODE`` and ``-D CODE`` shall make the warning CODE a warning, allowed or an error, ``-D warnings`` standing for ``--deny-warnings``, and the last of them for a code shall decide.
     - S
     - 0.11
   * - CLI-28
     - ``typy run -c CODE`` shall build and run CODE as the main module, and ``typy run -m MODULE`` the module MODULE of the project, as CPython's ``-c`` and ``-m`` run them.
     - S
     - 0.11
   * - CLI-29
     - ``--emit`` shall take several stages separated by commas, each written beside the output, and the stages ``llvm-ir-unoptimised``, the IR before the optimisation pipeline, and ``llvm-bc``.
     - S
     - 0.11
   * - CLI-30
     - ``-C KEY=VALUE`` shall set a code generation option, ``-C help`` shall list them, and ``opt-level``, ``target-cpu`` and ``target-feature`` shall be among them; a flag and its key shall be one setting, and two values for it shall be wrong usage.
     - S
     - 0.11
   * - CLI-31
     - ``-C inline-runtime=yes`` shall link the runtime into the program as LLVM bitcode, so the optimiser inlines it, and shall be off by default.
     - C
     - 0.11
   * - CLI-32
     - ``typy NAME ARGS``, for a NAME that is not a command of ``typy``, shall run the program ``typy-NAME`` found on ``PATH`` with ARGS, ``TYPY`` set to the path of the running ``typy``, and report an unknown command with exit status 2 when there is none.
     - S
     - 0.11
   * - CLI-33
     - Every option that changes a build's output shall be part of the key of ``typy run``'s cache.
     - M
     - 0.11
   * - CLI-34
     - ``-g`` shall write DWARF debug information whose lines are the program's Python lines, and ``-C debuginfo=0``, ``1`` or ``2`` its level.
     - S
     - 0.11
   * - CLI-35
     - ``--sanitize address`` shall build the program with the AddressSanitizer runtime, which reports invalid memory use and leaks.
     - C
     - 0.11
   * - CLI-36
     - ``-C remark=PASS`` shall report what the optimisation pass PASS did and did not do, at the program's Python lines.
     - C
     - 0.11
   * - CLI-37
     - ``-C profile-generate=DIR`` and ``-C profile-use=FILE`` shall build with profile-guided optimisation.
     - C
     - 0.11
   * - CLI-38
     - ``typy lsp`` shall serve the Language Server Protocol, giving diagnostics, the type of the name under the cursor, completion and the definition of a name.
     - C
     - 0.11
   * - CLI-39
     - ``--sanitize address`` shall build for macOS on Apple silicon, with the runtime built with AddressSanitizer and without leak detection, which that platform lacks.
     - C
     - 0.11
   * - CLI-40
     - ``https://typy-lang.org/install.sh``, run as ``curl -fsSL https://typy-lang.org/install.sh | sh``, shall install the release archive for the machine, or the version ``TYPY_VERSION`` names, into ``~/.typy/VERSION/`` after checking its SHA-256, and its attestation where ``gh`` is installed; point ``~/.typy/current`` at it; print the line that adds ``~/.typy/current/bin`` to ``PATH``; and refuse a machine no archive runs on with a message that names it, without ``sudo`` and without editing a shell's files.
     - S
     - 1.0
   * - CLI-41
     - https://packages.typy-lang.org shall serve ``install.sh`` (CLI-40), each release archive with its checksum, signature and bill of materials, and signed apt and dnf repositories, and https://typy-lang.org/install.sh shall redirect to its ``install.sh``.
     - S
     - 1.0
   * - CLI-42
     - On Linux, ``typy build`` shall link a program statically against musl by default, so it runs on any Linux of its architecture (ADR-0042).
     - M
     - 0.5
   * - CLI-43
     - A setting shall link a program dynamically against the host's C library instead (ADR-0042).
     - S
     - 0.10
   * - CLI-44
     - ``typy`` shall report a TyPy home it cannot find or that holds no runtime archive for the target, and a linker driver that does not start, each with a code of the ``TY8`` family whose message names the path or the tool and says what to install or to set (ADR-0045).
     - M
     - 0.5
   * - CLI-45
     - ``typy`` shall report an output file it cannot write with ``TY1003``, naming its path and the system's reason, and shall leave a file already at that path as it was.
     - M
     - 0.5

TyPy has no formatter of its own: TyPy source is Python, so a standard Python formatter
applies.

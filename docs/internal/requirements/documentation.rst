4.19 User documentation
=======================

The user documentation is written in reStructuredText under ``docs/``, built with
Sphinx, and describes the release it ships with.

.. list-table::
   :header-rows: 1
   :widths: 11 69 10 10

   * - ID
     - Requirement
     - Priority
     - Release
   * - DOC-01
     - A getting-started page shall show how to install TyPy from a release archive, and how to check, build and run a first program.
     - M
     - 0.6
   * - DOC-02
     - The language and library references shall have one page per area of the specification, listing what the release accepts with the rule ID of each item, and an accepted and a refused example.
     - M
     - 0.6
   * - DOC-03
     - A troubleshooting page shall list each active diagnostic code with its cause and how to change the program.
     - M
     - 0.6
   * - DOC-04
     - Every Python sample in the user documentation shall be checked by the test suite against the current compiler, with the outcome the page states.
     - M
     - 0.6
   * - DOC-05
     - The documentation shall be published at https://typy-lang.org, built in strict mode from the sources of each release, with every page in the site's navigation.
     - M
     - 0.11
   * - DOC-06
     - The documentation shall be served at https://docs.typy-lang.org, https://typy-lang.org shall be the project's landing page that links to the documentation and the packages, and each page address of the documentation at https://typy-lang.org shall redirect to the same page at https://docs.typy-lang.org.
     - S
     - 1.0
   * - DOC-07
     - The library reference shall list each public function, class, method and attribute of the ``builtins`` stub of typeshed's pinned revision with TyPy's status: supported, planned with its requirement and release, or refused with the requirement or open issue that refuses it; and a static check shall fail when the list misses a name of the stub, names one the stub lacks, or gives a release the specification does not.
     - S
     - 0.11

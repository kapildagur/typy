# Tasks of the conformance suite. Run them here, or from the root, which runs the shared
# ones in every crate that defines them.

include ../../make/common.mk

# The suite's library is written by hand, so the tests reach every line, function,
# region and branch, as the lexer's and the resolver's do.
COVERAGE_FLOOR := 100

# The TyPy home of the runtime programs link, and the one of the runtime built with
# leak-check, which counts and reports each program's memory.
MEASURED_HOME := $(TOP)/build/conformance/home
# ONLY names programs, or folders of them, under programs/, separated by commas, to run
# those alone: `make test-int ONLY=expressions/float_division`. The whole suite runs
# when it is empty, as before a release.
SUITE := env TYPY_CONFORMANCE_PYTHON=$(PYTHON) TYPY_CONFORMANCE_ONLY=$(ONLY)

.PHONY: test runtimes test-int record coverage check clean

runtimes: ## Build the runtime into build/home, and with leak-check into build/conformance/home
	@$(MAKE) -s -C ../typy-runtime archive
	@$(MAKE) -s -C ../typy-runtime archive LEAK_CHECK=1 HOME_DIR=$(MEASURED_HOME)

test: dev ## Run the unit tests of the suite's library
	@$(EXEC) cargo test -p typy-conformance --locked --lib

test-int: dev runtimes ## Check every program against CPython and its recorded figures, in every mode
	@$(EXEC) $(SUITE) cargo test -p typy-conformance --locked --tests

record: dev runtimes ## Measure every program and write the figures beside it again
	@$(EXEC) $(SUITE) TYPY_CONFORMANCE_RECORD=1 cargo test -p typy-conformance --locked --test programs

coverage: dev runtimes ## Measure coverage of every test; fail under COVERAGE_FLOOR percent of lines, functions, regions or branches
	@$(FRESH_COVERAGE)
	@$(EXEC) $(SUITE) cargo +$(NIGHTLY) llvm-cov -p typy-conformance --locked --branch --no-report
	@$(EXEC) cargo +$(NIGHTLY) llvm-cov report -p typy-conformance --branch --summary-only \
		--fail-under-lines $(COVERAGE_FLOOR) --fail-under-functions $(COVERAGE_FLOOR) \
		--fail-under-regions $(COVERAGE_FLOOR)
	@$(EXEC) sh -c 'cargo +$(NIGHTLY) llvm-cov report -p typy-conformance --branch --json --summary-only \
		| $(PYTHON) ../../make/check-branch-coverage.py $(COVERAGE_FLOOR)'

check: test ## Run the suite's part of the commit gate

clean: ## Nothing to remove; the crate fetches nothing

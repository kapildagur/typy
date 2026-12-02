# Tasks of the resolver. Run them here, or from the root, which runs the shared ones in
# every crate that defines them.

include ../../make/common.mk

# The resolver is written by hand, so its tests reach every line, function, region and
# branch, as the lexer's do, above the floor of NFR-04 every crate meets.
COVERAGE_FLOOR := 100

# The CPython sources the lexer fetches, which the oracle tests also read.
CPYTHON_SOURCES := ../typy-lexer/.cache/cpython-3.15.2
ORACLE := env TYPY_ORACLE_PYTHON=$(PYTHON) TYPY_ORACLE_CORPUS=$(HERE)/$(CPYTHON_SOURCES)

.PHONY: test test-int coverage check clean

test: dev ## Run the unit and property tests, the error table and the doc tests
	@$(EXEC) cargo test -p typy-resolve --locked --lib --test errors
	@$(EXEC) cargo test -p typy-resolve --locked --doc

test-int: dev ## Run the oracle tests against CPython 3.15, and the depth test, in a release build
	@$(MAKE) -C ../typy-lexer cpython-sources
	@$(EXEC) $(ORACLE) cargo test -p typy-resolve --locked --release --test oracle --test depth

coverage: dev ## Measure coverage of every test; fail under COVERAGE_FLOOR percent of lines, functions, regions or branches
	@$(MAKE) -C ../typy-lexer cpython-sources
	@$(EXEC) $(ORACLE) cargo +$(NIGHTLY) llvm-cov -p typy-resolve --locked --branch --no-report
	@$(EXEC) cargo +$(NIGHTLY) llvm-cov report -p typy-resolve --branch --summary-only \
		--fail-under-lines $(COVERAGE_FLOOR) --fail-under-functions $(COVERAGE_FLOOR) \
		--fail-under-regions $(COVERAGE_FLOOR)
	@$(EXEC) sh -c 'cargo +$(NIGHTLY) llvm-cov report -p typy-resolve --branch --json --summary-only \
		| $(PYTHON) ../../make/check-branch-coverage.py $(COVERAGE_FLOOR)'

check: test ## Run the resolver's part of the commit gate

clean: ## Nothing to remove; the crate fetches nothing

# Tasks of the diagnostics. Run them here, or from the root, which runs the shared ones
# in every crate that defines them.

include ../../make/common.mk

# The codes and their text are written by hand, so the tests reach every line, function,
# region and branch, as the lexer's and the resolver's do.
COVERAGE_FLOOR := 100

.PHONY: test coverage check clean

test: dev ## Run the unit tests, the test of the codes and the doc tests
	@$(EXEC) cargo test -p typy-diagnostics --locked --lib --test codes
	@$(EXEC) cargo test -p typy-diagnostics --locked --doc

coverage: dev ## Measure coverage of every test; fail under COVERAGE_FLOOR percent of lines, functions, regions or branches
	@$(CLEAR_PROFILES)
	@$(EXEC) cargo +$(NIGHTLY) llvm-cov -p typy-diagnostics --locked --branch --no-report
	@$(EXEC) cargo +$(NIGHTLY) llvm-cov report -p typy-diagnostics --branch --summary-only \
		--fail-under-lines $(COVERAGE_FLOOR) --fail-under-functions $(COVERAGE_FLOOR) \
		--fail-under-regions $(COVERAGE_FLOOR)
	@$(EXEC) sh -c 'cargo +$(NIGHTLY) llvm-cov report -p typy-diagnostics --branch --json --summary-only \
		| $(PYTHON) ../../make/check-branch-coverage.py $(COVERAGE_FLOOR)'

check: test ## Run the diagnostics' part of the commit gate

clean: ## Nothing to remove; the crate fetches nothing

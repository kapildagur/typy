# Tasks of the linking of programs. Run them here, or from the root, which runs the
# shared ones in every crate that defines them.

include ../../make/common.mk

# The linking is written by hand, so the tests reach every line, function, region and
# branch, as the lexer's and the resolver's do.
COVERAGE_FLOOR := 100

.PHONY: test runtime coverage check clean

runtime: ## Build the runtime's archive into the TyPy home in build/home, which the tests link with
	@$(MAKE) -s -C ../typy-runtime archive

test: dev runtime ## Run the unit tests, the integration tests and the doc tests
	@$(EXEC) cargo test -p typy-build --locked --lib --tests
	@$(EXEC) cargo test -p typy-build --locked --doc

coverage: dev runtime ## Measure coverage of every test; fail under COVERAGE_FLOOR percent of lines, functions, regions or branches
	@$(CLEAR_PROFILES)
	@$(EXEC) cargo +$(NIGHTLY) llvm-cov -p typy-build --locked --branch --no-report
	@$(EXEC) cargo +$(NIGHTLY) llvm-cov report -p typy-build --branch --summary-only \
		--fail-under-lines $(COVERAGE_FLOOR) --fail-under-functions $(COVERAGE_FLOOR) \
		--fail-under-regions $(COVERAGE_FLOOR)
	@$(EXEC) sh -c 'cargo +$(NIGHTLY) llvm-cov report -p typy-build --branch --json --summary-only \
		| $(PYTHON) ../../make/check-branch-coverage.py $(COVERAGE_FLOOR)'

check: test ## Run the linking's part of the commit gate

clean: ## Nothing to remove; the crate fetches nothing

# Tasks of the code generator. Run them here, or from the root, which runs the shared
# ones in every crate that defines them.

include ../../make/common.mk

# The code generator is written by hand, so the tests reach every line, function,
# region and branch, as the lexer's and the resolver's do.
COVERAGE_FLOOR := 100

.PHONY: test coverage check clean

test: dev ## Run the unit tests and the doc tests
	@$(EXEC) cargo test -p typy-codegen --locked --lib
	@$(EXEC) cargo test -p typy-codegen --locked --doc

coverage: dev ## Measure coverage of every test; fail under COVERAGE_FLOOR percent of lines, functions, regions or branches
	@$(FRESH_COVERAGE)
	@$(EXEC) cargo +$(NIGHTLY) llvm-cov -p typy-codegen --locked --branch --no-report
	@$(EXEC) cargo +$(NIGHTLY) llvm-cov report -p typy-codegen --branch --summary-only \
		--fail-under-lines $(COVERAGE_FLOOR) --fail-under-functions $(COVERAGE_FLOOR) \
		--fail-under-regions $(COVERAGE_FLOOR)
	@$(EXEC) sh -c 'cargo +$(NIGHTLY) llvm-cov report -p typy-codegen --branch --json --summary-only \
		| $(PYTHON) ../../make/check-branch-coverage.py $(COVERAGE_FLOOR)'

check: test ## Run the code generator's part of the commit gate

clean: ## Nothing to remove; the crate fetches nothing

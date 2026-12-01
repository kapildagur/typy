# Tasks of the parser. Run them here, or from the root, which runs the shared ones in
# every crate that defines them.

include ../../make/common.mk

ASDL := grammar/Python.asdl
AST := src/generated/ast.rs

.PHONY: test coverage parser parser-check tables-check check clean

test: dev ## Run the unit tests
	@$(EXEC) cargo test -p typy-parser --locked --lib

coverage: dev ## Measure coverage of every test; fail under COVERAGE_FLOOR percent of lines, functions, regions or branches
	@$(EXEC) cargo +$(NIGHTLY) llvm-cov -p typy-parser --locked --branch --no-report
	@$(EXEC) cargo +$(NIGHTLY) llvm-cov report -p typy-parser --branch --summary-only \
		--fail-under-lines $(COVERAGE_FLOOR) --fail-under-functions $(COVERAGE_FLOOR) \
		--fail-under-regions $(COVERAGE_FLOOR)
	@$(EXEC) sh -c 'cargo +$(NIGHTLY) llvm-cov report -p typy-parser --branch --json --summary-only \
		| $(PYTHON) ../../make/check-branch-coverage.py $(COVERAGE_FLOOR)'

parser: dev ## Write the generated syntax tree from the grammar's ASDL (ADR-0027)
	@$(EXEC) $(PYTHON) scripts/generate-ast.py $(ASDL) $(AST)

parser-check: dev ## Fail when the committed generated code differs from the generators' output
	@$(EXEC) $(PYTHON) scripts/generate-ast.py --check $(ASDL) $(AST)

tables-check: parser-check ## The root's check of generated code, which is parser-check here

check: test parser-check ## Run the parser's part of the commit gate

clean: ## Nothing to remove; the crate fetches nothing

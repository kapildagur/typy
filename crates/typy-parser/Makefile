# Tasks of the parser. Run them here, or from the root, which runs the shared ones in
# every crate that defines them.

include ../../make/common.mk

ASDL := grammar/Python.asdl
AST := src/generated/ast.rs
DUMP := tests/support/dump.rs
GRAMMAR := grammar/python.gram
PARSER := src/generated/parser
# The calculator grammar the engine's tests run.
CALCULATOR := src/engine/tests/calc
# The CPython sources the lexer fetches, which the oracle tests also read.
CPYTHON_SOURCES := ../typy-lexer/.cache/cpython-3.15.2
ORACLE := env TYPY_ORACLE_PYTHON=$(PYTHON) TYPY_ORACLE_CORPUS=$(HERE)/$(CPYTHON_SOURCES)
EXAMPLES := $(basename $(notdir $(wildcard examples/*.rs)))
FUZZ_SECONDS ?= 60

.PHONY: test examples test-int test-slow bench fuzz coverage parser parser-check tables-check check clean

test: dev examples ## Run the unit tests, the error table, the doc tests and the examples
	@$(EXEC) cargo test -p typy-parser --locked --lib --test errors
	@$(EXEC) cargo test -p typy-parser --locked --doc

examples: dev ## Fail when an example's output differs from examples/<name>.out, which the docs show
	@for example in $(EXAMPLES); do \
		$(EXEC) sh -c "cargo run -q --locked --example $$example | diff -u examples/$$example.out -" \
			|| exit 1; \
	done

test-int: dev ## Run the oracle tests against CPython 3.15, but the slow ones; ORACLE_TESTS=committed runs those named so
	@$(MAKE) -C ../typy-lexer cpython-sources
	@$(EXEC) $(ORACLE) cargo test -p typy-parser --locked --release --test oracle $(ORACLE_TESTS)

test-slow: dev ## Run the slow oracle tests: every file and every snippet of CPython's sources
	@$(MAKE) -C ../typy-lexer cpython-sources
	@$(EXEC) $(ORACLE) cargo test -p typy-parser --locked --release --test oracle -- --ignored

bench: dev ## Measure throughput in release mode on CPython's Lib against the budget of NFR-35
	@$(MAKE) -C ../typy-lexer cpython-sources
	@$(EXEC) env TYPY_BENCH_CORPUS=$(HERE)/$(CPYTHON_SOURCES)/Lib cargo bench -p typy-parser --locked --bench throughput

fuzz: dev ## Parse inputs libFuzzer mutates from the oracle cases for FUZZ_SECONDS seconds (NFR-36)
	@$(EXEC) sh -c 'mkdir -p fuzz/corpus && cargo +$(NIGHTLY) fuzz run parse fuzz/corpus \
		tests/oracle/cases -- -max_total_time=$(FUZZ_SECONDS)'

coverage: dev ## Measure coverage of every test; fail under COVERAGE_FLOOR percent of lines, functions, regions or branches
	@$(MAKE) -C ../typy-lexer cpython-sources
	@$(FRESH_COVERAGE)
	@$(EXEC) $(ORACLE) cargo +$(NIGHTLY) llvm-cov -p typy-parser --locked --branch --no-report
	@$(EXEC) cargo +$(NIGHTLY) llvm-cov report -p typy-parser --branch --summary-only \
		--fail-under-lines $(COVERAGE_FLOOR) --fail-under-functions $(COVERAGE_FLOOR) \
		--fail-under-regions $(COVERAGE_FLOOR)
	@$(EXEC) sh -c 'cargo +$(NIGHTLY) llvm-cov report -p typy-parser --branch --json --summary-only \
		| $(PYTHON) ../../make/check-branch-coverage.py $(COVERAGE_FLOOR)'

parser: dev ## Write the generated syntax tree and parsers from the grammars (ADR-0026, ADR-0027)
	@$(EXEC) $(PYTHON) scripts/generate-ast.py $(ASDL) $(AST) $(DUMP)
	@$(EXEC) $(PYTHON) scripts/generate-parser.py $(GRAMMAR) $(PARSER)
	@$(EXEC) $(PYTHON) scripts/generate-parser.py $(CALCULATOR).gram $(CALCULATOR).rs

parser-check: dev ## Fail when the committed generated code differs from the generators' output
	@$(EXEC) $(PYTHON) scripts/generate-ast.py --check $(ASDL) $(AST) $(DUMP)
	@$(EXEC) $(PYTHON) scripts/generate-parser.py --check $(GRAMMAR) $(PARSER)
	@$(EXEC) $(PYTHON) scripts/generate-parser.py --check $(CALCULATOR).gram $(CALCULATOR).rs

tables-check: parser-check ## The root's check of generated code, which is parser-check here

check: test parser-check ## Run the parser's part of the commit gate

clean: ## Nothing to remove; the crate fetches nothing

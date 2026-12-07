# Tasks of the resolver. Run them here, or from the root, which runs the shared ones in
# every crate that defines them.

include ../../make/common.mk

# The resolver is written by hand, so its tests reach every line, function, region and
# branch, as the lexer's do, above the floor of NFR-04 every crate meets.
COVERAGE_FLOOR := 100

# The CPython sources the lexer fetches, which the oracle tests also read.
CPYTHON_SOURCES := ../typy-lexer/.cache/cpython-3.15.2
ORACLE := env TYPY_ORACLE_PYTHON=$(PYTHON) TYPY_ORACLE_CORPUS=$(HERE)/$(CPYTHON_SOURCES)
EXAMPLES := $(basename $(notdir $(wildcard examples/*.rs)))

# How long `make fuzz` runs the fuzz target, in seconds; the nightly gate runs it for 300.
FUZZ_SECONDS ?= 60

.PHONY: test examples test-int bench coverage fuzz check clean

test: dev examples ## Run the unit and property tests, the error table, the doc tests and the examples
	@$(EXEC) cargo test -p typy-resolve --locked --lib --test errors
	@$(EXEC) cargo test -p typy-resolve --locked --doc

examples: dev ## Fail when an example's output differs from examples/<name>.out, which the docs show
	@for example in $(EXAMPLES); do \
		$(EXEC) sh -c "cargo run -q --locked -p typy-resolve --example $$example | diff -u examples/$$example.out -" \
			|| exit 1; \
	done

test-int: dev ## Run the oracle tests against CPython 3.15, and the depth test, in a release build
	@$(MAKE) -C ../typy-lexer cpython-sources
	@$(EXEC) $(ORACLE) cargo test -p typy-resolve --locked --release --test oracle --test depth

bench: dev ## Measure the resolver's throughput in release mode on CPython's Lib against the budget of NFR-40
	@$(MAKE) -C ../typy-lexer cpython-sources
	@$(EXEC) env TYPY_BENCH_CORPUS=$(HERE)/$(CPYTHON_SOURCES)/Lib cargo bench -p typy-resolve --locked --bench throughput

coverage: dev ## Measure coverage of every test; fail under COVERAGE_FLOOR percent of lines, functions, regions or branches
	@$(MAKE) -C ../typy-lexer cpython-sources
	@$(FRESH_COVERAGE)
	@$(EXEC) $(ORACLE) cargo +$(NIGHTLY) llvm-cov -p typy-resolve --locked --branch --no-report
	@$(EXEC) cargo +$(NIGHTLY) llvm-cov report -p typy-resolve --branch --summary-only \
		--fail-under-lines $(COVERAGE_FLOOR) --fail-under-functions $(COVERAGE_FLOOR) \
		--fail-under-regions $(COVERAGE_FLOOR)
	@$(EXEC) sh -c 'cargo +$(NIGHTLY) llvm-cov report -p typy-resolve --branch --json --summary-only \
		| $(PYTHON) ../../make/check-branch-coverage.py $(COVERAGE_FLOOR)'

fuzz: dev ## Resolve inputs libFuzzer mutates from the scope cases and the parser's cases for FUZZ_SECONDS seconds (NFR-39)
	@$(EXEC) sh -c '$(PYTHON) tests/oracle/scope_cases.py fuzz/corpus && cargo +$(NIGHTLY) fuzz run \
		resolve fuzz/corpus ../typy-parser/tests/oracle/cases -- -max_total_time=$(FUZZ_SECONDS)'

check: test ## Run the resolver's part of the commit gate

clean: ## Nothing to remove; the crate fetches nothing

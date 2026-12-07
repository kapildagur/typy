# Tasks of the lexer. Run them here, or from the root, which runs the shared ones in
# every crate.

include ../../make/common.mk

# The lexer's tests reach every line, function, region and branch, and the gate keeps them
# there, above the floor of NFR-04 every crate meets.
COVERAGE_FLOOR := 100

CPYTHON_SOURCES := .cache/cpython-3.15.2
ORACLE := env TYPY_ORACLE_PYTHON=$(PYTHON) TYPY_ORACLE_CORPUS=$(HERE)/$(CPYTHON_SOURCES)
EXAMPLES := $(basename $(notdir $(wildcard examples/*.rs)))

.PHONY: test examples test-int test-slow bench coverage fuzz unicode-tables tables-check name-aliases cpython-sources check clean

test: dev examples ## Run the unit, property and diagnostics tests, the doc tests and the examples
	@$(EXEC) cargo test -p typy-lexer --locked --lib --test properties --test diagnostics
	@$(EXEC) cargo test -p typy-lexer --locked --doc

examples: dev ## Fail when an example's output differs from examples/<name>.out, which the docs show
	@for example in $(EXAMPLES); do \
		$(EXEC) sh -c "cargo run -q --locked --example $$example | diff -u examples/$$example.out -" \
			|| exit 1; \
	done

test-int: dev cpython-sources ## Run the oracle tests against CPython 3.15, but the slow ones
	@$(EXEC) $(ORACLE) cargo test -p typy-lexer --locked --test oracle

test-slow: dev cpython-sources ## Run the slow oracle tests: every file of CPython's sources
	@$(EXEC) $(ORACLE) cargo test -p typy-lexer --locked --release --test oracle -- --ignored

bench: dev ## Measure throughput in release mode against the budget of NFR-01
	@$(EXEC) cargo bench -p typy-lexer --locked --bench throughput

coverage: dev cpython-sources ## Measure coverage of every test; fail under COVERAGE_FLOOR percent of lines, functions, regions or branches
	@$(CLEAR_PROFILES)
	@$(EXEC) $(ORACLE) cargo +$(NIGHTLY) llvm-cov -p typy-lexer --locked --branch --no-report
	@$(EXEC) cargo +$(NIGHTLY) llvm-cov report -p typy-lexer --branch --summary-only \
		--fail-under-lines $(COVERAGE_FLOOR) --fail-under-functions $(COVERAGE_FLOOR) \
		--fail-under-regions $(COVERAGE_FLOOR)
	@$(EXEC) sh -c 'cargo +$(NIGHTLY) llvm-cov report -p typy-lexer --branch --json --summary-only \
		| $(PYTHON) ../../make/check-branch-coverage.py $(COVERAGE_FLOOR)'

FUZZ_SECONDS ?= 60

fuzz: dev ## Lex inputs libFuzzer mutates from the oracle cases for FUZZ_SECONDS seconds (NFR-06)
	@$(EXEC) sh -c 'mkdir -p fuzz/corpus && cargo +$(NIGHTLY) fuzz run lex fuzz/corpus \
		tests/oracle/cases -- -max_total_time=$(FUZZ_SECONDS)'

NAME_ALIASES := .cache/ucd-17.0.0/NameAliases.txt

unicode-tables: dev name-aliases ## Write the Unicode tables from CPython 3.15's data (ADR-0004, ADR-0025)
	@$(EXEC) $(PYTHON) scripts/generate-unicode-tables.py src/names/unicode_tables.rs
	@$(EXEC) $(PYTHON) scripts/generate-character-names.py $(NAME_ALIASES) src/strings/character_names.rs
	@$(EXEC) $(PYTHON) scripts/generate-normalization-tables.py src/names/normalization_tables.rs

tables-check: dev name-aliases ## Fail when a committed Unicode table differs from CPython 3.15's
	@$(EXEC) $(PYTHON) scripts/generate-unicode-tables.py --check src/names/unicode_tables.rs
	@$(EXEC) $(PYTHON) scripts/generate-character-names.py --check $(NAME_ALIASES) src/strings/character_names.rs
	@$(EXEC) $(PYTHON) scripts/generate-normalization-tables.py --check src/names/normalization_tables.rs

name-aliases: ## Fetch Unicode 17.0.0's NameAliases.txt, which the names table reads, once
	@scripts/fetch-name-aliases.sh

cpython-sources: ## Fetch the CPython 3.15.2 sources the oracle tests read, once
	@scripts/fetch-cpython-sources.sh

check: test tables-check ## Run the lexer's part of the commit gate

clean: ## Remove the fetched CPython sources and Unicode data
	rm -rf .cache

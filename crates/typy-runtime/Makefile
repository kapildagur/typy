# Tasks of the runtime. Run them here, or from the root, which runs the shared ones
# in every crate that defines them.

include ../../make/common.mk

comma := ,

# The runtime is written by hand, so the tests reach every line, function, region and
# branch, as the lexer's and the resolver's do.
COVERAGE_FLOOR := 100

# The TyPy home the tests and the driver find the runtime in, and the archive of the
# host's target in it (the back end's design, section 5).
HOME_DIR := $(TOP)/build/home
ARCHIVE := $(HOME_DIR)/lib/typy/x86_64-unknown-linux-musl/libtypy_runtime.a

.PHONY: test archive coverage unicode-tables float-tables pow-tables tables-check check clean

test: dev ## Run the unit tests and the doc tests
	@$(EXEC) cargo test -p typy-runtime --locked --lib
	@$(EXEC) cargo test -p typy-runtime --locked --doc

# One codegen unit, so the code a program links moves only when the runtime's code
# does: with several, an edit anywhere repartitions the crate, changes what is inlined
# and where, and shifts the size of programs that use none of it.
archive: dev ## Build the runtime's static archive into the TyPy home in build/home, with the leak check when LEAK_CHECK=1
	@$(EXEC) cargo rustc -p typy-runtime --lib --release --locked --crate-type staticlib \
		--features archive$(if $(LEAK_CHECK),$(comma)leak-check) -- -C panic=abort -C codegen-units=1
	@$(EXEC) sh -c 'mkdir -p $(dir $(ARCHIVE)) && cp "$${CARGO_TARGET_DIR:-$(TOP)/target}/release/libtypy_runtime.a" $(ARCHIVE)'

coverage: dev ## Measure coverage of every test; fail under COVERAGE_FLOOR percent of lines, functions, regions or branches
	@$(FRESH_COVERAGE)
	@$(EXEC) cargo +$(NIGHTLY) llvm-cov -p typy-runtime --locked --branch --no-report
	@$(EXEC) cargo +$(NIGHTLY) llvm-cov report -p typy-runtime --branch --summary-only \
		--fail-under-lines $(COVERAGE_FLOOR) --fail-under-functions $(COVERAGE_FLOOR) \
		--fail-under-regions $(COVERAGE_FLOOR)
	@$(EXEC) sh -c 'cargo +$(NIGHTLY) llvm-cov report -p typy-runtime --branch --json --summary-only \
		| $(PYTHON) ../../make/check-branch-coverage.py $(COVERAGE_FLOOR)'

unicode-tables: dev ## Write the Unicode tables from CPython 3.15's data (ADR-0052)
	@$(EXEC) $(PYTHON) scripts/generate-unicode-tables.py src/unicode/tables.rs src/str/repr/tests/cpython.rs

float-tables: dev ## Write the tables of a float's shortest digits, and CPython's repr() and float() answers (ADR-0053)
	@$(EXEC) $(PYTHON) scripts/generate-float-tables.py src/float/tables.rs \
		src/str/from_float/tests/cpython.rs src/str/to_float/tests/cpython.rs

pow-tables: dev ## Write the tables of a float's power and CPython's answers in both of glibc's variants (ADR-0055)
	@$(EXEC) $(PYTHON) scripts/generate-pow-tables.py src/float/power/tables.rs \
		src/float/power/tests/cpython.rs

tables-check: dev ## Fail when the committed Unicode, float or power tables differ from CPython 3.15's
	@$(EXEC) $(PYTHON) scripts/generate-unicode-tables.py --check src/unicode/tables.rs \
		src/str/repr/tests/cpython.rs
	@$(EXEC) $(PYTHON) scripts/generate-float-tables.py --check src/float/tables.rs \
		src/str/from_float/tests/cpython.rs src/str/to_float/tests/cpython.rs
	@$(EXEC) $(PYTHON) scripts/generate-pow-tables.py --check src/float/power/tables.rs \
		src/float/power/tests/cpython.rs

check: test ## Run the runtime's part of the commit gate

clean: ## Nothing to remove; the crate fetches nothing

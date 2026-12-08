# Tasks of the typy command. Run them here, or from the root, which runs the
# shared ones in every crate that defines them.

include ../../make/common.mk

# The command is written by hand, so the tests reach every line, function, region and
# branch, as the lexer's and the resolver's do.
COVERAGE_FLOOR := 100

# The TyPy home the tests and `make home` lay out: typy in its bin folder, which makes
# it the home typy finds by itself, and the runtime's archive in lib/typy.
HOME_DIR := $(TOP)/build/home

.PHONY: test runtime home coverage check clean

runtime: ## Build the runtime's archive into the TyPy home in build/home, which the tests link with
	@$(MAKE) -s -C ../typy-runtime archive

home: dev runtime ## Build typy in release mode into build/home/bin, a TyPy home you can run
	@$(EXEC) cargo build -p typy-cli --release --locked
	@$(EXEC) sh -c 'mkdir -p $(HOME_DIR)/bin && cp "$${CARGO_TARGET_DIR:-$(TOP)/target}/release/typy" $(HOME_DIR)/bin/typy'

test: dev runtime ## Run the unit tests and the tests of the command run as a subprocess
	@$(EXEC) cargo test -p typy-cli --locked --bins --tests

coverage: dev runtime ## Measure coverage of every test; fail under COVERAGE_FLOOR percent of lines, functions, regions or branches
	@$(FRESH_COVERAGE)
	@$(EXEC) cargo +$(NIGHTLY) llvm-cov -p typy-cli --locked --branch --no-report
	@$(EXEC) cargo +$(NIGHTLY) llvm-cov report -p typy-cli --branch --summary-only \
		--fail-under-lines $(COVERAGE_FLOOR) --fail-under-functions $(COVERAGE_FLOOR) \
		--fail-under-regions $(COVERAGE_FLOOR)
	@$(EXEC) sh -c 'cargo +$(NIGHTLY) llvm-cov report -p typy-cli --branch --json --summary-only \
		| $(PYTHON) ../../make/check-branch-coverage.py $(COVERAGE_FLOOR)'

check: test ## Run the command's part of the commit gate

clean: ## Nothing to remove; the crate fetches nothing

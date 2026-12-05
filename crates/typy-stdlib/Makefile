# Tasks of the standard library. Run them here, or from the root, which runs the shared
# ones in every crate that defines them.

include ../../make/common.mk

.PHONY: test check clean

test: dev ## Run the test of the stubs and the doc tests
	@$(EXEC) cargo test -p typy-stdlib --locked --test stubs
	@$(EXEC) cargo test -p typy-stdlib --locked --doc

check: test ## Run the standard library's part of the commit gate

clean: ## Nothing to remove; the crate fetches nothing

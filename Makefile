# Workspace tasks. Tasks a crate owns are in its own Makefile; the shared ones below run
# in every crate that has one, with `make -C`.

include make/common.mk

CRATES := $(patsubst %/Makefile,%,$(wildcard crates/*/Makefile))
# Runs a task in each crate whose Makefile defines it.
in_each_crate = for crate in $(CRATES); do \
	if grep -q '^$(1):' $$crate/Makefile; then \
		$(MAKE) --no-print-directory -C $$crate $(1) || exit 1; \
	fi; \
done
DOCS_VENV := $(TOP)/.cache/docs-venv
SPHINX := $(DOCS_VENV)/bin/sphinx-build -W --keep-going -n -q

.PHONY: shell fmt fmt-check lint type build test test-int test-slow test-all bench coverage fuzz tables-check \
	docs-env docs docs-internal docs-lint diagrams diagrams-check ascii-check layout-check check \
	release-check release-notes dist hooks clean

shell: dev ## Open a shell in the dev service
	$(COMPOSE) exec dev bash

# Each crate's fuzz targets, a workspace of their own (NFR-06).
FUZZ_MANIFESTS := $(wildcard crates/*/fuzz/Cargo.toml)

fmt: dev ## Format the Rust code
	@$(EXEC) cargo fmt --all
	@$(EXEC) sh -c 'for manifest in $(FUZZ_MANIFESTS); do cargo fmt --manifest-path $$manifest || exit 1; done'

fmt-check: dev ## Fail when the Rust code is not formatted
	@$(EXEC) cargo fmt --all --check
	@$(EXEC) sh -c 'for manifest in $(FUZZ_MANIFESTS); do cargo fmt --manifest-path $$manifest --check || exit 1; done'

lint: dev ## Run Clippy on every crate and test, with warnings as errors
	@$(EXEC) cargo clippy --workspace --all-targets --locked -- -D warnings

type: dev ## Type check every crate and test
	@$(EXEC) cargo check --workspace --all-targets --locked

build: dev ## Build every crate
	@$(EXEC) cargo build --workspace --locked

test: ## Run the fast tests of every crate
	@$(call in_each_crate,test)

test-int: ## Run the integration tests of every crate, against CPython, but the slow ones
	@$(call in_each_crate,test-int)

test-slow: ## Run the slow tests of every crate, which the nightly gate runs
	@$(call in_each_crate,test-slow)

test-all: test test-int test-slow ## Run every test of every crate

bench: ## Run the benchmarks of every crate against their budgets
	@$(call in_each_crate,bench)

coverage: ## Measure coverage in every crate, failing unless it is complete
	@$(call in_each_crate,coverage)

fuzz: ## Run every crate's fuzz targets on mutated inputs for FUZZ_SECONDS seconds
	@$(call in_each_crate,fuzz)

tables-check: ## Fail when a crate's generated tables differ from their source
	@$(call in_each_crate,tables-check)

docs-env: dev ## Install the pinned documentation tools, once
	@$(EXEC) sh -c 'test -x $(DOCS_VENV)/bin/sphinx-build || \
		(uv venv --quiet --python $(PYTHON) $(DOCS_VENV) && \
		uv pip install --quiet --python $(DOCS_VENV)/bin/python --require-hashes -r docs/requirements.txt)'

docs: docs-env ## Build the published documentation in strict mode into build/docs, with the API reference
	@$(EXEC) cargo doc --workspace --locked --no-deps
	@$(EXEC) $(SPHINX) -b html docs build/docs
	@$(EXEC) sh -c 'rm -rf build/docs/api && cp -r "$${CARGO_TARGET_DIR:-$(TOP)/target}/doc" build/docs/api'

docs-internal: docs-env ## Build the internal engineering documents in strict mode into build/internal
	@$(EXEC) $(SPHINX) -b html docs/internal build/internal

docs-lint: docs-env ## Check every reStructuredText file without building the sites
	@$(EXEC) $(SPHINX) -b dummy docs build/lint/docs
	@$(EXEC) $(SPHINX) -b dummy docs/internal build/lint/internal
	@$(EXEC) sh -c 'for file in *.rst; do $(DOCS_VENV)/bin/python -m docutils --halt=warning \
		"$$file" /dev/null || exit 1; done'
	@$(EXEC) $(PYTHON) make/check-readme-example.py README.rst crates/typy-lexer/examples/quick_start.rs

DIAGRAMS := $(wildcard docs/internal/diagrams/*-*.puml)
PLANTUML := docker run --rm --network none --user $(USER_ID):$(GROUP_ID) -v $(ROOT):/work \
	-w /work $(PLANTUML_IMAGE) -tsvg -nometadata

diagrams: ## Render every PlantUML source to the SVG beside it, with the pinned image
	@$(PLANTUML) $(DIAGRAMS)

diagrams-check: ## Fail when a committed SVG differs from what its source renders
	@rm -rf build/diagrams && mkdir -p build/diagrams
	@$(PLANTUML) -o /work/build/diagrams $(DIAGRAMS)
	@for svg in build/diagrams/*.svg; do \
		cmp -s "$$svg" "docs/internal/diagrams/$$(basename $$svg)" \
			|| { echo "$$(basename $$svg) differs from its source; run make diagrams" >&2; exit 1; }; \
	done

ascii-check: ## Fail on non-ASCII text in documents, scripts and settings
	@! grep -rnP '[^\x00-\x7F]' --include='*.rst' --include='*.py' --include='*.toml' \
		--include='*.yaml' --include='*.yml' --include='*.json' --include='*.sh' --include='*.mk' --include='Makefile' \
		--exclude-dir=.tmp --exclude-dir=.cache --exclude-dir=target --exclude-dir=build \
		--exclude-dir=cases . || (echo "non-ASCII text above" >&2; false)

layout-check: ## Fail when a module or a folder is larger, or a module uses another, than make/layout.toml allows
	@$(EXEC) $(PYTHON) make/check-layout.py make/layout.toml

check: fmt-check lint layout-check docs-lint diagrams-check ascii-check ## Run the gate of a commit
	@$(call in_each_crate,check)

# The release a tag names, such as v0.5.0, which the release workflow gives as TAG.
TAG ?= v$(shell sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
VERSION = $(patsubst v%,%,$(TAG))
DIST_NAME = typy-$(VERSION)-x86_64-unknown-linux-gnu

release-check: dev ## Fail unless TAG, such as v0.5.0, names the workspace's version and CHANGELOG.rst dates its section
	@$(EXEC) $(PYTHON) make/release.py check $(TAG)

release-notes: dev ## Write the changelog's section for TAG as Markdown into build/dist/notes.md
	@$(EXEC) sh -c 'mkdir -p build/dist && $(PYTHON) make/release.py notes $(VERSION) > build/dist/notes.md'

dist: ## Pack the TyPy home for TAG into build/dist, a tarball with its SHA-256, the same bytes from the same build
	@$(MAKE) -s -C crates/typy-cli home LEAK_CHECK=
	@$(EXEC) sh -c 'rm -rf build/dist/$(DIST_NAME) && mkdir -p build/dist \
		&& cp -r build/home build/dist/$(DIST_NAME) \
		&& tar --sort=name --mtime=@0 --owner=0 --group=0 --numeric-owner \
			-C build/dist -cf - $(DIST_NAME) | gzip -n -9 > build/dist/$(DIST_NAME).tar.gz \
		&& cd build/dist && sha256sum $(DIST_NAME).tar.gz > $(DIST_NAME).tar.gz.sha256'

hooks: ## Use the hooks in .githooks for this clone
	git config core.hooksPath .githooks

clean: ## Stop the dev service and remove build outputs and fetched files
	-$(COMPOSE) down
	rm -rf build .cache
	@$(call in_each_crate,clean)

# How every Makefile runs a task: in the dev service of docker/dev/compose.yaml, the
# image this repository defines (ADR-0010), or with HOST=1 on the machine itself, as CI
# does (ADR-0007). The root Makefile and each crate's Makefile include this file; a task
# runs in the directory of the Makefile that names it.

ROOT := $(abspath $(dir $(lastword $(MAKEFILE_LIST)))/..)
COMPOSE := docker compose -f $(ROOT)/docker/dev/compose.yaml

# The tools every place uses. The development image is built with these versions, and
# CI installs them from here.
RUST_IMAGE := rust:1.99.1-slim-trixie@sha256:f6c4a35d21dbb3c89d7a8d056c193e94fc09037f2b58dd858b09c39a47dd02d7
UV_IMAGE := ghcr.io/astral-sh/uv:0.13.7@sha256:96f40d3904aad8d0bd010539001d36c8e2188b981e1334471a90c4a1d93bb490
PLANTUML_IMAGE := plantuml/plantuml:1.2026.8@sha256:d08610df482510844382caa4e016ba2bf7e3231f630f02ee12f250f3416c62b1
NIGHTLY := nightly-2026-11-05
PYTHON_VERSION := 3.15.2
UV_VERSION := 0.13.7
CARGO_LLVM_COV_VERSION := 0.9.1
CARGO_FUZZ_VERSION := 0.13.2
# The major version of LLVM that typy-codegen generates code with (ADR-0011): Debian's,
# the archive the base image comes from.
LLVM_MAJOR := 19

# Runs a fuzz target. cargo-fuzz builds for the target it was itself built for unless
# told otherwise, and CI installs a static musl build of it, where the address sanitizer
# cannot run, so the target is named.
FUZZ = cargo +$(NIGHTLY) fuzz run --target x86_64-unknown-linux-gnu

# The least share of lines, functions, regions and branches each crate's tests cover, in
# percent (NFR-04).
COVERAGE_FLOOR := 95

# Removes what earlier runs left in the coverage build, which every crate shares: their
# profiles, so a crate's coverage counts its own tests alone, never those of a crate
# whose tests run its code; and the workspace's instrumented binaries, so an earlier
# build of a crate never counts as code its tests miss. Dependencies stay built.
FRESH_COVERAGE = $(EXEC) cargo +$(NIGHTLY) llvm-cov clean --workspace

# The image is named after everything it is built from, so a changed pin or Dockerfile
# builds a new one on the next task.
DEV_IMAGE_TAG := $(shell cat $(ROOT)/docker/dev/Dockerfile $(ROOT)/rust-toolchain.toml | \
	sha256sum | cut -c1-8)-$(shell printf '%s' '$(RUST_IMAGE) $(UV_IMAGE) $(NIGHTLY) \
	$(PYTHON_VERSION) $(CARGO_LLVM_COV_VERSION) $(CARGO_FUZZ_VERSION) $(LLVM_MAJOR)' | sha256sum | cut -c1-8)
USER_ID := $(shell id -u)
GROUP_ID := $(shell id -g)
# The CPUs the dev service may use: all but two, never fewer than one, so builds and
# tests that fill every CPU they are given leave the host room to run. Give DEV_CPUS to
# use another number.
DEV_CPUS ?= $(shell n=$$(nproc); echo $$(( n > 2 ? n - 2 : 1 )))

export RUST_IMAGE UV_IMAGE NIGHTLY PYTHON_VERSION CARGO_LLVM_COV_VERSION CARGO_FUZZ_VERSION LLVM_MAJOR \
	DEV_IMAGE_TAG DEV_CPUS \
	USER_ID GROUP_ID

ifeq ($(HOST),1)
TOP := $(ROOT)
HERE := $(CURDIR)
EXEC :=
PYTHON ?= python3.15
else
TOP := /workspaces/typy
HERE := $(patsubst $(ROOT)%,$(TOP)%,$(CURDIR))
EXEC := $(COMPOSE) exec -T -w $(HERE) dev
PYTHON := python3.15
endif

.DEFAULT_GOAL := help

.PHONY: help dev image versions

help: ## List the tasks
	@grep -hE '^[a-z-]+:.*## ' $(MAKEFILE_LIST) | awk -F ':.*## ' '{printf "  %-16s %s\n", $$1, $$2}'

dev: ## Start the dev service, building its image the first time; with HOST=1, nothing
ifneq ($(HOST),1)
	@$(COMPOSE) up -d --no-build dev 2>/dev/null || $(COMPOSE) up -d --build dev
endif

image: ## Build the development image again, also when nothing it is built from changed
	$(COMPOSE) build --pull dev

versions: ## Print the pinned tool versions as NAME=value lines
	@printf 'NIGHTLY=%s\nPYTHON_VERSION=%s\nUV_VERSION=%s\nCARGO_LLVM_COV_VERSION=%s\nCARGO_FUZZ_VERSION=%s\nLLVM_MAJOR=%s\n' \
		$(NIGHTLY) $(PYTHON_VERSION) $(UV_VERSION) $(CARGO_LLVM_COV_VERSION) $(CARGO_FUZZ_VERSION) \
		$(LLVM_MAJOR)

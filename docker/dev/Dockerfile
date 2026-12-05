# syntax=docker/dockerfile:1
# The development image of TyPy: the pinned tools every make task uses, and nothing
# else (ADR-0010). make/common.mk passes every version, so this image, a developer's
# machine and CI run the same tools.

ARG RUST_IMAGE
ARG UV_IMAGE

FROM ${UV_IMAGE} AS uv

FROM ${RUST_IMAGE}

ARG NIGHTLY
ARG PYTHON_VERSION
ARG CARGO_LLVM_COV_VERSION
ARG USER_ID=1000
ARG GROUP_ID=1000

LABEL org.opencontainers.image.title="typy-dev" \
      org.opencontainers.image.description="The tools that build, test and document TyPy" \
      org.opencontainers.image.licenses="MIT OR Apache-2.0"

SHELL ["/bin/bash", "-o", "pipefail", "-c"]

# Developer tools beside the compiler: version control, the task runner and a debugger.
RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        ca-certificates curl gdb git less make openssh-client \
    && rm -rf /var/lib/apt/lists/*

COPY --from=uv /uv /uvx /usr/local/bin/

# The toolchain of rust-toolchain.toml with its components, the nightly that measures
# branch coverage, and cargo-llvm-cov. The registry is emptied, and made writable for
# the cache volume that replaces it.
COPY rust-toolchain.toml /tmp/toolchain/
RUN cd /tmp/toolchain \
    && rustup toolchain install \
    && rustup toolchain install "${NIGHTLY}" --profile minimal --component llvm-tools-preview \
    && cargo install --locked "cargo-llvm-cov@${CARGO_LLVM_COV_VERSION}" \
    && rm -rf /tmp/toolchain "${CARGO_HOME}/registry" "${CARGO_HOME}/git" \
    && mkdir -m 777 "${CARGO_HOME}/registry" "${CARGO_HOME}/git"

# CPython, the oracle of the lexer's tests, as python3.15 on the PATH.
RUN UV_PYTHON_INSTALL_DIR=/opt/python UV_PYTHON_BIN_DIR=/usr/local/bin UV_NO_CACHE=1 \
        uv python install "${PYTHON_VERSION}" \
    && chmod -R a+rX /opt/python

# cargo-fuzz, which runs the fuzz targets with libFuzzer on the nightly. It comes in a
# layer of its own, its version declared here, so a new version rebuilds this layer
# alone and downloads none of the toolchains again. Cargo's registry is a build cache,
# so a rebuild fetches only the crates that changed, and the image keeps none of it.
ARG CARGO_FUZZ_VERSION
RUN --mount=type=cache,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,target=/usr/local/cargo/git,sharing=locked \
    cargo install --locked "cargo-fuzz@${CARGO_FUZZ_VERSION}"

# The C++ compiler libFuzzer is built with, for the fuzz targets. apt keeps its package
# lists and downloads in build caches, so a rebuild fetches only what changed, and the
# image keeps none of them.
RUN --mount=type=cache,target=/var/cache/apt,sharing=locked \
    --mount=type=cache,target=/var/lib/apt/lists,sharing=locked \
    rm -f /etc/apt/apt.conf.d/docker-clean \
    && apt-get update \
    && apt-get install -y --no-install-recommends g++

# LLVM's development libraries, which typy-codegen generates code with through inkwell
# (ADR-0011), from Debian's archive as the base image is, with the compression
# libraries a static link of LLVM needs. A layer of its own, its version declared
# here, so a new LLVM downloads this layer alone.
ARG LLVM_MAJOR
RUN --mount=type=cache,target=/var/cache/apt,sharing=locked \
    --mount=type=cache,target=/var/lib/apt/lists,sharing=locked \
    apt-get update \
    && apt-get install -y --no-install-recommends \
        "llvm-${LLVM_MAJOR}-dev" libzstd-dev zlib1g-dev

# musl and its linker driver, musl-gcc, which link compiled programs statically
# (ADR-0042). A layer of its own, so LLVM's layer above stays cached.
RUN --mount=type=cache,target=/var/cache/apt,sharing=locked \
    --mount=type=cache,target=/var/lib/apt/lists,sharing=locked \
    apt-get update \
    && apt-get install -y --no-install-recommends musl-tools musl-dev

# Polly's static libraries, which Debian's `llvm-config --libs` lists among LLVM's, so
# a static link of LLVM needs them. A layer of its own, so the layers above stay
# cached.
RUN --mount=type=cache,target=/var/cache/apt,sharing=locked \
    --mount=type=cache,target=/var/lib/apt/lists,sharing=locked \
    apt-get update \
    && apt-get install -y --no-install-recommends "libpolly-${LLVM_MAJOR}-dev"

# Valgrind, whose cachegrind counts the instructions each conformance program executes,
# the same on every run. A layer of its own, so the layers above stay cached.
RUN --mount=type=cache,target=/var/cache/apt,sharing=locked \
    --mount=type=cache,target=/var/lib/apt/lists,sharing=locked \
    apt-get update \
    && apt-get install -y --no-install-recommends valgrind

# A user with the developer's ids, so files written to the mounted repository are
# theirs. A group with the id may exist already.
RUN getent group "${GROUP_ID}" > /dev/null || groupadd --gid "${GROUP_ID}" dev \
    && useradd --uid "${USER_ID}" --gid "${GROUP_ID}" --create-home --shell /bin/bash dev \
    && install -d -o "${USER_ID}" -g "${GROUP_ID}" /var/cache/typy/target

USER dev
ENV CARGO_TARGET_DIR=/var/cache/typy/target
WORKDIR /workspaces/typy

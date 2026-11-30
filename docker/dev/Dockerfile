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

# A user with the developer's ids, so files written to the mounted repository are
# theirs. A group with the id may exist already.
RUN getent group "${GROUP_ID}" > /dev/null || groupadd --gid "${GROUP_ID}" dev \
    && useradd --uid "${USER_ID}" --gid "${GROUP_ID}" --create-home --shell /bin/bash dev \
    && install -d -o "${USER_ID}" -g "${GROUP_ID}" /var/cache/typy/target

USER dev
ENV CARGO_TARGET_DIR=/var/cache/typy/target
WORKDIR /workspaces/typy

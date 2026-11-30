#!/usr/bin/env bash
# Fetches the sources of the CPython release the lexer follows, once, into the lexer's
# .cache/cpython-<version>/, for the oracle test over CPython's own tests. The
# archive is checked against the SHA-256 python.org publishes before it is unpacked,
# and only its Lib/ and Tools/ folders are kept: Python source to compare, never run.
set -euo pipefail

version="3.15.2"
sha256="f74e1db0eabd651cd01e4e2a00201bd41866abe74869ab716f9bf33cbbaa0943"
target=".cache/cpython-${version}"

if [ -d "${target}/Lib" ]; then
    exit 0
fi
mkdir -p .cache
archive="$(mktemp --tmpdir=.cache)"
trap 'rm -f "${archive}"' EXIT
curl -fsSL --retry 5 --retry-all-errors -o "${archive}" \
    "https://www.python.org/ftp/python/${version}/Python-${version}.tgz"
echo "${sha256}  ${archive}" | sha256sum --check --strict --quiet
mkdir -p "${target}"
tar -xzf "${archive}" -C "${target}" --strip-components=1 \
    "Python-${version}/Lib" "Python-${version}/Tools"

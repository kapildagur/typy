#!/usr/bin/env bash
# Fetches NameAliases.txt of the Unicode version CPython 3.15 follows, once, into the
# lexer's .cache/ucd-<version>/, for the table of character names (ADR-0025). The file
# is checked against its pinned SHA-256 before it is kept.
set -euo pipefail

version="17.0.0"
sha256="793f6f1e4d15fd90f05ae66460191dc4d75d1fea90136a25f30dd6a4cb950eac"
target=".cache/ucd-${version}/NameAliases.txt"

if [ -f "${target}" ]; then
    exit 0
fi
mkdir -p "$(dirname "${target}")"
download="$(mktemp --tmpdir=.cache)"
trap 'rm -f "${download}"' EXIT
curl -fsSL --retry 5 --retry-all-errors -o "${download}" \
    "https://www.unicode.org/Public/${version}/ucd/NameAliases.txt"
echo "${sha256}  ${download}" | sha256sum --check --strict --quiet
mv "${download}" "${target}"

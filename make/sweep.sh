#!/usr/bin/env bash
# Removes the incremental caches of the build directory that no build has written for
# DAYS days, or every one for 0, and says how much space it freed. The build directory is
# CARGO_TARGET_DIR, the dev container's volume, or ./target on the host.
#
# An incremental cache is incremental/<crate>-<hash>, the compiler's notes on one crate of
# the workspace in one configuration: a profile, a target, or a set of flags such as
# coverage's. Each build of the crate writes a new session into it. A removed cache costs
# one slower build of that crate and never a wrong one, as the compiler makes it again.
# Cargo's other outputs are left alone.
#
# Usage: make/sweep.sh DAYS
set -euo pipefail

days="${1:-}"
if [[ ! "${days}" =~ ^[0-9]+$ ]]; then
    echo "make sweep: SWEEP_DAYS is a whole number of days, not '${days}'" >&2
    exit 2
fi
target="${CARGO_TARGET_DIR:-target}"
if [ ! -d "${target}" ]; then
    echo "make sweep: no build directory at ${target}, nothing to remove"
    exit 0
fi

# Older than DAYS whole days; with 0, every cache.
age=()
if [ "${days}" -gt 0 ]; then
    age=(-mmin "+$((days * 24 * 60))")
fi

before="$(du -sm "${target}" | cut -f1)"
removed=0
while IFS= read -r -d '' cache; do
    rm -rf "${cache}"
    removed=$((removed + 1))
done < <(find "${target}" -type d -path '*/incremental/*' -prune "${age[@]}" -print0)
after="$(du -sm "${target}" | cut -f1)"

caches="caches"
if [ "${removed}" -eq 1 ]; then
    caches="cache"
fi
echo "make sweep: removed ${removed} incremental ${caches} from ${target}," \
    "$((before - after)) MiB; ${after} MiB of build output remain"

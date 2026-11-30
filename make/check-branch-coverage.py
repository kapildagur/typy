"""Fails when the branch coverage in a cargo-llvm-cov JSON summary is under a floor."""

from __future__ import annotations

import json
import sys

__all__ = ["main"]


def main() -> int:
    """Reads the summary on standard input; returns the exit status."""
    floor = float(sys.argv[1])
    branches = json.load(sys.stdin)["data"][0]["totals"]["branches"]
    print(f"branches: {branches['covered']} of {branches['count']}, {branches['percent']:.2f} percent")
    if branches["percent"] < floor:
        print(f"branch coverage is under {floor} percent", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())

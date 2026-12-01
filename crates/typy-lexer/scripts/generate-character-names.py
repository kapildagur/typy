"""Writes the lexer's table of Unicode character names, which `\\N{...}` escapes look up.

Usage: generate-character-names.py [--check] ALIASES OUTPUT

Run it with the CPython the lexer follows: `make unicode-tables` in the lexer's folder
runs it with Python 3.15 in the development container, after fetching ALIASES, the
`NameAliases.txt` of CPython's Unicode version. `--check` compares the table with the
committed file and fails when they differ (ADR-0023, ADR-0025).

The table holds CPython's answers. A character's name is `unicodedata.name`; a name
that Unicode derives from the code point, such as `CJK UNIFIED IDEOGRAPH-4E00`, is a
range and a prefix instead, and a Hangul syllable's name is composed from the short
names of its jamo, as CPython composes it. Every name and alias written is one that
`unicodedata.lookup` gives the character for. Named sequences are left out: a string's
`\\N{...}` cannot name one.
"""

from __future__ import annotations

import argparse
import pathlib
import re
import sys
import unicodedata

__all__ = ["main"]

LAST_CODE_POINT = 0x10FFFF
HANGUL_FIRST = 0xAC00
HANGUL_PREFIX = "HANGUL SYLLABLE "
VOWEL_COUNT = 21
TAIL_COUNT = 28
LEAD_COUNT = 19
DERIVED = re.compile(r"(.*-)([0-9A-F]{4,6})")


def classify() -> tuple[dict[str, int], list[tuple[int, int, str]]]:
    """Returns the names CPython stores, and the ranges of names it derives, by prefix."""
    stored: dict[str, int] = {}
    ranges: list[tuple[int, int, str]] = []
    for code_point in range(LAST_CODE_POINT + 1):
        name = unicodedata.name(chr(code_point), None)
        if name is None or name.startswith(HANGUL_PREFIX):
            continue
        derived = DERIVED.fullmatch(name)
        if derived and int(derived.group(2), 16) == code_point:
            prefix = derived.group(1)
            if ranges and ranges[-1][2] == prefix and ranges[-1][1] == code_point - 1:
                ranges[-1] = (ranges[-1][0], code_point, prefix)
            else:
                ranges.append((code_point, code_point, prefix))
            continue
        stored[name] = code_point
    return stored, ranges


def jamo() -> tuple[list[str], list[str], list[str]]:
    """Returns the short names of the leading consonants, vowels and trailing consonants.

    The first vowel is `A` and the first trailing consonant is empty, so each part is the
    name of a syllable with the other parts at their first value, less those parts.
    """

    def syllable(lead: int, vowel: int, tail: int) -> str:
        code_point = HANGUL_FIRST + (lead * VOWEL_COUNT + vowel) * TAIL_COUNT + tail
        return unicodedata.name(chr(code_point)).removeprefix(HANGUL_PREFIX)

    leads = [syllable(lead, 0, 0).removesuffix("A") for lead in range(LEAD_COUNT)]
    vowels = [syllable(0, vowel, 0).removeprefix(leads[0]) for vowel in range(VOWEL_COUNT)]
    tails = [
        syllable(0, 0, tail).removeprefix(leads[0] + vowels[0]) for tail in range(TAIL_COUNT)
    ]
    for lead in range(LEAD_COUNT):
        for vowel in range(VOWEL_COUNT):
            for tail in range(TAIL_COUNT):
                composed = leads[lead] + vowels[vowel] + tails[tail]
                if composed != syllable(lead, vowel, tail):
                    raise AssertionError(f"jamo do not compose {composed}")
    return leads, vowels, tails


def aliases(path: pathlib.Path) -> dict[str, int]:
    """Returns each alias of `NameAliases.txt`, checked against `unicodedata.lookup`."""
    found: dict[str, int] = {}
    for line in path.read_text(encoding="utf-8").splitlines():
        if not line or line.startswith("#"):
            continue
        code_point, alias, _ = line.split(";")
        value = int(code_point, 16)
        if unicodedata.lookup(alias) != chr(value):
            raise AssertionError(f"CPython does not take the alias {alias}")
        found[alias] = value
    return found


def check(stored: dict[str, int], ranges: list[tuple[int, int, str]]) -> None:
    """Fails unless CPython's lookup gives each stored and derived name its character."""
    for name, code_point in stored.items():
        if unicodedata.lookup(name) != chr(code_point):
            raise AssertionError(f"CPython does not look up {name}")
    for low, high, prefix in ranges:
        for code_point in (low, high):
            if unicodedata.lookup(f"{prefix}{code_point:04X}") != chr(code_point):
                raise AssertionError(f"CPython does not look up {prefix}{code_point:04X}")


def lines(name: str, description: str, entries: dict[str, int]) -> str:
    """Returns a string constant of sorted `NAME;HEX` lines."""
    body = "".join(f"{key};{entries[key]:X}\n" for key in sorted(entries))
    if '"' in body or "\\" in body:
        raise AssertionError("a name holds a character a Rust string must escape")
    return f'/// {description}\npub(super) static {name}: &str = "\\\n{body}";'


def strings(name: str, description: str, entries: list[str]) -> str:
    """Returns a constant array of strings."""
    items = ", ".join(f'"{entry}"' for entry in entries)
    return f"/// {description}\n#[rustfmt::skip]\npub(super) static {name}: [&str; {len(entries)}] = [{items}];"


def render(aliases_path: pathlib.Path) -> str:
    """Returns the whole generated module."""
    stored, ranges = classify()
    check(stored, ranges)
    leads, vowels, tails = jamo()
    version = ".".join(str(part) for part in sys.version_info[:3])
    header = (
        "//! The Unicode character names `\\N{...}` escapes look up (LR 2.5.4, ADR-0025).\n"
        "//!\n"
        f"//! Generated by `scripts/generate-character-names.py` from CPython {version},\n"
        f"//! Unicode {unicodedata.unidata_version}. `make unicode-tables` writes it again.\n"
    )
    derived = "\n".join(
        f'    (0x{low:05X}, 0x{high:05X}, "{prefix}"),' for low, high, prefix in ranges
    )
    parts = [
        lines("NAMES", "Each character's name and code point, sorted by name.", stored),
        lines("ALIASES", "Each alias of `NameAliases.txt` and its code point, sorted.", aliases(aliases_path)),
        "/// The ranges whose names are a prefix and the code point in hexadecimal.\n"
        "#[rustfmt::skip]\n"
        f"pub(super) static DERIVED: &[(u32, u32, &str)] = &[\n{derived}\n];",
        strings("HANGUL_LEADS", "The short names of the leading consonants of Hangul syllables.", leads),
        strings("HANGUL_VOWELS", "The short names of the vowels of Hangul syllables.", vowels),
        strings("HANGUL_TAILS", "The short names of the trailing consonants, the first none.", tails),
    ]
    return header + "\n" + "\n\n".join(parts) + "\n"


def main() -> int:
    """Writes or checks the table; returns the exit status."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--check", action="store_true", help="fail when the file differs")
    parser.add_argument("aliases", type=pathlib.Path)
    parser.add_argument("output", type=pathlib.Path)
    arguments = parser.parse_args()
    text = render(arguments.aliases)
    if arguments.check:
        if arguments.output.read_text(encoding="utf-8") != text:
            print(f"{arguments.output} differs from CPython's names; run make unicode-tables")
            return 1
        return 0
    arguments.output.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())

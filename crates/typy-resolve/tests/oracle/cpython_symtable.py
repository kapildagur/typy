"""Writes CPython's symbol tables of Python sources, as JSON lines, for the resolver's tests.

Usage: cpython_symtable.py [--full] [--check] PATH...
       cpython_symtable.py [--full] [--check] --cases
       cpython_symtable.py --stdin

Each PATH is a file or a directory searched for `*.py` files, in sorted order; `--cases`
takes the sources of `scope_cases.py` instead, and `--stdin` the one source on standard
input. For each source one line holds its `path` (the name of a case, with its `source`)
and either the reason it was skipped, the error `ast.parse` raises (`parse_error`), the
error `symtable.symtable` raises although the source parses (`error`), or the FNV-1a
hash of the dump of its tables (`hash`), with `--full` the `dump` itself. `--check` adds
`disagreements`: each place where the dump's reading of a flag word differs from the
`symtable` module's public predicates, which must be none.

A file is decoded as UTF-8 without its byte-order mark, as the parser's oracle decodes
it; a file that is not UTF-8, holds a NUL or is larger than 16 MiB is skipped.

The dump has one line per table and one per symbol. A table line is its kind (the name of
the `SymbolTableType` member), its quoted name, `@` and its line, `nested` when the table
is nested, and `params(...)` with its parameters in order when it has any. Its symbols
follow, one level deeper and sorted by code point, then its child tables in order, each
one level deeper. A symbol line is its quoted name, its scope (`LOCAL`,
`GLOBAL_EXPLICIT`, `GLOBAL_IMPLICIT`, `FREE` or `CELL`) and its flags joined by `|` in
the order of their bits, or `-` for none. Symbols are sorted because CPython adds the
names a block passes through to a child in the order of a `set`, which changes with the
hash seed. Names are quoted as the parser's oracle quotes them: each character outside
printable ASCII, a quote and a backslash become `\\u{hex}`.

The flag word is read from the `symtable` module's private `_table`, as no public
predicate gives `DEF_GLOBAL`. As CPython's compiler reads a load of `__debug__` as a
constant before it builds its table, and the `symtable` module does not (ADR-0032), the
`USE` of `__debug__` is cleared, and a `__debug__` left with no flag is not dumped.
"""

from __future__ import annotations

import argparse
import ast
import json
import pathlib
import sys
import warnings
from collections.abc import Iterator

import symtable

__all__ = ["dump", "main"]

MAX_SOURCE_LENGTH = 16 * 1024 * 1024
FNV_OFFSET = 0xCBF29CE484222325
FNV_PRIME = 0x100000001B3
ORACLE_ERRORS = (SyntaxError, ValueError, RecursionError, MemoryError)

# The flags in the order of their bits, as pycore_symtable.h defines them.
FLAGS = [
    ("DEF_GLOBAL", symtable.DEF_GLOBAL),
    ("DEF_LOCAL", symtable.DEF_LOCAL),
    ("DEF_PARAM", symtable.DEF_PARAM),
    ("DEF_NONLOCAL", symtable.DEF_NONLOCAL),
    ("USE", symtable.USE),
    ("DEF_FREE_CLASS", symtable.DEF_FREE_CLASS),
    ("DEF_IMPORT", symtable.DEF_IMPORT),
    ("DEF_ANNOT", symtable.DEF_ANNOT),
    ("DEF_COMP_ITER", symtable.DEF_COMP_ITER),
    ("DEF_TYPE_PARAM", symtable.DEF_TYPE_PARAM),
    ("DEF_COMP_CELL", symtable.DEF_COMP_CELL),
]
FLAG_BITS = (1 << symtable.SCOPE_OFF) - 1
SCOPES = {
    symtable.LOCAL: "LOCAL",
    symtable.GLOBAL_EXPLICIT: "GLOBAL_EXPLICIT",
    symtable.GLOBAL_IMPLICIT: "GLOBAL_IMPLICIT",
    symtable.FREE: "FREE",
    symtable.CELL: "CELL",
}


def quoted(text: str) -> str:
    """Returns `text` quoted, each character outside printable ASCII escaped."""
    escaped = "".join(
        character if " " <= character <= "~" and character not in "'\\" else f"\\u{{{ord(character):x}}}"
        for character in text
    )
    return f"'{escaped}'"


def raw_words(table: symtable.SymbolTable) -> dict[str, int]:
    """Returns the table's symbols with their flag words, the scope included, in table order."""
    return table._table.symbols  # noqa: SLF001 - the word is the exact oracle


def compiled_words(table: symtable.SymbolTable) -> dict[str, int]:
    """Returns the flag words as CPython's compiler has them: a load of `__debug__` records
    nothing (ADR-0032)."""
    words = dict(raw_words(table))
    if "__debug__" in words:
        word = words["__debug__"] & ~symtable.USE
        if word & FLAG_BITS:
            words["__debug__"] = word
        else:
            del words["__debug__"]
    return words


def scope_name(word: int) -> str:
    """Returns the name of the scope packed in a flag word."""
    scope = (word >> symtable.SCOPE_OFF) & symtable.SCOPE_MASK
    return SCOPES.get(scope, str(scope))


def flag_names(word: int) -> str:
    """Returns the flags set in a flag word joined by `|`, any unknown bits in hex, or `-`."""
    names = [name for name, value in FLAGS if word & value]
    unknown = word & FLAG_BITS & ~sum(value for _, value in FLAGS)
    if unknown:
        names.append(f"0x{unknown:x}")
    return "|".join(names) or "-"


def dump_table(table: symtable.SymbolTable, depth: int, out: list[str]) -> None:
    """Writes a table, its symbols and its children."""
    words = compiled_words(table)
    line = f"{table.get_type().name} {quoted(table.get_name())} @{table.get_lineno()}"
    if table.is_nested():
        line += " nested"
    raw = raw_words(table)
    parameters = [name for name in raw if raw[name] & symtable.DEF_PARAM]
    if parameters:
        line += " params(" + ",".join(quoted(name) for name in parameters) + ")"
    out.append("  " * depth + line + "\n")
    indent = "  " * (depth + 1)
    for name in sorted(words):
        out.append(f"{indent}{quoted(name)} {scope_name(words[name])} {flag_names(words[name])}\n")
    for child in table.get_children():
        dump_table(child, depth + 1, out)


def dump(top: symtable.SymbolTable) -> str:
    """Returns the dump of a module's tables."""
    out: list[str] = []
    dump_table(top, 0, out)
    return "".join(out)


def disagreements(table: symtable.SymbolTable, out: list[str]) -> None:
    """Writes where the public predicates of the table's symbols, or its parameters, differ
    from the dump's reading of the flag words, for the table and its children."""
    words = raw_words(table)
    module = table.get_name() == "top"
    for name, word in words.items():
        symbol = table.lookup(name)
        scope = (word >> symtable.SCOPE_OFF) & symtable.SCOPE_MASK
        bound = bool(word & symtable.DEF_BOUND)
        expected = {
            "is_referenced": bool(word & symtable.USE),
            "is_parameter": bool(word & symtable.DEF_PARAM),
            "is_type_parameter": bool(word & symtable.DEF_TYPE_PARAM),
            "is_nonlocal": bool(word & symtable.DEF_NONLOCAL),
            "is_annotated": bool(word & symtable.DEF_ANNOT),
            "is_free_class": bool(word & symtable.DEF_FREE_CLASS),
            "is_imported": bool(word & symtable.DEF_IMPORT),
            "is_assigned": bool(word & symtable.DEF_LOCAL),
            "is_comp_iter": bool(word & symtable.DEF_COMP_ITER),
            "is_comp_cell": bool(word & symtable.DEF_COMP_CELL),
            "is_free": scope == symtable.FREE,
            "is_cell": scope == symtable.CELL,
            "is_declared_global": scope == symtable.GLOBAL_EXPLICIT,
            # The module treats any table named `top` as the module's.
            "is_global": scope in (symtable.GLOBAL_IMPLICIT, symtable.GLOBAL_EXPLICIT) or (module and bound),
            "is_local": scope in (symtable.LOCAL, symtable.CELL) or (module and bound),
        }
        for predicate, value in expected.items():
            if getattr(symbol, predicate)() != value:
                out.append(f"{table.get_name()}.{name}: {predicate}")
    parameters = [name for name in words if words[name] & symtable.DEF_PARAM]
    if parameters != list(table._table.varnames):  # noqa: SLF001 - checked, not dumped
        out.append(f"{table.get_name()}: parameters {parameters}")
    for child in table.get_children():
        disagreements(child, out)


def fnv1a(text: str) -> str:
    """Returns the 64-bit FNV-1a hash of the UTF-8 bytes of `text`, in hex."""
    value = FNV_OFFSET
    for byte in text.encode("utf-8", "surrogatepass"):
        value = ((value ^ byte) * FNV_PRIME) & 0xFFFFFFFFFFFFFFFF
    return f"{value:016x}"


def error_fields(error: BaseException) -> list[object]:
    """Returns an error's class, message and place."""
    if isinstance(error, SyntaxError):
        return [type(error).__name__, error.msg, error.lineno, error.offset, error.end_lineno, error.end_offset]
    return [type(error).__name__, str(error), None, None, None, None]


def record(text: str, name: str, full: bool, check: bool) -> dict[str, object]:
    """Returns what CPython gives for one source."""
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        try:
            compile(text, name, "exec", flags=ast.PyCF_ONLY_AST, dont_inherit=True)
        except ORACLE_ERRORS as error:
            return {"parse_error": error_fields(error)}
        try:
            top = symtable.symtable(text, name, "exec")
        except ORACLE_ERRORS as error:
            return {"error": error_fields(error)}
    dumped = dump(top)
    result: dict[str, object] = {"hash": fnv1a(dumped)}
    if full:
        result["dump"] = dumped
    if check:
        found: list[str] = []
        disagreements(top, found)
        result["disagreements"] = found
    return result


def python_files(paths: list[str]) -> Iterator[pathlib.Path]:
    """Returns every file named, and every `*.py` file under each directory named, sorted."""
    for name in paths:
        path = pathlib.Path(name)
        if path.is_dir():
            yield from sorted(path.rglob("*.py"))
        else:
            yield path


def file_record(path: pathlib.Path, full: bool, check: bool) -> dict[str, object]:
    """Returns what CPython gives for one file, or why it is skipped."""
    data = path.read_bytes()
    try:
        text = data.decode("utf-8-sig")
    except UnicodeDecodeError:
        return {"path": str(path), "skipped": "not UTF-8"}
    if len(data) > MAX_SOURCE_LENGTH:
        return {"path": str(path), "skipped": "larger than 16 MiB"}
    if b"\0" in data:
        return {"path": str(path), "skipped": "holds a NUL character"}
    return {"path": str(path), **record(text, str(path), full, check)}


def main() -> int:
    """Writes a line for each source; returns the exit status."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--full", action="store_true")
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--cases", action="store_true")
    parser.add_argument("--stdin", action="store_true")
    parser.add_argument("paths", nargs="*")
    arguments = parser.parse_args()
    sys.setrecursionlimit(100_000)
    if arguments.stdin:
        line = {"path": "<stdin>", **record(sys.stdin.read(), "<stdin>", True, arguments.check)}
        sys.stdout.write(json.dumps(line) + "\n")
        return 0
    if arguments.cases:
        sys.path.insert(0, str(pathlib.Path(__file__).parent))
        from scope_cases import CASES  # noqa: PLC0415 - read only with --cases

        for name, source in CASES.items():
            line = {"path": name, "source": source, **record(source, name, arguments.full, arguments.check)}
            sys.stdout.write(json.dumps(line) + "\n")
        return 0
    for path in python_files(arguments.paths):
        sys.stdout.write(json.dumps(file_record(path, arguments.full, arguments.check)) + "\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())

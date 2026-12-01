"""Writes the parser's syntax tree from CPython's description of its ast module (ADR-0027).

Usage: generate-ast.py [--check] ASDL OUTPUT DUMP

`make parser` in the parser's folder runs it. `--check` compares the files with the
committed ones and fails when they differ. OUTPUT receives the tree, and DUMP the oracle
tests' writer of a tree, which writes it as `tests/oracle/cpython_ast.py` writes
CPython's: a node, then each field in the order of the ASDL.

ASDL types become Rust types as follows. A sum type whose constructors have no fields
is a `Copy` enum. A sum type of one constructor is that constructor's struct. Any other
sum type is an enum whose variants hold one struct each behind an `Arc`, named after the
type and the constructor, as `StmtExpr` for `Expr` of `stmt`, since `stmt` has a
constructor named like the type `expr`. The `Arc` makes a copy of a node one count, as
the parser's memo copies the nodes it keeps. A product type is a struct. A field of a
type of the tree is boxed, an optional field is an `Option`, a sequence a `Vec`, and the
attributes `lineno`, `col_offset`, `end_lineno` and `end_col_offset` are one `span`, which
an enum of spanned nodes returns from its `span` method.

An expression can hold another without bound, as in `a + a + ... + a`, so an expression
node drops its children one at a time (`src/ast/teardown.rs`). `teardown.py` writes the
`Subtrees` of each node that holds expressions, directly or in a product type such as
`keyword`, which moves those children out, and the `Drop` of each such expression node. A statement or a
pattern nests no deeper than the brackets and indentation the lexer allows, and its
expressions drop as expressions do.
"""

from __future__ import annotations

import argparse
import pathlib
import re
import sys
from dataclasses import dataclass

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import teardown  # noqa: E402 - found through the path set above

__all__ = ["main"]

BUILTINS = {
    "identifier": "Identifier",
    "string": "String",
    "int": "i32",
    "constant": "ConstantValue",
}
RUST_KEYWORDS = {"type", "match", "async", "await", "in", "for", "if", "else"}
TOKEN = re.compile(r"\s*(?:(--[^\n]*)|([A-Za-z_][A-Za-z0-9_]*)|(\?\*|[=|(),?*{}]))")


@dataclass(frozen=True)
class Field:
    """A field: its ASDL type, its name, and whether it is optional, a sequence or both."""

    type: str
    name: str
    optional: bool
    sequence: bool


@dataclass(frozen=True)
class Constructor:
    """A constructor of a sum type and its fields."""

    name: str
    fields: tuple[Field, ...]


@dataclass(frozen=True)
class Definition:
    """A type: a product when it has no constructors, and its attributes."""

    name: str
    constructors: tuple[Constructor, ...]
    fields: tuple[Field, ...]
    attributes: tuple[Field, ...]

    @property
    def is_product(self) -> bool:
        """Whether the type is a product, with fields and no constructors."""
        return not self.constructors

    @property
    def is_simple(self) -> bool:
        """Whether the type is a sum whose constructors have no fields and no attributes."""
        return bool(self.constructors) and not self.attributes and all(
            not constructor.fields for constructor in self.constructors
        )


def tokens(text: str) -> list[str]:
    """Returns the tokens of an ASDL text, without its comments."""
    found = []
    position = 0
    while position < len(text):
        match = TOKEN.match(text, position)
        if match is None:
            if text[position:].strip():
                raise ValueError(f"unexpected ASDL text at {position}: {text[position:position + 20]!r}")
            break
        position = match.end()
        word = match.group(2) or match.group(3)
        if word:
            found.append(word)
    return found


class Reader:
    """Reads the definitions of an ASDL module from its tokens."""

    def __init__(self, words: list[str]) -> None:
        self.words = words
        self.index = 0

    def peek(self) -> str | None:
        """Returns the next word, or None past the last."""
        return self.words[self.index] if self.index < len(self.words) else None

    def take(self, expected: str | None = None) -> str:
        """Returns the next word and moves past it; one other than `expected` raises
        `ValueError`."""
        word = self.words[self.index]
        if expected is not None and word != expected:
            raise ValueError(f"expected {expected!r}, found {word!r}")
        self.index += 1
        return word

    def module(self) -> list[Definition]:
        """Reads `module NAME { definitions }`."""
        self.take("module")
        self.take()
        self.take("{")
        definitions = []
        while self.peek() != "}":
            definitions.append(self.definition())
        self.take("}")
        return definitions

    def fields(self) -> tuple[Field, ...]:
        """Reads `(type name, type? name, type* name, ...)`."""
        self.take("(")
        found = []
        while True:
            kind = self.take()
            marker = self.peek()
            optional = marker in {"?", "?*"}
            sequence = marker in {"*", "?*"}
            if marker in {"?", "*", "?*"}:
                self.take()
            found.append(Field(kind, self.take(), optional, sequence))
            if self.take() == ")":
                return tuple(found)

    def attributes(self) -> tuple[Field, ...]:
        """Reads `attributes (fields)`, if they follow."""
        if self.peek() != "attributes":
            return ()
        self.take()
        return self.fields()

    def definition(self) -> Definition:
        """Reads `name = (fields)`, a product, or `name = A(fields) | B | ...`, a sum."""
        name = self.take()
        self.take("=")
        if self.peek() == "(":
            fields = self.fields()
            return Definition(name, (), fields, self.attributes())
        constructors = []
        while True:
            constructor = self.take()
            fields = self.fields() if self.peek() == "(" else ()
            constructors.append(Constructor(constructor, fields))
            if self.peek() != "|":
                break
            self.take()
        return Definition(name, tuple(constructors), (), self.attributes())


def camel(name: str) -> str:
    """Returns an ASDL type name in Rust's case: `type_param` becomes `TypeParam`."""
    return "".join(part[:1].upper() + part[1:] for part in name.split("_"))


class Writer:
    """Writes the Rust types of the definitions."""

    def __init__(self, definitions: list[Definition]) -> None:
        self.definitions = {definition.name: definition for definition in definitions}

    def type_name(self, asdl: str) -> str:
        """Returns the Rust type of an ASDL type: a builtin's, the struct of a sum of one
        constructor, or the type's name in Rust's case."""
        if asdl in BUILTINS:
            return BUILTINS[asdl]
        definition = self.definitions[asdl]
        if len(definition.constructors) == 1:
            return definition.constructors[0].name
        return camel(asdl)

    def field_type(self, field: Field) -> str:
        """Returns the Rust type of a field: a node boxed, in an `Option` or a `Vec` as the
        field is optional or a sequence."""
        name = self.type_name(field.type)
        node = field.type not in BUILTINS and not self.definitions[field.type].is_simple
        if field.sequence:
            return f"Vec<Option<{name}>>" if field.optional else f"Vec<{name}>"
        if node:
            name = f"Box<{name}>"
        return f"Option<{name}>" if field.optional else name

    def structure(self, name: str, description: str, fields: tuple[Field, ...], spanned: bool) -> str:
        """Returns a struct of the fields, with a `span` when the node has a place."""
        lines = [
            f"/// {description}",
            "#[derive(Debug, Clone, PartialEq)]",
            f"pub struct {name} {{",
        ]
        for field in fields:
            field_name = f"r#{field.name}" if field.name in RUST_KEYWORDS else field.name
            lines.append(f"    pub {field_name}: {self.field_type(field)},")
        if spanned:
            lines.append("    pub span: Span,")
        lines.append("}")
        return "\n".join(lines)

    def definition(self, definition: Definition) -> list[str]:
        """Returns the Rust items of an ASDL type, as the module's docstring describes."""
        name = camel(definition.name)
        spanned = bool(definition.attributes)
        if definition.is_product:
            return [self.structure(name, f"`{definition.name}` of CPython's `ast`.", definition.fields, spanned)]
        if definition.is_simple:
            variants = "\n".join(f"    {constructor.name}," for constructor in definition.constructors)
            return [
                f"/// `{definition.name}` of CPython's `ast`.\n"
                "#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]\n"
                f"pub enum {name} {{\n{variants}\n}}"
            ]
        if len(definition.constructors) == 1:
            constructor = definition.constructors[0]
            description = f"`{constructor.name}`, the one `{definition.name}` of CPython's `ast`."
            return [self.structure(constructor.name, description, constructor.fields, spanned)]
        variants = "\n".join(
            f"    {constructor.name}(Arc<{name}{constructor.name}>),"
            for constructor in definition.constructors
        )
        parts = [
            f"/// `{definition.name}` of CPython's `ast`.\n"
            "#[derive(Debug, Clone, PartialEq)]\n"
            f"pub enum {name} {{\n{variants}\n}}"
        ]
        if spanned:
            arms = "\n".join(
                f"            Self::{constructor.name}(node) => node.span,"
                for constructor in definition.constructors
            )
            parts.append(
                f"impl {name} {{\n"
                "    /// Returns the span of the node, from its first token to its last.\n"
                "    #[must_use]\n"
                "    pub fn span(&self) -> Span {\n"
                f"        match self {{\n{arms}\n        }}\n"
                "    }\n"
                "}"
            )
        for constructor in definition.constructors:
            description = f"`{constructor.name}`, a `{definition.name}` of CPython's `ast`."
            parts.append(self.structure(f"{name}{constructor.name}", description, constructor.fields, spanned))
        return parts


def dump_fields(fields: tuple[Field, ...], prefix: str, spanned: bool, name: str) -> list[str]:
    """Returns the statements that write a node and its fields."""
    span = f"Some({prefix}span)" if spanned else "None"
    lines = [f'out.node("{name}", {span});']
    for field in fields:
        rust_name = f"r#{field.name}" if field.name in RUST_KEYWORDS else field.name
        lines.append(f'out.field("{field.name}", &{prefix}{rust_name});')
    return lines


def impl(type_name: str, body: list[str]) -> str:
    """Returns the `Dump` implementation of a type, whose `dump` runs the statements."""
    return (
        f"impl Dump for ast::{type_name} {{\n"
        "    fn dump(&self, out: &mut Dumper<'_>) {\n"
        + "".join(f"        {line}\n" for line in body)
        + "    }\n}"
    )


def render_dump(asdl: pathlib.Path) -> str:
    """Returns the oracle tests' writer of a tree."""
    definitions = Reader(tokens(asdl.read_text(encoding="utf-8"))).module()
    parts = []
    for definition in definitions:
        name = camel(definition.name)
        spanned = bool(definition.attributes)
        if definition.is_product:
            parts.append(impl(name, dump_fields(definition.fields, "self.", spanned, definition.name)))
            continue
        if definition.is_simple:
            arms = [f'ast::{name}::{constructor.name} => "{constructor.name}",' for constructor in definition.constructors]
            parts.append(impl(name, ["out.word(match self {", *(f"    {arm}" for arm in arms), "});"]))
            continue
        if len(definition.constructors) == 1:
            constructor = definition.constructors[0]
            parts.append(impl(constructor.name, dump_fields(constructor.fields, "self.", spanned, constructor.name)))
            continue
        arms = [f"ast::{name}::{constructor.name}(node) => node.dump(out)," for constructor in definition.constructors]
        parts.append(impl(name, ["match self {", *(f"    {arm}" for arm in arms), "}"]))
        for constructor in definition.constructors:
            parts.append(impl(f"{name}{constructor.name}", dump_fields(constructor.fields, "self.", spanned, constructor.name)))
    header = (
        "//! Writes a syntax tree as `tests/oracle/cpython_ast.py` writes CPython's (ADR-0027).\n"
        "//!\n"
        "//! Generated by `scripts/generate-ast.py` from `grammar/Python.asdl`. `make parser`\n"
        "//! writes it again.\n"
        "\n"
        "use typy_parser::ast;\n"
        "\n"
        "use super::{Dump, Dumper};\n"
    )
    return header + "\n" + "\n\n".join(parts) + "\n"


def render(asdl: pathlib.Path) -> str:
    """Returns the whole generated module."""
    definitions = Reader(tokens(asdl.read_text(encoding="utf-8"))).module()
    writer = Writer(definitions)
    header = (
        "//! The nodes of CPython's `ast` module (ADR-0027).\n"
        "//!\n"
        "//! Generated by `scripts/generate-ast.py` from `grammar/Python.asdl`, CPython 3.15.2's.\n"
        "//! `make parser` writes it again.\n"
        "\n"
        "use std::sync::Arc;\n"
        "\n"
        "use typy_lexer::Span;\n"
        "\n"
        "use super::teardown::{\n"
        "    Subtrees, drop_subtrees, take_boxed, take_each, take_each_optional, take_optional,\n"
        "    take_unique,\n"
        "};\n"
        "use super::{ConstantValue, Identifier};\n"
    )
    parts = [part for definition in definitions for part in writer.definition(definition)]
    parts += teardown.render(writer.definitions, writer.type_name, RUST_KEYWORDS)
    return header + "\n" + "\n\n".join(parts) + "\n"


def main() -> int:
    """Writes or checks the tree; returns the exit status."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--check", action="store_true", help="fail when the files differ")
    parser.add_argument("asdl", type=pathlib.Path)
    parser.add_argument("output", type=pathlib.Path)
    parser.add_argument("dump", type=pathlib.Path)
    arguments = parser.parse_args()
    generated = [(arguments.output, render(arguments.asdl)), (arguments.dump, render_dump(arguments.asdl))]
    if arguments.check:
        differing = [path for path, text in generated if not path.exists() or path.read_text(encoding="utf-8") != text]
        for path in differing:
            print(f"{path} differs from {arguments.asdl}; run make parser")
        return 1 if differing else 0
    for path, text in generated:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())

"""Writes the drop of the syntax tree's expressions, one at a time, for `generate-ast.py`.

An expression can hold another without bound, as in `a + a + ... + a`, so each expression
node drops its children itself (`src/ast/teardown.rs`): its `Subtrees` moves out each
child that holds expressions of its own, and its `Drop` runs the loop that drops them. A
product type inside an expression, such as `keyword` or `arguments`, gets `Subtrees` too,
so the expressions it holds are moved out with its node's. `Expr::is_subtree` tells a child
worth moving from a leaf.
"""

from __future__ import annotations

from collections.abc import Callable
from typing import Any

__all__ = ["render"]

# The ASDL type whose nodes nest without bound, and so drop one at a time.
EXPRESSION = "expr"


def render(definitions: dict[str, Any], type_name: Callable[[str], str], keywords: set[str]) -> list[str]:
    """Returns the items that drop expressions one at a time: `Expr::is_subtree`, the
    `Subtrees` of `Expr`, of each expression node with children and of each product type
    inside one, and the `Drop` of each such expression node. `type_name` gives the Rust
    name of an ASDL type, and `keywords` the field names Rust reserves."""
    expression = definitions[EXPRESSION]
    holders = [
        constructor
        for constructor in expression.constructors
        if any(_holds_expressions(definitions, field.type) for field in constructor.fields)
    ]
    leaves = " | ".join(
        f"Self::{constructor.name}(_)"
        for constructor in expression.constructors
        if constructor not in holders
    )
    unique = "".join(
        f"            Self::{constructor.name}(node) => Arc::get_mut(node).is_some(),\n"
        for constructor in holders
    )
    taken = "".join(
        f"            Self::{constructor.name}(node) => take_unique(node, out),\n"
        for constructor in holders
    )
    parts = [
        "impl Expr {\n"
        "    /// Returns whether the expression holds expressions of its own and no other tree\n"
        "    /// shares it, so that its drop would go deeper.\n"
        "    pub(crate) fn is_subtree(&mut self) -> bool {\n"
        "        match self {\n"
        f"{unique}"
        f"            {leaves} => false,\n"
        "        }\n"
        "    }\n"
        "}",
        "impl Subtrees for Expr {\n"
        "    fn take_subtrees(&mut self, out: &mut Vec<Expr>) {\n"
        "        match self {\n"
        f"{taken}"
        f"            {leaves} => {{}}\n"
        "        }\n"
        "    }\n"
        "}",
    ]
    products: list[str] = []
    pending = [field.type for constructor in holders for field in constructor.fields]
    while pending:
        asdl = pending.pop(0)
        definition = definitions.get(asdl)
        if asdl in products or definition is None or not definition.is_product:
            continue
        if _holds_expressions(definitions, asdl):
            products.append(asdl)
            pending.extend(field.type for field in definition.fields)
    for constructor in holders:
        name = f"{type_name(EXPRESSION)}{constructor.name}"
        parts.append(_subtrees(definitions, keywords, name, constructor.fields))
        parts.append(
            f"impl Drop for {name} {{\n"
            "    fn drop(&mut self) {\n"
            "        drop_subtrees(self);\n"
            "    }\n"
            "}"
        )
    for asdl in products:
        parts.append(_subtrees(definitions, keywords, type_name(asdl), definitions[asdl].fields))
    return parts


def _holds_expressions(definitions: dict[str, Any], asdl: str) -> bool:
    """Returns whether a field of an ASDL type holds expressions: an expression, or a
    product type with a field that does."""
    if asdl == EXPRESSION:
        return True
    definition = definitions.get(asdl)
    if definition is None or not definition.is_product:
        return False
    return any(_holds_expressions(definitions, field.type) for field in definition.fields)


def _take_field(definitions: dict[str, Any], keywords: set[str], field: Any) -> str | None:
    """Returns the statement that moves a field's subtrees out, or none for a field that
    holds no expression."""
    name = f"self.r#{field.name}" if field.name in keywords else f"self.{field.name}"
    if field.type == EXPRESSION:
        if field.sequence:
            helper = "take_each_optional" if field.optional else "take_each"
        else:
            helper = "take_optional" if field.optional else "take_boxed"
        return f"{helper}(&mut {name}, out);"
    if not _holds_expressions(definitions, field.type):
        return None
    if field.sequence:
        items = f"{name}.iter_mut().flatten()" if field.optional else f"&mut {name}"
        return f"for item in {items} {{\n            item.take_subtrees(out);\n        }}"
    if field.optional:
        return f"if let Some(item) = &mut {name} {{\n            item.take_subtrees(out);\n        }}"
    return f"{name}.take_subtrees(out);"


def _subtrees(definitions: dict[str, Any], keywords: set[str], name: str, fields: tuple[Any, ...]) -> str:
    """Returns the `Subtrees` of a node whose fields hold expressions."""
    statements = [statement for field in fields if (statement := _take_field(definitions, keywords, field))]
    body = "".join(f"        {statement}\n" for statement in statements)
    return (
        f"impl Subtrees for {name} {{\n"
        "    fn take_subtrees(&mut self, out: &mut Vec<Expr>) {\n"
        f"{body}"
        "    }\n"
        "}"
    )

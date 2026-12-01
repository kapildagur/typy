"""Writes the Rust parser of a grammar's rules."""

from __future__ import annotations

import re

from .analysis import left_recursion, reachable, sections_of
from .grammar import Alternative, Item, Rule

__all__ = ["Writer"]

TERMINALS = {
    "NAME": "name",
    "NUMBER": "number",
    "STRING": "string",
    "NEWLINE": "newline",
    "INDENT": "indent",
    "DEDENT": "dedent",
    "ENDMARKER": "end_marker",
    "TYPE_COMMENT": "type_comment",
    "FSTRING_START": "fstring_start",
    "FSTRING_MIDDLE": "fstring_middle",
    "FSTRING_END": "fstring_end",
    "TSTRING_START": "tstring_start",
    "TSTRING_MIDDLE": "tstring_middle",
    "TSTRING_END": "tstring_end",
}
TOKEN_TYPE = "Token"
UNIT = "()"


class Writer:
    """Writes the Rust methods of the rules."""

    def __init__(self, rules: list[Rule], terminals: dict[str, tuple[str, str]] | None = None) -> None:
        self.terminals = terminals or {}
        self.rules = {rule.name: rule for rule in rules}
        reached = reachable(rules)
        unreached = [rule.name for rule in rules if rule.name not in reached]
        if unreached:
            raise ValueError(f"rules the start rule does not reach: {', '.join(unreached)}")
        self.order = [rule.name for rule in rules]
        self.left_recursive, self.leaders = left_recursion(rules)
        self.helpers: list[str] = []
        self.section_helpers: dict[str, list[str]] = {}
        self.helper_count = 0
        self.memos: list[tuple[str, str]] = []

    # Types --------------------------------------------------------------------

    def rule_type(self, name: str) -> str:
        return self.rules[name].type or UNIT

    def item_type(self, item: Item) -> str | None:
        """Returns the type of an item's value, or None when it has none."""
        if item.type:
            return item.type
        match item.kind:
            case "rule":
                return self.rule_type(item.value)
            case "terminal" if item.value in self.terminals:
                return self.terminals[item.value][0]
            case "literal" | "soft" | "terminal":
                return TOKEN_TYPE
            case "group":
                return self.group_type(item.children)
            case "optional":
                return f"Option<{self.item_type(item.inner) or UNIT}>"
            case "repeat0" | "repeat1" | "gather":
                return f"Vec<{self.item_type(item.inner) or UNIT}>"
            case "forced":
                return self.item_type(item.inner)
        return None

    def group_type(self, alternatives: list[Alternative]) -> str:
        """Returns the type of a group: the value of its one item, the type a named item's
        action returns, or `()`."""
        types = set()
        for alternative in alternatives:
            valued = [item for item in alternative.items if self.item_type(item) is not None]
            if alternative.action is not None:
                named = {item.name: item for item in alternative.items if item.name}
                types.add(self.item_type(named[alternative.action]) if alternative.action in named else UNIT)
            elif len(valued) == 1:
                types.add(self.item_type(valued[0]))
            else:
                types.add(UNIT)
        return types.pop() if len(types) == 1 else UNIT

    # Items --------------------------------------------------------------------

    @staticmethod
    def inlined(item: Item) -> Item:
        """Returns the item a group of one item without an action stands for, as CPython's
        generator reads such a group in place, with no rule and no level of its own."""
        while item.kind == "group" and len(item.children) == 1:
            alternative = item.children[0]
            if len(alternative.items) != 1 or alternative.action is not None:
                break
            item = alternative.items[0]
        return item

    @classmethod
    def always_matches(cls, item: Item) -> bool:
        """Whether an item matches everywhere: an optional or a repetition of zero or more."""
        return cls.inlined(item).kind in {"optional", "repeat0"}

    def call(self, item: Item) -> str:
        """Returns a Rust expression that reads the item: of type `Option<T>`, or `T` for an
        item that always matches."""
        item = self.inlined(item)
        match item.kind:
            case "rule":
                return f"self.rule_{item.value}()"
            case "literal":
                return f'self.literal("{item.value}")'
            case "soft":
                return f'self.soft_keyword("{item.value}")'
            case "terminal" if item.value in self.terminals:
                return f"self.{self.terminals[item.value][1]}()"
            case "terminal" if item.value in TERMINALS:
                return f"self.kind(terminals::{TERMINALS[item.value]})"
            case "terminal":
                raise ValueError(f"unknown terminal {item.value}")
        return f"self.{self.helper(item)}()"

    def attempt(self, item: Item) -> str:
        """Returns a Rust expression of type `Option<T>` that reads the item."""
        call = self.call(item)
        return f"Some({call})" if self.always_matches(item) else call

    def helper(self, item: Item) -> str:
        """Writes a method for a group, an optional, a repetition or a gather. All but an
        optional are a level of depth, as each is a rule of its own in CPython's parser. The
        engine's combinators hold their control flow."""
        self.helper_count += 1
        name = f"helper_{self.helper_count}"
        value = self.item_type(item) or UNIT
        returned = value if self.always_matches(item) else f"Option<{value}>"
        match item.kind:
            case "group":
                body = f"self.nested(|parser| parser.first_of(&[{self.alternatives(name, item.children, value)}]))"
            case "optional":
                body = f"self.optional({self.reader(item.inner)})"
            case "repeat0" | "repeat1":
                body = f"self.nested(|parser| parser.{item.kind}({self.reader(item.inner)}))"
            case _:
                # The elements after the first are read one level deeper, in CPython's loop.
                element = self.reader(item.inner)
                separator = self.reader(item.separator)
                body = f"self.nested(|parser| parser.gather({element}, {separator}))"
        allow = ['    #[allow(clippy::option_option, reason = "an optional item of an optional type")]'] if returned.startswith("Option<Option<") else []
        self.helpers.append("\n".join([*allow, f"    fn {name}(&mut self) -> {returned} {{", f"        {body}", "    }"]))
        return name

    def in_closure(self, item: Item) -> str:
        """Returns the expression that reads the item, of type `Option<T>`, in a closure whose
        parser is `parser`."""
        return self.attempt(item).replace("self.", "parser.")

    def reader(self, item: Item) -> str:
        """Returns what reads the item for a combinator: the method itself where one reads
        it, else a closure."""
        expression = self.in_closure(item)
        method = re.fullmatch(r"parser\.(\w+)\(\)", expression)
        return f"Self::{method.group(1)}" if method else f"|parser| {expression}"

    def alternative_body(self, alternative: Alternative, value: str) -> list[str]:
        """Returns the statements of one alternative's method."""
        if self.lone_invalid(alternative) and value != UNIT and self.item_type(alternative.items[0]) != value:
            # The rule raises where it matches, so its value, of another type, is not used.
            return [f"        let _ = {self.call(alternative.items[0])};", "        None"]
        lines = ["        let start = self.mark();"]
        valued = 0
        for item in alternative.items:
            match item.kind:
                case "and" | "not":
                    combinator = "followed_by" if item.kind == "and" else "not_followed_by"
                    lines.append(f"        self.{combinator}(|parser| {self.in_closure(item.inner)}.is_some())?;")
                case "cut":
                    lines.append("        *cut = true;")
                case "forced":
                    variable = item.name or f"item_{valued}"
                    lines.append(f"        let {variable} = self.forced({self.reader(item.inner)}, \"{item.inner.value}\")?;")
                    valued += 1
                case _:
                    variable = item.name or f"item_{valued}"
                    question = "" if self.always_matches(item) else "?"
                    lines.append(f"        let {variable} = {self.call(item)}{question};")
                    valued += 1
        lines.append("        let _ = start;")
        if alternative.action is not None:
            action = alternative.action
            lines.append(f"        let value = {{ {action} }};" if ";" in action else f"        let value = {action};")
            lines.append("        Some(value)")
            return lines
        values = [item for item in alternative.items if item.kind not in {"and", "not", "cut"}]
        if value == UNIT:
            lines.append("        Some(())")
        elif len(values) == 1 and self.item_type(values[0]) == value:
            lines.append(f"        Some({values[0].name or 'item_0'})")
        elif any(item.kind == "rule" and item.value.startswith("invalid_") for item in values):
            lines.append("        None")
        else:
            raise ValueError(f"an alternative of {value} without an action has no value: {alternative}")
        return lines

    def alternatives(self, name: str, alternatives: list[Alternative], value: str) -> str:
        """Writes one method for each alternative and returns their names, in order, for the
        engine's `first_of`, which tries them as CPython's parser does."""
        methods = []
        for index, alternative in enumerate(alternatives, 1):
            method = f"{name}_alternative_{index}"
            has_cut = any(item.kind == "cut" for item in alternative.items)
            signature = f"fn {method}(&mut self, {'cut' if has_cut else '_cut'}: &mut bool) -> Option<{value}>"
            body = self.alternative_body(alternative, value)
            if self.lone_invalid(alternative):
                body = ["        self.second_pass()?;", *body]
            allowed = "unused_variables, clippy::let_unit_value"
            if value.startswith("Option<"):
                allowed += ", clippy::option_option"
            self.helpers.append("\n".join([f"    #[allow({allowed}, reason = \"an alternative binds every item an action may read, of the grammar's types\")]", f"    {signature} {{", *body, "    }"]))
            methods.append(f"Self::{method}")
        return ", ".join(methods)

    @staticmethod
    def lone_invalid(alternative: Alternative) -> bool:
        """Whether the alternative is one unnamed `invalid_` rule, which CPython's parser
        tries in its second pass only."""
        items = alternative.items
        return (
            len(items) == 1
            and items[0].name is None
            and items[0].kind == "rule"
            and items[0].value.startswith("invalid_")
        )

    # Rules --------------------------------------------------------------------

    def rule(self, rule: Rule) -> str:
        value = rule.type or UNIT
        recursive = rule.name in self.leaders
        memo = rule.memo and rule.name not in self.left_recursive
        without_invalid = rule.name.endswith("_without_invalid")
        if without_invalid and (memo or recursive):
            raise ValueError(f"{rule.name} turns off the invalid rules and cannot be memoized")
        alternatives = self.alternatives(f"rule_{rule.name}_body", rule.alternatives, value)
        body = f"Self::rule_{rule.name}_body"
        if recursive or memo:
            self.memos.append((rule.name, value))
            combinator = "grow" if recursive else "memoized"
            call = f"self.nested(|parser| parser.{combinator}(|memo| &mut memo.{rule.name}, {body}))"
        elif without_invalid:
            call = f"self.nested(|parser| parser.without_invalid({body}))"
        else:
            call = f"self.nested({body})"
        lines = [
            f"    /// `{rule.name}` of the grammar.",
            f"    pub(crate) fn rule_{rule.name}(&mut self) -> Option<{value}> {{",
            f"        {call}",
            "    }",
            "",
            f"    fn rule_{rule.name}_body(&mut self) -> Option<{value}> {{",
            f"        self.first_of(&[{alternatives}])",
            "    }",
        ]
        return "\n".join(lines)

    def module(self, header: str, imports: str, sections: list[tuple[int, str]]) -> dict[str, str]:
        """Returns the generated files by name: one module, `""`, for a grammar without
        sections, else `mod.rs` with the memo and one file for each section's rules."""
        rules: dict[str, list[str]] = {}
        section_of = sections_of([self.rules[name] for name in self.order], sections)
        for name in self.order:
            section = section_of[name]
            self.helpers = self.section_helpers.setdefault(section, [])
            rules.setdefault(section, []).append(self.rule(self.rules[name]))
        memo_fields = "\n".join(f"    pub(crate) {name}: MarkMap<(Option<{value}>, Mark)>," for name, value in self.memos)
        memo = [
            "/// The results the memoized and left-recursive rules keep, by position.",
            "#[derive(Debug, Default)]",
            f"pub(crate) struct Memo {{\n{memo_fields}\n}}",
        ]
        def methods(section: str) -> list[str]:
            return ["impl Parser<'_, Memo> {", "\n\n".join(rules[section] + self.section_helpers[section]), "}"]
        if not sections:
            return {"": "\n".join([header, "", imports, "", *memo, "", *methods("")]) + "\n"}
        # The `invalid_` rules of each section go in the folder `invalid/`.
        domains = [section for section in rules if not section.startswith("invalid_")]
        errors = [section.removeprefix("invalid_") for section in rules if section.startswith("invalid_")]
        allow = header.splitlines()[-1]
        modules = "\n".join(f"mod {section};" for section in [*domains, *(["invalid"] if errors else [])])
        files = {"mod.rs": "\n".join([header, "", modules, "", imports, "", *memo]) + "\n"}
        for section in domains:
            title = section.replace("_", " ")
            lead = f"//! The rules of the {title} of the grammar, generated by `scripts/generate-parser.py`."
            files[f"{section}.rs"] = "\n".join([lead, "", allow, "", imports, "use super::Memo;", "", *methods(section)]) + "\n"
        if errors:
            lead = "//! The `invalid_` rules, which raise CPython's errors, by the section that calls each first."
            files["invalid/mod.rs"] = "\n".join([lead, "", *(f"mod {section};" for section in errors)]) + "\n"
        for section in errors:
            title = section.replace("_", " ")
            lead = f"//! The `invalid_` rules the {title} of the grammar call, generated by `scripts/generate-parser.py`."
            use = "use super::super::Memo;"
            files[f"invalid/{section}.rs"] = "\n".join([lead, "", allow, "", imports, use, "", *methods(f"invalid_{section}")]) + "\n"
        return files

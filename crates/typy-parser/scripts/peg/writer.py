"""Writes the Rust methods of a grammar's rules, one for each rule, alternative, group,
optional, repetition and gather, as pegen writes a C function for each.

A rule's method hands its alternatives' methods, in order, to the engine's `first_of`, and
a group, a repetition and a gather call the engine's combinators, so the control flow is the
engine's and each alternative a straight line. Where pegen's choices decide which source is
accepted or which error it gets, the methods make the same ones:

- Left recursion: a leader of `analysis.left_recursion` grows a seed through the engine's
  `grow`; the other rules of its cycles are not memoized.
- Depth: each rule, group, repetition and gather is one level, a leader two, and an optional
  or a lookahead none, as each is or is not a C function of its own.
- Inlined groups: a group of one item without an action is read in place, with no method
  and no level of its own.
- The second pass: an alternative of one item whose text in pegen's notation starts with
  `invalid_`, the rule with or without a name, or an optional one, runs in the second pass
  only. A rule whose name ends with `without_invalid` turns those alternatives off beneath
  it. pegen also runs the loop of a repetition of an `invalid_` rule in the second pass
  only; the grammar has no such repetition, and one is refused.
- Names: a name bound twice in one alternative binds the later item to `name_1`, and so on,
  so the action reads the first, as pegen's variables do.
- Commitment: once the items of an alternative with an action match, a C rule returns what
  the action gives and tries no later alternative, even where the action gives no value and
  raises nothing, as `invalid_expression` does for `print x`. The alternative sets the
  rule's cut before its action, so the engine tries no later one either.

An alternative without an action gives its one item's value. One whose items have no value
of the rule's type fails once they match: the grammar has such alternatives only where an
`invalid_` rule they call raises, and in `function_def_raw`, where C gives the definition
that `invalid_def_raw` reads a placeholder and the next alternative here reads it again.
"""

from __future__ import annotations

import re
from dataclasses import dataclass

from .analysis import left_recursion, reachable
from .grammar import Alternative, Item, Rule

__all__ = ["Methods", "Writer"]

# The engine's predicate of each terminal read by its kind, in `crate::engine::terminals`.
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
# The suffix of a rule beneath which the `invalid_` alternatives are off, as pegen tests it.
WITHOUT_INVALID = "without_invalid"


@dataclass
class Methods:
    """The methods written for one rule: its own two, and those of its alternatives and of
    the groups, optionals, repetitions and gathers in them, in the order they were written."""

    rule: str
    helpers: list[str]


class Writer:
    """Writes the methods of each rule of a grammar, whose first rule is its start rule."""

    def __init__(self, rules: list[Rule], terminals: dict[str, tuple[str, str]] | None = None) -> None:
        """Takes the rules and the terminals read by a method of their own, by name, with the
        type of their value and the method; raises `ValueError` for a grammar the methods
        cannot follow pegen in."""
        self.terminals = terminals or {}
        self.rules = {rule.name: rule for rule in rules}
        reached = reachable(rules)
        unreached = [rule.name for rule in rules if rule.name not in reached]
        if unreached:
            raise ValueError(f"rules the start rule does not reach: {', '.join(unreached)}")
        self.left_recursive, self.leaders = left_recursion(rules)
        for rule in rules:
            self.check(rule)
        # The memo keeps the results of the leaders and of the memoized rules outside cycles.
        self.memos = [
            (rule.name, rule.type or UNIT)
            for rule in rules
            if rule.name in self.leaders or (rule.memo and rule.name not in self.left_recursive)
        ]
        self.helper_count = 0
        self.helpers: list[str] = []

    def check(self, rule: Rule) -> None:
        """Raises `ValueError` for a rule pegen would write in a way the engine does not."""
        if rule.name.endswith(WITHOUT_INVALID) and (rule.memo or rule.name in self.leaders):
            raise ValueError(f"{rule.name} turns off the invalid rules and cannot be memoized")
        alternatives = rule.alternatives
        if len(alternatives) == 1 and len(alternatives[0].items) == 1 and alternatives[0].items[0].kind == "group":
            # pegen reads such a rule as the group's alternatives, with no level for the group.
            raise ValueError(f"{rule.name} is one group; write its alternatives as the rule's")
        pending = [item for alternative in alternatives for item in alternative.items]
        while pending:
            item = pending.pop()
            inner = item.inner
            if item.kind in {"repeat0", "repeat1"} and inner is not None and inner.kind == "rule" and inner.value.startswith("invalid_"):
                # pegen's loop of such an item runs in the second pass only.
                raise ValueError(f"{rule.name} repeats {inner.value}, which pegen reads in the second pass only")
            pending += [child for alternative in item.children for child in alternative.items]
            pending += [child for child in (inner, item.separator) if child is not None]

    # Types --------------------------------------------------------------------

    def rule_type(self, name: str) -> str:
        """Returns the type of a rule's value, `()` for a rule without one."""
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
        """Returns the item a group of one item without an action stands for, as pegen reads
        such a group in place, with no rule and no level of its own."""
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
        """Writes a method for a group, an optional, a repetition or a gather, and returns its
        name. All but an optional are a level of depth, as each is a C function of pegen's.
        The engine's combinators hold their control flow."""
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
            case "gather":
                # The elements after the first are read one level deeper, in pegen's loop.
                element = self.reader(item.inner)
                separator = self.reader(item.separator)
                body = f"self.nested(|parser| parser.gather({element}, {separator}))"
            case _:
                raise ValueError(f"no method reads a {item.kind} item")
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

    @staticmethod
    def forced_operator(item: Item) -> str:
        """Returns the operator a forced item `&&'x'` reads. pegen forces an operator alone,
        or a group, which raises `expected (...)` where the engine's `forced` raises
        `expected 'x'`, so another item raises `ValueError`."""
        inner = item.inner
        if inner is None or inner.kind != "literal" or inner.value.isidentifier():
            raise ValueError("a forced item must be an operator, such as &&':'")
        return inner.value

    # Alternatives -------------------------------------------------------------

    def alternative_body(self, alternative: Alternative, value: str) -> list[str]:
        """Returns the statements of one alternative's method."""
        if self.lone_invalid(alternative) and alternative.action is None and value != UNIT and self.item_type(alternative.items[0]) != value:
            # The rule raises where it matches, so its value, of another type, is not used.
            return [f"        let _ = {self.call(alternative.items[0])};", "        None"]
        lines = ["        let start = self.mark();"]
        bound: list[str] = []
        variables: list[str] = []
        for item in alternative.items:
            match item.kind:
                case "and" | "not":
                    combinator = "followed_by" if item.kind == "and" else "not_followed_by"
                    lines.append(f"        self.{combinator}(|parser| {self.in_closure(item.inner)}.is_some())?;")
                    continue
                case "cut":
                    lines.append("        *cut = true;")
                    continue
            variable = self.bind(item.name or f"item_{len(variables)}", bound)
            variables.append(variable)
            if item.kind == "forced":
                lines.append(f"        let {variable} = self.forced({self.reader(item.inner)}, \"{self.forced_operator(item)}\")?;")
            else:
                question = "" if self.always_matches(item) else "?"
                lines.append(f"        let {variable} = {self.call(item)}{question};")
        lines.append("        let _ = start;")
        if alternative.action is not None:
            action = alternative.action
            lines.append("        *cut = true;")
            lines.append(f"        let value = {{ {action} }};" if ";" in action else f"        let value = {action};")
            lines.append("        Some(value)")
            return lines
        values = [item for item in alternative.items if item.kind not in {"and", "not", "cut"}]
        if value == UNIT:
            lines.append("        Some(())")
        elif len(values) == 1 and self.item_type(values[0]) == value:
            lines.append(f"        Some({variables[0]})")
        elif any(item.kind == "rule" and item.value.startswith("invalid_") for item in values):
            lines.append("        None")
        else:
            raise ValueError(f"an alternative of {value} without an action has no value: {alternative}")
        return lines

    @staticmethod
    def bind(name: str, bound: list[str]) -> str:
        """Returns the variable an item binds: its name, or `name_1`, `name_2` and so on once
        the name is bound, as pegen's `dedupe` gives them."""
        variable, counter = name, 0
        while variable in bound:
            counter += 1
            variable = f"{name}_{counter}"
        bound.append(variable)
        return variable

    def alternatives(self, name: str, alternatives: list[Alternative], value: str) -> str:
        """Writes one method for each alternative and returns their names, in order, for the
        engine's `first_of`, which tries them as pegen's rule does."""
        methods = []
        for index, alternative in enumerate(alternatives, 1):
            method = f"{name}_alternative_{index}"
            sets_cut = alternative.action is not None or any(item.kind == "cut" for item in alternative.items)
            signature = f"fn {method}(&mut self, {'cut' if sets_cut else '_cut'}: &mut bool) -> Option<{value}>"
            body = self.alternative_body(alternative, value)
            if self.lone_invalid(alternative):
                body = ["        self.second_pass()?;", *body]
            allowed = "unused_variables, clippy::let_unit_value"
            if value.startswith("Option<"):
                allowed += ", clippy::option_option"
            self.helpers.append("\n".join([f"    #[allow({allowed}, reason = \"an alternative binds every item an action may read, of the grammar's types\")]", f"    {signature} {{", *body, "    }"]))
            methods.append(f"Self::{method}")
        return ", ".join(methods)

    @classmethod
    def lone_invalid(cls, alternative: Alternative) -> bool:
        """Whether the alternative runs in the second pass only: pegen gates an alternative of
        one item whose text, without its name, starts with `invalid_`, which is an `invalid_`
        rule or an optional one."""
        if len(alternative.items) != 1:
            return False
        item = alternative.items[0]
        if item.kind == "optional":
            item = cls.inlined(item.inner)
        return item.kind == "rule" and item.value.startswith("invalid_")

    # Rules --------------------------------------------------------------------

    def rule(self, rule: Rule) -> Methods:
        """Returns the methods of a rule: `rule_NAME`, which enters it one level deeper, and
        `rule_NAME_body`, which tries its alternatives, then those it calls."""
        self.helpers = []
        value = rule.type or UNIT
        body = f"Self::rule_{rule.name}_body"
        if rule.name in self.leaders:
            call = f"self.nested(|parser| parser.grow(|memo| &mut memo.{rule.name}, {body}))"
        elif rule.memo and rule.name not in self.left_recursive:
            call = f"self.nested(|parser| parser.memoized(|memo| &mut memo.{rule.name}, {body}))"
        elif rule.name.endswith(WITHOUT_INVALID):
            call = f"self.nested(|parser| parser.without_invalid({body}))"
        else:
            call = f"self.nested({body})"
        alternatives = self.alternatives(f"rule_{rule.name}_body", rule.alternatives, value)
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
        return Methods("\n".join(lines), self.helpers)

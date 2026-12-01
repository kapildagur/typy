"""Reads a grammar in CPython's pegen notation (PEP 617) into its directives and rules."""

from __future__ import annotations

import re
from dataclasses import dataclass, field

__all__ = ["Alternative", "Item", "Reader", "Rule", "sections"]

# A section of a grammar: a title in capitals underlined with `=`, as CPython's grammar
# marks `# EXPRESSIONS`, or a line `# ==== START OF INVALID RULES ====`.
SECTION = re.compile(r"^# ([A-Z][A-Z &]*[A-Z])\n# [=-]+$|^# =+ START OF (?:THE )?([A-Z][A-Z ]*[A-Z]) =+$", re.MULTILINE)


def sections(text: str) -> list[tuple[int, str]]:
    """Returns where each section of a grammar starts and its name in snake case, as
    `compound_statements`, in order."""
    found = []
    for match in SECTION.finditer(text):
        title = match.group(1) or match.group(2)
        name = "_".join(word.lower() for word in title.replace("&", " ").split())
        found.append((match.start(), name))
    return found


@dataclass(eq=False)
class Item:
    """One item of an alternative, compared by identity, as each occurrence is its own.

    `kind` says what it reads, and which other fields it uses:

    - `rule`, `terminal`, `literal`, `soft`: a rule, a terminal such as `NAME`, a keyword or
      operator such as `'if'`, or a soft keyword such as `"match"`, named by `value`;
    - `group`: one of the `children` alternatives;
    - `optional`, `repeat0`, `repeat1`: `inner` at most once, any number of times, or once
      or more;
    - `gather`: `inner` once or more, with `separator` between;
    - `and`, `not`: a lookahead, which reads nothing, for `inner` or its absence;
    - `forced`: `inner`, which must match;
    - `cut`: no later alternative is tried once the items before it matched.

    `name` binds its value for the action, and `type` gives that value's type.
    """

    kind: str
    value: str = ""
    children: list[Alternative] = field(default_factory=list)
    inner: Item | None = None
    separator: Item | None = None
    name: str | None = None
    type: str | None = None


@dataclass(eq=False)
class Alternative:
    """The items of one alternative and its action, the Rust that gives its value."""

    items: list[Item]
    action: str | None


@dataclass(eq=False)
class Rule:
    """A rule: its name, the type of its value, whether it is memoized, its alternatives in
    order, and where it starts in the grammar's text."""

    name: str
    type: str | None
    memo: bool
    alternatives: list[Alternative]
    position: int = 0


TOKEN = re.compile(
    r"""
    (?P<space>[ \t\r\n]+)
  | (?P<comment>\#[^\n]*)
  | (?P<triple>'''.*?''')
  | (?P<string>'(?:[^'\\]|\\.)*'|"(?:[^"\\]|\\.)*")
  | (?P<name>[A-Za-z_][A-Za-z0-9_]*)
  | (?P<op>&&|[:|()\[\]?*+.&!~=@{])
    """,
    re.VERBOSE | re.DOTALL,
)


def balanced(text: str, start: int, opening: str, closing: str) -> int:
    """Returns the offset after the bracket that closes the one at `start`. A quote starts a
    string literal, whose brackets do not count, so an action holds no lifetime."""
    depth = 0
    position = start
    while position < len(text):
        character = text[position]
        if character in "\"'":
            position += 1
            while text[position] != character:
                position += 2 if text[position] == "\\" else 1
        elif character == opening:
            depth += 1
        elif character == closing:
            depth -= 1
            if depth == 0:
                return position + 1
        position += 1
    raise ValueError(f"unclosed {opening} at {start}")


def tokens(text: str) -> list[tuple[str, str, int]]:
    """Returns the grammar's tokens as kind, text and offset; a `{...}` is an action and a
    `[...]` right after a name is its type."""
    found: list[tuple[str, str, int]] = []
    position = 0
    while position < len(text):
        if text[position] == "{":
            end = balanced(text, position, "{", "}")
            found.append(("action", text[position + 1 : end - 1].strip(), position))
            position = end
            continue
        if text[position] == "[" and found and found[-1][0] == "name" and found[-1][2] + len(found[-1][1]) == position:
            end = balanced(text, position, "[", "]")
            found.append(("type", text[position + 1 : end - 1].strip(), position))
            position = end
            continue
        match = TOKEN.match(text, position)
        if match is None:
            raise ValueError(f"unexpected grammar text at {position}: {text[position:position + 30]!r}")
        position = match.end()
        kind = match.lastgroup
        if kind in {"space", "comment"}:
            continue
        found.append((kind or "", match.group(), match.start()))
    return found


class Reader:
    """Reads the directives and rules of a grammar from its tokens, by recursive descent over
    pegen's notation."""

    def __init__(self, text: str) -> None:
        self.text = text
        self.tokens = tokens(text)
        self.index = 0

    def peek(self, ahead: int = 0) -> tuple[str, str, int] | None:
        """Returns the token `ahead` tokens on, or None past the last."""
        index = self.index + ahead
        return self.tokens[index] if index < len(self.tokens) else None

    def take(self, kind: str | None = None, value: str | None = None) -> tuple[str, str, int]:
        """Returns the next token and moves past it; one not of `kind` or `value` raises
        `ValueError`."""
        token = self.tokens[self.index]
        if (kind is not None and token[0] != kind) or (value is not None and token[1] != value):
            raise ValueError(f"expected {value or kind} at {token[2]}, found {token[1]!r}")
        self.index += 1
        return token

    def at_rule_start(self) -> bool:
        """Whether a rule starts here: a name at the start of a line, then an optional type
        and `(memo)`, then a colon."""
        token = self.peek()
        if token is None or token[0] != "name":
            return False
        if token[2] > 0 and self.text[token[2] - 1] != "\n":
            return False
        ahead = 1
        if (following := self.peek(ahead)) and following[0] == "type":
            ahead += 1
        if (following := self.peek(ahead)) and following[1] == "(" and (memo := self.peek(ahead + 1)) and memo[1] == "memo":
            ahead += 3
        following = self.peek(ahead)
        return following is not None and following[1] == ":"

    def grammar(self) -> tuple[dict[str, str], list[Rule]]:
        """Returns the directives, such as `@header`, by name, and the rules in order."""
        directives: dict[str, str] = {}
        rules: list[Rule] = []
        while (token := self.peek()) is not None:
            if token[1] == "@":
                self.take()
                name = self.take("name")[1]
                value = self.take()[1]
                directives[name] = value[3:-3] if value.startswith("'''") else value
                continue
            rules.append(self.rule())
        return directives, rules

    def rule(self) -> Rule:
        """Reads `name[type] (memo): alternatives`."""
        position = self.tokens[self.index][2]
        name = self.take("name")[1]
        rule_type = self.take()[1] if self.tokens[self.index][0] == "type" else None
        memo = False
        if self.tokens[self.index][1] == "(":
            self.take()
            self.take("name", "memo")
            self.take(value=")")
            memo = True
        self.take(value=":")
        return Rule(name, rule_type, memo, self.alternatives(top=True), position)

    def alternatives(self, top: bool) -> list[Alternative]:
        """Reads alternatives separated by `|`, a first `|` allowed; at the `top` of a rule
        they end where the next rule starts."""
        found = []
        if (token := self.peek()) and token[1] == "|":
            self.take()
        while True:
            found.append(self.alternative(top))
            if (token := self.peek()) and token[1] == "|" and not (top and self.at_rule_start()):
                self.take()
                continue
            return found

    def alternative(self, top: bool) -> Alternative:
        """Reads the items of one alternative and its action, if it has one."""
        items = []
        action = None
        while True:
            token = self.peek()
            if token is None or token[1] in {"|", ")", "]", "@"} or (top and self.at_rule_start()):
                break
            if token[0] == "action":
                action = self.take()[1]
                break
            items.append(self.named_item())
        return Alternative(items, action)

    def named_item(self) -> Item:
        """Reads an item with its optional `name=` or `name[type]=`."""
        token, following = self.tokens[self.index], self.peek(1)
        name = item_type = None
        if token[0] == "name" and following and (following[1] == "=" or (following[0] == "type" and (equals := self.peek(2)) and equals[1] == "=")):
            name = self.take()[1]
            if self.tokens[self.index][0] == "type":
                item_type = self.take()[1]
            self.take(value="=")
        item = self.prefixed()
        item.name, item.type = name, item_type
        # A type given to a repetition or an optional is also its element's.
        wrapper = {"optional": "Option<", "repeat0": "Vec<", "repeat1": "Vec<", "gather": "Vec<"}.get(item.kind)
        if item_type and wrapper and item_type.startswith(wrapper) and item.inner is not None and item.inner.type is None:
            item.inner.type = item_type[len(wrapper):-1]
        return item

    def prefixed(self) -> Item:
        """Reads a lookahead `&e` or `!e`, a forced item `&&e`, a cut `~`, or an item without
        a prefix."""
        token = self.tokens[self.index]
        if token[1] in {"&", "!", "&&"}:
            self.take()
            kind = {"&": "and", "!": "not", "&&": "forced"}[token[1]]
            return Item(kind, inner=self.atom())
        if token[1] == "~":
            self.take()
            return Item("cut")
        return self.postfixed()

    def postfixed(self) -> Item:
        """Reads an atom with its optional `?`, `*` or `+`, or a gather `s.e+`."""
        atom = self.atom()
        token = self.peek()
        if token and token[1] == "." and (following := self.peek(1)) and (following[0] in {"name", "string"} or following[1] == "("):
            self.take()
            element = self.atom()
            self.take(value="+")
            return Item("gather", inner=element, separator=atom)
        if token and token[1] in {"?", "*", "+"}:
            self.take()
            return Item({"?": "optional", "*": "repeat0", "+": "repeat1"}[token[1]], inner=atom)
        return atom

    def atom(self) -> Item:
        """Reads a name, a string, a group `(...)` or an optional group `[...]`."""
        kind, text, _ = self.take()
        if text == "(":
            alternatives = self.alternatives(top=False)
            self.take(value=")")
            return Item("group", children=alternatives)
        if text == "[":
            alternatives = self.alternatives(top=False)
            self.take(value="]")
            return Item("optional", inner=Item("group", children=alternatives))
        if kind == "string":
            body = text[1:-1]
            # A double-quoted word is a soft keyword; double-quoted punctuation, such as
            # "!", is the token itself, as in CPython's generator.
            soft = text[0] == '"' and body.isidentifier()
            return Item("soft" if soft else "literal", value=body)
        if kind == "name":
            return Item("terminal" if text.isupper() else "rule", value=text)
        raise ValueError(f"unexpected {text!r} in an item")

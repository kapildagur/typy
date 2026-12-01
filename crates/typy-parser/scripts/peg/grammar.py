"""Reads a grammar in CPython's pegen notation (PEP 617) into its rules."""

from __future__ import annotations

import re
from dataclasses import dataclass, field

__all__ = ["Alternative", "Item", "Reader", "Rule", "balanced", "sections", "tokens"]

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


@dataclass
class Item:
    """One item of an alternative."""

    kind: str  # rule, literal, soft, terminal, group, optional, repeat0, repeat1, gather, and, not, forced, cut
    value: str = ""
    children: list[Alternative] = field(default_factory=list)
    inner: Item | None = None
    separator: Item | None = None
    name: str | None = None
    type: str | None = None


@dataclass
class Alternative:
    items: list[Item]
    action: str | None


@dataclass
class Rule:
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
    """Returns the offset after the bracket that closes the one at `start`."""
    depth = 0
    position = start
    while position < len(text):
        character = text[position]
        if character in "\"'":
            end = text.index(character, position + 1)
            while text[end - 1] == "\\":
                end = text.index(character, end + 1)
            position = end + 1
            continue
        if character == opening:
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
    """Reads the directives and rules of a grammar from its tokens."""

    def __init__(self, text: str) -> None:
        self.text = text
        self.tokens = tokens(text)
        self.index = 0

    def peek(self, ahead: int = 0) -> tuple[str, str, int] | None:
        index = self.index + ahead
        return self.tokens[index] if index < len(self.tokens) else None

    def take(self, kind: str | None = None, value: str | None = None) -> tuple[str, str, int]:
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
        if (following := self.peek(ahead)) and following[1] == "(" and self.peek(ahead + 1) and self.peek(ahead + 1)[1] == "memo":
            ahead += 3
        following = self.peek(ahead)
        return following is not None and following[1] == ":"

    def grammar(self) -> tuple[dict[str, str], list[Rule]]:
        directives: dict[str, str] = {}
        rules: list[Rule] = []
        while self.peek() is not None:
            if self.peek()[1] == "@":
                self.take()
                name = self.take("name")[1]
                value = self.take()[1]
                directives[name] = value[3:-3] if value.startswith("'''") else value
                continue
            rules.append(self.rule())
        return directives, rules

    def rule(self) -> Rule:
        position = self.peek()[2]
        name = self.take("name")[1]
        rule_type = self.take()[1] if self.peek()[0] == "type" else None
        memo = False
        if self.peek()[1] == "(":
            self.take()
            self.take("name", "memo")
            self.take(value=")")
            memo = True
        self.take(value=":")
        return Rule(name, rule_type, memo, self.alternatives(top=True), position)

    def alternatives(self, top: bool) -> list[Alternative]:
        found = []
        if self.peek() and self.peek()[1] == "|":
            self.take()
        while True:
            found.append(self.alternative(top))
            if self.peek() and self.peek()[1] == "|" and not (top and self.at_rule_start()):
                self.take()
                continue
            return found

    def alternative(self, top: bool) -> Alternative:
        items = []
        action = None
        while True:
            token = self.peek()
            if token is None or token[1] in {"|", ")", "]"} or (top and self.at_rule_start()) or token[1] == "@":
                break
            if token[0] == "action":
                action = self.take()[1]
                break
            items.append(self.named_item())
        return Alternative(items, action)

    def named_item(self) -> Item:
        token, following = self.peek(), self.peek(1)
        name = item_type = None
        if token[0] == "name" and following and (following[1] == "=" or (following[0] == "type" and self.peek(2) and self.peek(2)[1] == "=")):
            name = self.take()[1]
            if self.peek()[0] == "type":
                item_type = self.take()[1]
            self.take(value="=")
        item = self.prefixed()
        item.name, item.type = name, item_type
        # A type given to a repetition or an optional is also its element's.
        wrapper = {"optional": "Option<", "repeat0": "Vec<", "repeat1": "Vec<", "gather": "Vec<"}.get(item.kind)
        if item_type and wrapper and item_type.startswith(wrapper) and item.inner.type is None:
            item.inner.type = item_type[len(wrapper):-1]
        return item

    def prefixed(self) -> Item:
        token = self.peek()
        if token[1] in {"&", "!", "&&"}:
            self.take()
            kind = {"&": "and", "!": "not", "&&": "forced"}[token[1]]
            return Item(kind, inner=self.atom())
        if token[1] == "~":
            self.take()
            return Item("cut")
        return self.postfixed()

    def postfixed(self) -> Item:
        atom = self.atom()
        token = self.peek()
        if token and token[1] == "." and self.peek(1) and self.peek(1)[0] in {"name", "string"} or (token and token[1] == "." and self.peek(1) and self.peek(1)[1] == "("):
            self.take()
            element = self.atom()
            self.take(value="+")
            return Item("gather", inner=element, separator=atom)
        if token and token[1] in {"?", "*", "+"}:
            self.take()
            return Item({"?": "optional", "*": "repeat0", "+": "repeat1"}[token[1]], inner=atom)
        return atom

    def atom(self) -> Item:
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

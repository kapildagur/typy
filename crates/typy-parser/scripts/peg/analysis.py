"""Finds in a grammar what CPython's generator, pegen, finds: the rules the start rule
reaches, the left-recursive rules and their leaders, and the section each rule goes in."""

from __future__ import annotations

from .grammar import Alternative, Item, Rule

__all__ = ["left_recursion", "reachable", "sections_of"]


def reachable(rules: list[Rule]) -> set[str]:
    """Returns the names of the rules the first rule reaches; a call of an unknown rule raises
    `ValueError`."""
    by_name = {rule.name: rule for rule in rules}
    found: set[str] = set()
    pending = [rules[0].name]
    while pending:
        name = pending.pop()
        if name in found:
            continue
        found.add(name)
        for alternative in by_name[name].alternatives:
            for item in alternative.items:
                for called in rule_names(item):
                    if called not in by_name:
                        raise ValueError(f"unknown rule {called}")
                    pending.append(called)
    return found


def nullable_items(rules: list[Rule]) -> set[int]:
    """Returns, by `id`, the items of alternatives that pegen's `NullableVisitor` marks as
    able to match without reading a token.

    pegen visits the rules in order and keeps a verdict for each item of an alternative it
    reaches, and its verdicts decide which calls are left calls, so they are reproduced as
    pegen reaches them: a rule met again, while or after it is visited, is not nullable; a
    lookahead is not nullable, as pegen's method for it is named `visit_LookAhead` and never
    called, though what it looks at is visited; and the items inside an optional, a
    repetition or a forced item are never visited, so they have no verdict.
    """
    by_name = {rule.name: rule for rule in rules}
    visited: set[str] = set()
    nullable: set[int] = set()

    def rule_nullable(name: str) -> bool:
        if name in visited:
            return False
        visited.add(name)
        return any(alternative_nullable(alternative) for alternative in by_name[name].alternatives)

    def alternative_nullable(alternative: Alternative) -> bool:
        return all(item_nullable(item) for item in alternative.items)

    def item_nullable(item: Item) -> bool:
        if matches_empty(item):
            nullable.add(id(item))
        return id(item) in nullable

    def matches_empty(item: Item) -> bool:
        match item.kind:
            case "forced" | "optional" | "repeat0":
                return True
            case "and" | "not":
                matches_empty(item.inner)
                return False
            case "group":
                return any(alternative_nullable(alternative) for alternative in item.children)
            case "rule":
                return rule_nullable(item.value)
        return False

    for rule in rules:
        rule_nullable(rule.name)
    return nullable


def first_graph(rules: list[Rule]) -> dict[str, set[str]]:
    """Returns, for each rule, the rules and terminals it may call before it reads a token, as
    pegen's `InitialNamesVisitor` finds them: the names of an alternative's items up to the
    first item without a nullable verdict. A lookahead gives the names of what it looks at,
    and a gather those of its element, its separator never, as pegen's visitor reaches them.
    """
    nullable = nullable_items(rules)

    def alternative_names(alternative: Alternative) -> set[str]:
        names: set[str] = set()
        for item in alternative.items:
            names |= initial_names(item)
            if id(item) not in nullable:
                break
        return names

    def initial_names(item: Item) -> set[str]:
        match item.kind:
            case "forced" | "cut" | "literal" | "soft":
                return set()
            case "rule" | "terminal":
                return {item.value}
            case "group":
                return set().union(*(alternative_names(alternative) for alternative in item.children))
        return initial_names(item.inner)

    graph = {
        rule.name: set().union(*(alternative_names(alternative) for alternative in rule.alternatives))
        for rule in rules
    }
    for names in list(graph.values()):
        for name in names:
            graph.setdefault(name, set())
    return graph


def strongly_connected_components(graph: dict[str, set[str]]) -> list[set[str]]:
    """Returns the strongly connected components of a graph, as pegen's `sccutils` finds
    them."""
    identified: set[str] = set()
    stack: list[str] = []
    index: dict[str, int] = {}
    boundaries: list[int] = []
    components: list[set[str]] = []

    def visit(vertex: str) -> None:
        index[vertex] = len(stack)
        stack.append(vertex)
        boundaries.append(index[vertex])
        for target in sorted(graph[vertex]):
            if target not in index:
                visit(target)
            elif target not in identified:
                while index[target] < boundaries[-1]:
                    boundaries.pop()
        if boundaries[-1] == index[vertex]:
            boundaries.pop()
            component = set(stack[index[vertex] :])
            del stack[index[vertex] :]
            identified.update(component)
            components.append(component)

    for vertex in sorted(graph):
        if vertex not in index:
            visit(vertex)
    return components


def cycles_from(graph: dict[str, set[str]], component: set[str], start: str) -> list[list[str]]:
    """Returns each path from `start` within a component that comes back to a vertex on it,
    as pegen's `find_cycles_in_scc` does."""
    inside = {source: {target for target in targets if target in component} for source, targets in graph.items() if source in component}
    found: list[list[str]] = []

    def walk(vertex: str, path: list[str]) -> None:
        if vertex in path:
            found.append([*path, vertex])
            return
        for target in sorted(inside[vertex]):
            walk(target, [*path, vertex])

    walk(start, [])
    return found


def left_recursion(rules: list[Rule]) -> tuple[set[str], set[str]]:
    """Returns the left-recursive rules and, of those, the leaders that grow a seed: the rules
    of each cycle of the first graph, and of each component of cycles the first by name of
    the rules that are in every cycle, as pegen picks it. A component without such a rule
    raises `ValueError`, as pegen does."""
    graph = first_graph(rules)
    left_recursive: set[str] = set()
    leaders: set[str] = set()
    for component in strongly_connected_components(graph):
        if len(component) == 1:
            name = next(iter(component))
            if name in graph[name]:
                left_recursive.add(name)
                leaders.add(name)
            continue
        left_recursive |= component
        candidates = set(component)
        for start in component:
            for cycle in cycles_from(graph, component, start):
                candidates -= component - set(cycle)
        if not candidates:
            raise ValueError(f"no rule is in every cycle of {sorted(component)}")
        leaders.add(min(candidates))
    return left_recursive, leaders


def rule_names(item: Item) -> list[str]:
    """Returns the rules an item calls, in order."""
    found = [item.value] if item.kind == "rule" else []
    for alternative in item.children:
        for child in alternative.items:
            found += rule_names(child)
    for child in (item.inner, item.separator):
        if child is not None:
            found += rule_names(child)
    return found


def sections_of(rules: list[Rule], sections: list[tuple[int, str]]) -> dict[str, str]:
    """Returns the section of each rule: the one it is written in, except that a rule of
    the section `invalid_rules` goes with the first rule that calls it, as
    `invalid_compound_statements`, so each error rule sits beside the rules it diagnoses."""
    written = {
        rule.name: next((section for start, section in reversed(sections) if start < rule.position), "")
        for rule in rules
    }
    first_caller: dict[str, str] = {}
    for rule in rules:
        for alternative in rule.alternatives:
            for item in alternative.items:
                for name in rule_names(item):
                    first_caller.setdefault(name, rule.name)

    def section(name: str, seen: frozenset[str] = frozenset()) -> str:
        if written[name] != "invalid_rules":
            return written[name]
        caller = first_caller.get(name)
        if caller is None or caller in seen:
            return written[name]
        caller_section = section(caller, seen | {name})
        return caller_section if caller_section.startswith("invalid_") else f"invalid_{caller_section}"

    return {rule.name: section(rule.name) for rule in rules}

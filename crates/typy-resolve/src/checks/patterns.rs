//! Patterns, as CPython's `codegen_pattern` compiles them: the names each binds, where a
//! pattern that always matches may stand, and the rules of sequences, mappings and classes.

use std::collections::HashSet;

use typy_lexer::{Span, Text};
use typy_parser::ast;
use typy_parser::{ErrorClass, SyntaxError};

use super::constants::fold;
use super::{Checker, refusal};

/// The place of a starred pattern in a sequence pattern that CPython refuses, 256, as its
/// instruction packs the count before the star in a byte. It also refuses 8,388,607
/// patterns after the star, which no source holds, as for an unpacking assignment.
const STAR_PLACE_LIMIT: usize = 1 << 8;

/// The message of Python's `ValueError` for an `int` of more than 4,300 digits, which
/// CPython raises when the error naming such a key writes it.
const INT_TOO_LONG: &str = "Exceeds the limit (4300 digits) for integer string conversion; \
                            use sys.set_int_max_str_digits() to increase the limit";

/// What compiling the pattern of a case keeps, CPython's `pattern_context`.
struct Captures<'tree> {
    /// The names the pattern binds so far, in order.
    names: Vec<&'tree str>,
    /// Whether a pattern that always matches may stand here: in a case with a guard or in
    /// the last case, in the last alternative of such a pattern, and inside another one.
    allow_irrefutable: bool,
}

impl<'tree> Checker<'tree> {
    /// Walks a `match` statement, as CPython's `codegen_match_inner` does: its subject,
    /// then each case's pattern, guard and body. CPython does not compile the pattern of a
    /// last case that is a bare `_` after others, which could refuse nothing.
    pub(super) fn visit_match(
        &mut self,
        statement: &'tree ast::StmtMatch,
    ) -> Result<(), SyntaxError> {
        self.visit_expr(&statement.subject)?;
        let last = statement.cases.len() - 1;
        for (index, case) in statement.cases.iter().enumerate() {
            let mut captures = Captures {
                names: Vec::new(),
                allow_irrefutable: case.guard.is_some() || index == last,
            };
            visit_pattern(&case.pattern, &mut captures)?;
            self.visit_optional(case.guard.as_deref())?;
            self.visit_body(&case.body)?;
        }
        Ok(())
    }
}

/// Walks a pattern, as CPython's `codegen_pattern` does. The values, keys and classes a
/// pattern holds are constants, names and attributes, which hold nothing to refuse.
fn visit_pattern<'tree>(
    pattern: &'tree ast::Pattern,
    captures: &mut Captures<'tree>,
) -> Result<(), SyntaxError> {
    let span = pattern.span();
    match pattern {
        ast::Pattern::MatchValue(value) => {
            if fold(&value.value).is_none() && !matches!(*value.value, ast::Expr::Attribute(_)) {
                return Err(refusal(
                    "patterns may only match literals and attribute lookups",
                    Some(span),
                ));
            }
            Ok(())
        }
        ast::Pattern::MatchSingleton(_) => Ok(()),
        ast::Pattern::MatchSequence(sequence) => visit_sequence(&sequence.patterns, span, captures),
        ast::Pattern::MatchMapping(mapping) => visit_mapping(mapping, span, captures),
        ast::Pattern::MatchClass(class) => visit_class(class, captures),
        ast::Pattern::MatchStar(star) => bind(star.name.as_deref(), span, captures),
        ast::Pattern::MatchAs(capture) => {
            let Some(inner) = &capture.pattern else {
                if !captures.allow_irrefutable {
                    let message = capture.name.as_deref().map_or_else(
                        || "wildcard makes remaining patterns unreachable".to_owned(),
                        |name| {
                            format!(
                                "name capture {} makes remaining patterns unreachable",
                                repr(name)
                            )
                        },
                    );
                    return Err(refusal(message, Some(span)));
                }
                return bind(capture.name.as_deref(), span, captures);
            };
            visit_pattern(inner, captures)?;
            bind(capture.name.as_deref(), span, captures)
        }
        ast::Pattern::MatchOr(alternatives) => {
            visit_alternatives(&alternatives.patterns, span, captures)
        }
    }
}

/// Walks a pattern inside another, where one that always matches may stand.
fn visit_subpattern<'tree>(
    pattern: &'tree ast::Pattern,
    captures: &mut Captures<'tree>,
) -> Result<(), SyntaxError> {
    let allow_irrefutable = std::mem::replace(&mut captures.allow_irrefutable, true);
    visit_pattern(pattern, captures)?;
    captures.allow_irrefutable = allow_irrefutable;
    Ok(())
}

/// Records that the pattern placed at `span` binds `name`, if it binds one, refusing a
/// name the pattern bound already.
fn bind<'tree>(
    name: Option<&'tree str>,
    span: Span,
    captures: &mut Captures<'tree>,
) -> Result<(), SyntaxError> {
    let Some(name) = name else {
        return Ok(());
    };
    if captures.names.contains(&name) {
        return Err(duplicate(name, span));
    }
    captures.names.push(name);
    Ok(())
}

/// Returns the error of a name bound twice in a pattern, placed at `span`.
fn duplicate(name: &str, span: Span) -> SyntaxError {
    refusal(
        format!("multiple assignments to name {} in pattern", repr(name)),
        Some(span),
    )
}

/// Walks a sequence pattern placed at `span`, as CPython's `codegen_pattern_sequence`
/// does: a second star is refused first, then a star past the 256th place, unless it is
/// `*_`, which CPython compiles without unpacking, then the patterns inside. CPython skips
/// a `_` and a `*_` there, which could refuse nothing.
fn visit_sequence<'tree>(
    patterns: &'tree [ast::Pattern],
    span: Span,
    captures: &mut Captures<'tree>,
) -> Result<(), SyntaxError> {
    let mut stars = patterns
        .iter()
        .enumerate()
        .filter(|(_, pattern)| matches!(pattern, ast::Pattern::MatchStar(_)));
    let star = stars.next();
    if stars.next().is_some() {
        return Err(refusal(
            "multiple starred names in sequence pattern",
            Some(span),
        ));
    }
    if star.is_some_and(|(index, pattern)| index >= STAR_PLACE_LIMIT && !is_star_wildcard(pattern))
    {
        return Err(refusal(
            "too many expressions in star-unpacking sequence pattern",
            Some(span),
        ));
    }
    patterns
        .iter()
        .try_for_each(|pattern| visit_subpattern(pattern, captures))
}

/// Walks a mapping pattern placed at `span`, as CPython's `codegen_pattern_mapping` does:
/// each key, a constant after folding, which a key equal to an earlier one repeats, or an
/// attribute; then the patterns of the values, then the name of the rest.
fn visit_mapping<'tree>(
    mapping: &'tree ast::PatternMatchMapping,
    span: Span,
    captures: &mut Captures<'tree>,
) -> Result<(), SyntaxError> {
    let mut seen = HashSet::new();
    for key in &mapping.keys {
        match fold(key) {
            Some(value) => {
                if !seen.insert(value.key()) {
                    let Some(written) = value.repr() else {
                        return Err(SyntaxError::without_place(
                            ErrorClass::ValueError,
                            INT_TOO_LONG.to_owned(),
                        ));
                    };
                    return Err(refusal(
                        format!("mapping pattern checks duplicate key ({written})"),
                        Some(span),
                    ));
                }
            }
            None if matches!(key, ast::Expr::Attribute(_)) => {}
            None => {
                return Err(refusal(
                    "mapping pattern keys may only match literals and attribute lookups",
                    Some(span),
                ));
            }
        }
    }
    mapping
        .patterns
        .iter()
        .try_for_each(|pattern| visit_subpattern(pattern, captures))?;
    bind(mapping.rest.as_deref(), span, captures)
}

/// Walks a class pattern, as CPython's `codegen_pattern_class` does: a keyword attribute
/// repeated is refused at the later one, then the patterns of its arguments, positional
/// then keyword. CPython skips a `_` there, which could refuse nothing.
fn visit_class<'tree>(
    class: &'tree ast::PatternMatchClass,
    captures: &mut Captures<'tree>,
) -> Result<(), SyntaxError> {
    for (index, attribute) in class.kwd_attrs.iter().enumerate() {
        let repeated = class.kwd_attrs[index + 1..]
            .iter()
            .position(|other| other == attribute);
        if let Some(offset) = repeated {
            return Err(refusal(
                format!("attribute name repeated in class pattern: {attribute}"),
                Some(class.kwd_patterns[index + 1 + offset].span()),
            ));
        }
    }
    class
        .patterns
        .iter()
        .chain(&class.kwd_patterns)
        .try_for_each(|pattern| visit_subpattern(pattern, captures))
}

/// Walks the alternatives of an or-pattern placed at `span`, as CPython's
/// `codegen_pattern_or` does: each, which may always match only when it is the last of a
/// pattern that may, then the names it binds, which must be the first one's, and last the
/// names they bind, which the pattern must not have bound before.
fn visit_alternatives<'tree>(
    alternatives: &'tree [ast::Pattern],
    span: Span,
    captures: &mut Captures<'tree>,
) -> Result<(), SyntaxError> {
    let last = alternatives.len() - 1;
    let mut control: Option<Vec<&'tree str>> = None;
    for (index, alternative) in alternatives.iter().enumerate() {
        let mut inner = Captures {
            names: Vec::new(),
            allow_irrefutable: index == last && captures.allow_irrefutable,
        };
        visit_pattern(alternative, &mut inner)?;
        match &control {
            None => control = Some(inner.names),
            Some(first) => {
                let same = first.len() == inner.names.len()
                    && first.iter().all(|name| inner.names.contains(name));
                if !same {
                    return Err(refusal(
                        "alternative patterns bind different names",
                        Some(span),
                    ));
                }
            }
        }
    }
    for name in control.unwrap_or_default() {
        if captures.names.contains(&name) {
            return Err(duplicate(name, span));
        }
        captures.names.push(name);
    }
    Ok(())
}

/// Returns whether a pattern is `*_`, CPython's `WILDCARD_STAR_CHECK`.
fn is_star_wildcard(pattern: &ast::Pattern) -> bool {
    matches!(pattern, ast::Pattern::MatchStar(star) if star.name.is_none())
}

/// Returns a name as Python's `repr` writes it, as CPython's messages quote a name.
fn repr(name: &str) -> String {
    Text::from(name).repr()
}

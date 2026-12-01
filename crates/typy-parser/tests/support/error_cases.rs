//! Sources CPython 3.15 refuses while parsing, with the error it reports (SYN-01, SYN-04).
//!
//! `tests/errors.rs` checks the parser against this table, and the oracle tests check the
//! table against CPython, so the two cannot drift apart. Together the cases reach each of
//! CPython's `invalid_` rules.

#[path = "error_cases/blocks.rs"]
mod blocks;
#[path = "error_cases/calls.rs"]
mod calls;
#[path = "error_cases/definitions.rs"]
mod definitions;
#[path = "error_cases/expressions.rs"]
mod expressions;
#[path = "error_cases/limits.rs"]
mod limits;
#[path = "error_cases/names.rs"]
mod names;
#[path = "error_cases/statements.rs"]
mod statements;
#[path = "error_cases/strings.rs"]
mod strings;

/// A source and the error CPython reports for it.
pub(crate) struct Case {
    pub(crate) source: String,
    /// Whether type comments are parsed, as `ast.parse(..., type_comments=True)` does.
    pub(crate) type_comments: bool,
    /// The exception class, such as `IndentationError`.
    pub(crate) class: &'static str,
    pub(crate) message: &'static str,
    /// Where CPython reports it: the line, the offset, the end line and the end offset, as
    /// `SyntaxError` counts them from 1. An end offset of 0 or -1, or one not after the
    /// offset, is CPython's way of giving no end. An error that is no `SyntaxError` has no
    /// place, and its place is `[0, 0, 0, 0]`.
    pub(crate) place: [i32; 4],
}

pub(crate) fn case(
    source: impl Into<String>,
    class: &'static str,
    message: &'static str,
    place: [i32; 4],
) -> Case {
    Case {
        source: source.into(),
        type_comments: false,
        class,
        message,
        place,
    }
}

/// A case whose type comments are parsed.
pub(crate) fn typed(
    source: &str,
    class: &'static str,
    message: &'static str,
    place: [i32; 4],
) -> Case {
    Case {
        type_comments: true,
        ..case(source, class, message, place)
    }
}

pub(crate) const ERROR: &str = "SyntaxError";
pub(crate) const INDENTATION: &str = "IndentationError";
pub(crate) const TAB: &str = "TabError";
pub(crate) const MEMORY: &str = "MemoryError";
pub(crate) const UNICODE: &str = "UnicodeDecodeError";
pub(crate) const VALUE: &str = "ValueError";
pub(crate) const TOO_DEEP: &str = "Parser stack overflowed - Python source too complex to parse";

/// Returns every case, grouped by the part of the grammar it reaches.
pub(crate) fn cases() -> Vec<Case> {
    [
        calls::calls(),
        expressions::expressions(),
        statements::assignments(),
        statements::simple_statements(),
        blocks::blocks(),
        blocks::try_statements(),
        definitions::parameters(),
        calls::comprehensions_and_displays(),
        definitions::patterns(),
        strings::f_strings_and_t_strings(),
        names::constant_names(),
        names::future_imports(),
        names::future_imports_in_context(),
        names::barry_as_flufl(),
        limits::lexical_and_syntax_errors(),
        limits::type_comments(),
        limits::nesting(),
    ]
    .into_iter()
    .flatten()
    .collect()
}

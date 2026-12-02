//! Sources CPython 3.15 refuses after parsing them, each with the error its `compile()`
//! raises, and sources it compiles (RES-02, RES-04, RES-05, RES-06).
//!
//! The tests of each pass check it against that pass's cases, `tests/errors.rs` checks
//! `resolve_module` against every case, and the oracle tests check every case against
//! CPython, so the table cannot drift from CPython. As an error of a pass comes before any
//! error of a later pass, a case of the first pass also holds `compile()`'s error.

#[path = "error_cases/accepted.rs"]
pub(crate) mod accepted;
#[path = "error_cases/analysis.rs"]
pub(crate) mod analysis;
#[path = "error_cases/blocks.rs"]
pub(crate) mod blocks;
#[path = "error_cases/boundaries.rs"]
pub(crate) mod boundaries;
#[path = "error_cases/declarations.rs"]
pub(crate) mod declarations;
#[path = "error_cases/definitions.rs"]
pub(crate) mod definitions;
#[path = "error_cases/expressions.rs"]
pub(crate) mod expressions;
#[path = "error_cases/patterns.rs"]
pub(crate) mod patterns;
#[path = "error_cases/placement.rs"]
pub(crate) mod placement;
#[path = "error_cases/propagation.rs"]
pub(crate) mod propagation;

use typy_parser::{ErrorClass, SyntaxError};

use super::place::place;

/// A source with the error CPython's `compile()` raises for it: its name, the source, the
/// error's class and message, and its place, or none.
pub(crate) type Case = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    Option<[i64; 4]>,
);

/// A source CPython compiles, with its name.
pub(crate) type Accepted = (&'static str, &'static str);

/// The class, message and place of an error as CPython reports it. A place is a line, an
/// offset, an end line and an end offset, the offsets counted in bytes from 1; a
/// `SyntaxError` without one is at line -1 and offset 0, and an error of another class
/// without one has none.
pub(crate) type Report = (String, String, Option<[i64; 4]>);

/// The cases of each pass, the first pass's first: the errors of the first pass, of the
/// second, then of the code generator.
pub(crate) const ERRORS: [&[Case]; 8] = [
    &declarations::CASES,
    &placement::CASES,
    &propagation::CASES,
    &analysis::CASES,
    &blocks::CASES,
    &definitions::CASES,
    &expressions::CASES,
    &patterns::CASES,
];

/// The sources CPython compiles.
pub(crate) const ACCEPTED: [&[Accepted]; 2] = [&accepted::CASES, &boundaries::CASES];

/// Returns how CPython reports `error`, raised for `text`.
pub(crate) fn report(text: &str, error: &SyntaxError) -> Report {
    let at = match (error.place(), error.class()) {
        (Some(span), _) => Some(place(text, span)),
        (None, ErrorClass::SyntaxError) => Some([-1, 0, -1, 0]),
        (None, _) => None,
    };
    (
        error.class().name().to_owned(),
        error.message().to_owned(),
        at,
    )
}

/// Returns what CPython reports for `case`.
pub(crate) fn expected(&(_, _, class, message, at): &Case) -> Report {
    (class.to_owned(), message.to_owned(), at)
}

/// Fails with a line for each case that `run` does not refuse as CPython does.
pub(crate) fn assert_refused_as_cpython_refuses<T>(
    cases: &[Case],
    run: impl Fn(&str) -> Result<T, SyntaxError>,
) {
    let found: Vec<String> = cases
        .iter()
        .filter_map(|case| {
            let (name, source, ..) = *case;
            let actual = run(source).err().map(|error| report(source, &error));
            let expected = expected(case);
            (actual.as_ref() != Some(&expected))
                .then(|| format!("{name}: CPython {expected:?}, resolver {actual:?}"))
        })
        .collect();
    assert!(
        found.is_empty(),
        "{} of {} differ:\n{}",
        found.len(),
        cases.len(),
        found.join("\n")
    );
}

/// Fails with a line for each source CPython compiles that `run` refuses.
pub(crate) fn assert_accepted<T>(cases: &[Accepted], run: impl Fn(&str) -> Result<T, SyntaxError>) {
    let refused: Vec<String> = cases
        .iter()
        .filter_map(|&(name, source)| {
            run(source)
                .err()
                .map(|error| format!("{name}: {:?}", report(source, &error)))
        })
        .collect();
    assert!(
        refused.is_empty(),
        "{} of {} refused:\n{}",
        refused.len(),
        cases.len(),
        refused.join("\n")
    );
}

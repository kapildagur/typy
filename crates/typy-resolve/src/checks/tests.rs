//! The third pass against CPython 3.15's `compile()`: each error of the code generator
//! outside patterns, in the order and at the place CPython gives it, and sources CPython
//! compiles, which the checks pass. The tables are CPython's, written into `tests/`.

mod accepted;
mod blocks;
mod definitions;
mod expressions;
mod patterns;

use typy_lexer::Source;
use typy_parser::{ErrorClass, ParseOptions, SyntaxError, parse_module};

use super::check_module;
use crate::analyze::analyze;
use crate::tests::place::place;
use crate::visit::visit_module;

/// Returns the first error the three passes raise for `text`, if any.
fn checked(text: &str) -> Result<(), SyntaxError> {
    let source = Source::new(text).expect("UTF-8 text");
    let module = parse_module(&source, ParseOptions::default())
        .expect("a module the parser accepts")
        .into_module();
    let visitor = visit_module(&module)?;
    let future_annotations = visitor.future_annotations();
    let (mut blocks, top) = visitor.into_blocks();
    analyze(&mut blocks, top)?;
    check_module(&module, &blocks, text, future_annotations)
}

/// The class, message and place of an error as CPython reports it: a place is a line, an
/// offset, an end line and an end offset; a `SyntaxError` without one is at line -1 and
/// offset 0, and an error of another class without one has none.
type Outcome = (String, String, Option<[i64; 4]>);

/// Returns the error the passes raise for `text`, as CPython reports it.
fn refusal(text: &str) -> Outcome {
    let error = checked(text).expect_err("a refusal");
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

/// A source with the error CPython's `compile()` raises for it: its name, the source, the
/// error's class and message, and its place, offsets in bytes, or none.
type Case = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    Option<[i64; 4]>,
);

/// Returns a line for each case whose error differs from CPython's.
fn differences(cases: &[Case]) -> Vec<String> {
    cases
        .iter()
        .filter_map(|&(name, source, class, message, at)| {
            let expected = (class.to_owned(), message.to_owned(), at);
            let actual = refusal(source);
            (actual != expected).then(|| format!("{name}: CPython {expected:?}, checks {actual:?}"))
        })
        .collect()
}

#[test]
fn no_source_holds_the_targets_after_a_star_that_cpython_refuses() {
    // `*a,b,b,...,b=c` with `INT_MAX >> 8` targets after the star, one byte each and a
    // comma between them, is the smallest such source.
    let targets_after_star: usize = (1 << 23) - 1;
    let smallest = "*a,".len() + 2 * targets_after_star - 1 + "=c".len();
    assert!(smallest > typy_lexer::MAX_SOURCE_LENGTH);
}

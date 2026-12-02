//! The third pass against CPython 3.15's `compile()`: each error of the code generator, in
//! the order and at the place CPython gives it, and sources CPython compiles, which the
//! checks pass. The tables are CPython's, in `tests/support/error_cases/`.

use typy_lexer::Source;
use typy_parser::{ParseOptions, SyntaxError, parse_module};

use super::check_module;
use crate::analyze::analyze;
use crate::tests::error_cases::{
    ACCEPTED, assert_accepted, assert_refused_as_cpython_refuses, blocks, definitions, expressions,
    patterns,
};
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

#[test]
fn each_misplaced_block_statement_is_refused_as_cpython_s_code_generator_refuses_it() {
    assert_refused_as_cpython_refuses(&blocks::CASES, checked);
}

#[test]
fn each_definition_is_refused_as_cpython_s_code_generator_refuses_it() {
    assert_refused_as_cpython_refuses(&definitions::CASES, checked);
}

#[test]
fn each_expression_or_statement_is_refused_as_cpython_s_code_generator_refuses_it() {
    assert_refused_as_cpython_refuses(&expressions::CASES, checked);
}

#[test]
fn each_pattern_is_refused_as_cpython_s_code_generator_refuses_it() {
    assert_refused_as_cpython_refuses(&patterns::CASES, checked);
}

#[test]
fn each_source_cpython_compiles_passes_the_checks() {
    for cases in ACCEPTED {
        assert_accepted(cases, checked);
    }
}

#[test]
fn no_source_holds_the_targets_after_a_star_that_cpython_refuses() {
    // `*a,b,b,...,b=c` with `INT_MAX >> 8` targets after the star, one byte each and a
    // comma between them, is the smallest such source.
    let targets_after_star: usize = (1 << 23) - 1;
    let smallest = "*a,".len() + 2 * targets_after_star - 1 + "=c".len();
    assert!(smallest > typy_lexer::MAX_SOURCE_LENGTH);
}

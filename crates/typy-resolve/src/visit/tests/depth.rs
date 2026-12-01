//! The depth the first pass goes into a tree before it refuses the source.

use typy_parser::ErrorClass;

use super::first_pass;
use crate::tests::with_large_stack;

#[test]
fn a_chain_deeper_than_cpython_compiles_is_refused_and_one_it_compiles_is_not() {
    let chain = |terms: usize| format!("x = {}a\n", "a + ".repeat(terms - 1));
    let shallow = chain(40_000);
    assert!(with_large_stack(move || first_pass(&shallow)).is_ok());
    let deep = chain(60_000);
    let error = with_large_stack(move || first_pass(&deep)).expect_err("a refusal");
    assert_eq!(error.class(), ErrorClass::RecursionError);
    assert_eq!(
        error.message(),
        "maximum recursion depth exceeded during compilation"
    );
}

#[test]
fn a_value_too_deep_is_refused_in_each_place_a_pattern_holds_one() {
    let chain = format!("a{}", ".b".repeat(60_000));
    let patterns = [
        chain.clone(),
        format!("{{{chain}: c}}"),
        format!("{chain}()"),
    ];
    for pattern in patterns {
        let source = format!("match x:\n    case {pattern}:\n        pass\n");
        let error = with_large_stack(move || first_pass(&source)).expect_err("a refusal");
        assert_eq!(error.class(), ErrorClass::RecursionError);
    }
}

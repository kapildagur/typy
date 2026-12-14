//! Unions (ADR-0015): a tag and a payload word, made by `union.wrap`, taken apart by
//! `match`, and counted by the member that holds a reference.

use typy_ir::{FunctionBuilder, Successor, Terminator, Ty};

use super::{definition, ir, module};
use crate::Mode;

/// The union of an `int` and a `float`.
fn number() -> Ty {
    Ty::Union(vec![Ty::Int, Ty::Float])
}

/// Returns a module of `same(p: Union(Int, Float)) -> Union(Int, Float)`, which matches
/// `p`, wraps each member again and returns it, retaining and releasing `p` on the way,
/// and of `either(flag: Bool) -> Bool`, over a union of `None` and a `bool`.
fn unions() -> typy_ir::Module {
    let mut same = FunctionBuilder::new("same", number());
    let parameter = same.parameter(number());
    same.retain(parameter);
    same.release(parameter);
    let (whole, int) = same.add_block(&[Ty::Int]);
    let (fraction, float) = same.add_block(&[Ty::Float]);
    same.terminate(Terminator::Match {
        value: parameter,
        arms: vec![
            Successor::new(whole, vec![]),
            Successor::new(fraction, vec![]),
        ],
    });
    same.switch_to(whole);
    let again = same.union_wrap(int[0], number());
    same.terminate(Terminator::Return(Some(again)));
    same.switch_to(fraction);
    let again = same.union_wrap(float[0], number());
    same.terminate(Terminator::Return(Some(again)));
    let maybe = Ty::Union(vec![Ty::None, Ty::Bool]);
    let mut either = FunctionBuilder::new("either", Ty::Bool);
    let flag = either.parameter(Ty::Bool);
    let wrapped = either.union_wrap(flag, maybe);
    let (nothing, _) = either.add_block(&[]);
    let (boolean, value) = either.add_block(&[Ty::Bool]);
    either.terminate(Terminator::Match {
        value: wrapped,
        arms: vec![
            Successor::new(nothing, vec![]),
            Successor::new(boolean, vec![]),
        ],
    });
    either.switch_to(nothing);
    either.terminate(Terminator::Return(Some(flag)));
    either.switch_to(boolean);
    either.terminate(Terminator::Return(Some(value[0])));
    module(vec![same.build(), either.build()])
}

#[test]
fn a_union_is_a_tag_and_a_payload_word_and_a_match_switches_on_the_tag() {
    let ir = ir(&unions(), Mode::Debug);
    let same = definition(&ir, "typy.same");
    for part in [
        "{ i64, i64 } %0",
        "switch i64",
        "bitcast i64",
        "bitcast double",
        "insertvalue { i64, i64 }",
        "@typy_int_retain(",
        "@typy_int_release(",
    ] {
        assert!(same.contains(part), "{part}{same}");
    }
    let either = definition(&ir, "typy.either");
    for part in ["zext i1", "trunc i64", "switch i64"] {
        assert!(either.contains(part), "{part}{either}");
    }
}

#[test]
fn identical_compares_each_word_the_bits_of_a_double_and_a_bit() {
    for (ty, parts) in [
        (Ty::Int, vec!["icmp eq i64 %0, %1"]),
        (Ty::Float, vec!["bitcast double %0 to i64", "icmp eq i64"]),
        (Ty::Bool, vec!["icmp eq i1 %0, %1"]),
        (Ty::Str, vec!["extractvalue { i64, i64 } %0, 1", "and i1"]),
    ] {
        let mut function = FunctionBuilder::new("same", Ty::Bool);
        let left = function.parameter(ty.clone());
        let right = function.parameter(ty);
        let same = function.identical(left, right);
        let ir = ir(
            &module(vec![function.finish(Terminator::Return(Some(same)))]),
            Mode::Debug,
        );
        let body = definition(&ir, "typy.same");
        for part in parts {
            assert!(body.contains(part), "{part}{body}");
        }
    }
}

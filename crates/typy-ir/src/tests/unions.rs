//! Unions: a value made a member with `union.wrap`, a `match` on its tag, and the
//! references a union holds (ADR-0015).

use crate::builder::FunctionBuilder;
use crate::instructions::{Successor, Terminator};
use crate::module::Module;
use crate::types::Ty;
use crate::verify::verify;

/// The union of an `int` and a `float`, which a `float` place an `int` reaches holds.
fn number() -> Ty {
    Ty::Union(vec![Ty::Int, Ty::Float])
}

/// Returns what the verifier finds in a module of `function` alone.
fn found(function: crate::module::Function) -> Vec<String> {
    let mut module = Module::new();
    module.add_function(function);
    verify(&module)
}

#[test]
fn a_member_is_wrapped_and_a_match_gives_each_arm_its_member() {
    let mut builder = FunctionBuilder::new("f", Ty::Str);
    let one = builder.const_int(1.into());
    let wrapped = builder.union_wrap(one, number());
    builder.retain(wrapped);
    builder.release(wrapped);
    let (whole, int) = builder.add_block(&[Ty::Int]);
    let (fraction, float) = builder.add_block(&[Ty::Float]);
    builder.terminate(Terminator::Match {
        value: wrapped,
        arms: vec![
            Successor::new(whole, vec![]),
            Successor::new(fraction, vec![]),
        ],
    });
    builder.switch_to(whole);
    let text = builder.str_from_float(float[0]);
    builder.terminate(Terminator::Return(Some(text)));
    builder.switch_to(fraction);
    let text = builder.str_from_float(float[0]);
    builder.terminate(Terminator::Return(Some(text)));
    assert_eq!(builder.ty(wrapped), &number());
    assert_eq!(int.len(), 1);
    let mut module = Module::new();
    module.add_function(builder.build());
    let text = module.text();
    assert!(
        text.contains(
            "  %1 = union.wrap %0 into Union(Int, Float)\n  retain %1\n  release %1\n  \
             match %1, b1(), b2()\n"
        ),
        "{text}"
    );
    // The arm of the int takes it first; using the float's value there is reported.
    assert_eq!(
        verify(&module),
        ["function @f, block b1, instruction 0: %3 is used before it is defined"]
    );
}

#[test]
fn a_match_of_none_gives_its_arm_no_value() {
    let either = Ty::Union(vec![Ty::None, Ty::Bool]);
    let mut builder = FunctionBuilder::new("f", Ty::Bool);
    let truth = builder.const_bool(true);
    let wrapped = builder.union_wrap(truth, either);
    let (nothing, _) = builder.add_block(&[]);
    let (boolean, value) = builder.add_block(&[Ty::Bool]);
    builder.terminate(Terminator::Match {
        value: wrapped,
        arms: vec![
            Successor::new(nothing, vec![]),
            Successor::new(boolean, vec![]),
        ],
    });
    builder.switch_to(nothing);
    builder.terminate(Terminator::Return(Some(truth)));
    builder.switch_to(boolean);
    builder.terminate(Terminator::Return(Some(value[0])));
    assert_eq!(found(builder.build()), Vec::<String>::new());
}

#[test]
fn a_wrap_or_a_match_that_breaks_a_rule_is_reported() {
    let mut builder = FunctionBuilder::new("f", Ty::None);
    let text = builder.const_str("a");
    builder.union_wrap(text, number());
    let half = builder.const_float(0.5);
    builder.union_wrap(half, Ty::Float);
    let floats = builder.union_wrap(half, Ty::Union(vec![Ty::Float, Ty::None]));
    builder.retain(floats);
    let (arm, taken) = builder.add_block(&[Ty::Int]);
    builder.union_wrap(taken[0], number());
    builder.terminate(Terminator::Match {
        value: half,
        arms: vec![],
    });
    builder.switch_to(arm);
    let one = builder.const_int(1.into());
    let wrapped = builder.union_wrap(one, number());
    builder.terminate(Terminator::Match {
        value: wrapped,
        arms: vec![Successor::new(arm, vec![]), Successor::new(arm, vec![])],
    });
    assert_eq!(
        found(builder.build()),
        [
            "function @f, block b0, instruction 1: union.wrap takes a member of \
             Union(Int, Float) for %0, and %0 is Str",
            "function @f, block b0, instruction 3: union.wrap makes Float, which is no union",
            "function @f, block b0, instruction 5: retain takes a type that may hold a \
             reference, and %4 is Union(Float, None)",
            "function @f, block b0, instruction 6: %5 is used before it is defined",
            "function @f, block b0, terminator: match takes a union for %2, and %2 is Float",
            "function @f, block b1, terminator: match goes to b1 twice",
            "function @f, block b1, terminator: match gives b1 Float for %5, and %5 is Int",
        ]
    );
}

#[test]
fn a_match_needs_an_arm_for_each_member() {
    let mut builder = FunctionBuilder::new("f", Ty::None);
    let one = builder.const_int(1.into());
    let wrapped = builder.union_wrap(one, number());
    let (arm, _) = builder.add_block(&[Ty::Int]);
    builder.terminate(Terminator::Match {
        value: wrapped,
        arms: vec![Successor::new(arm, vec![])],
    });
    builder.switch_to(arm);
    builder.terminate(Terminator::Return(None));
    assert_eq!(
        found(builder.build()),
        [
            "function @f, block b0, terminator: match of Union(Int, Float) takes 2 arms, and is \
          given 1"
        ]
    );
}

#[test]
fn a_union_of_fewer_than_two_members_of_one_member_twice_or_of_a_wide_one_is_reported() {
    let mut module = Module::new();
    module.add_global("short", Ty::Union(vec![Ty::Int]));
    let mut builder = FunctionBuilder::new("f", Ty::Union(vec![Ty::Int, Ty::Int]));
    builder.parameter(Ty::Union(vec![Ty::Str, Ty::None]));
    builder.parameter(Ty::Union(vec![Ty::None, number()]));
    module.add_function(builder.finish(Terminator::Propagate));
    assert_eq!(
        verify(&module),
        [
            "global @short: Union(Int) has fewer than two members",
            "function @f: Union(Str, None) has Str, which takes more than a word; planned for 0.6",
            "function @f: Union(None, Union(Int, Float)) has Union(Int, Float), which takes more \
             than a word; planned for 0.6",
            "function @f: Union(Int, Int) has Int twice",
        ]
    );
}

#[test]
fn a_union_s_members_are_its_own_and_another_type_is_its_own_one() {
    assert_eq!(number().members(), [Ty::Int, Ty::Float]);
    assert_eq!(Ty::Float.members(), [Ty::Float]);
    assert!(number().counted());
    assert!(!Ty::Union(vec![Ty::Float, Ty::Bool]).counted());
}

#[test]
fn a_match_of_a_value_not_yet_defined_is_reported() {
    let mut builder = FunctionBuilder::new("f", Ty::None);
    let (later, union) = builder.add_block(&[number()]);
    builder.terminate(Terminator::Match {
        value: union[0],
        arms: vec![],
    });
    builder.switch_to(later);
    builder.terminate(Terminator::Return(None));
    assert_eq!(
        found(builder.build()),
        ["function @f, block b0, terminator: %0 is used before it is defined"]
    );
}

#[test]
fn a_bool_is_the_int_0_or_1_and_another_operand_is_reported() {
    let mut builder = FunctionBuilder::new("f", Ty::Int);
    let truth = builder.const_bool(true);
    let one = builder.int_from_bool(truth);
    builder.int_from_bool(one);
    let mut module = Module::new();
    module.add_function(builder.finish(Terminator::Return(Some(one))));
    assert!(
        module.text().contains("  %1 = int.from_bool %0\n"),
        "{}",
        module.text()
    );
    assert_eq!(
        verify(&module),
        ["function @f, block b0, instruction 2: int.from_bool takes Bool for %1, and %1 is Int"]
    );
}

#[test]
fn identical_takes_two_values_of_one_type_and_gives_a_bool() {
    let mut builder = FunctionBuilder::new("f", Ty::Bool);
    let half = builder.const_float(0.5);
    let one = builder.const_int(1.into());
    let same = builder.identical(half, half);
    builder.identical(half, one);
    let mut module = Module::new();
    module.add_function(builder.finish(Terminator::Return(Some(same))));
    assert!(
        module.text().contains("  %2 = identical %0, %0\n"),
        "{}",
        module.text()
    );
    assert_eq!(
        verify(&module),
        ["function @f, block b0, instruction 3: identical takes Float for %1, and %1 is Int"]
    );
}

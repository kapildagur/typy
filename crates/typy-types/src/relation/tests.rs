use proptest::prelude::*;

use crate::ids::TypeId;
use crate::signature::Signature;
use crate::tests::{Builtins, builtins};
use crate::types::Type;

/// Returns the instances of the built-in classes, in the order of `builtins()`.
fn instances(builtins: &mut Builtins) -> [TypeId; 7] {
    [
        builtins.object,
        builtins.int,
        builtins.bool_,
        builtins.float,
        builtins.complex,
        builtins.str_,
        builtins.none,
    ]
    .map(|class| builtins.table.instance(class))
}

#[test]
fn a_class_derives_from_itself_and_its_bases_only() {
    let builtins = builtins();
    let table = &builtins.table;
    assert!(table.is_subclass(builtins.bool_, builtins.bool_));
    assert!(table.is_subclass(builtins.bool_, builtins.int));
    assert!(table.is_subclass(builtins.bool_, builtins.object));
    assert!(!table.is_subclass(builtins.int, builtins.bool_));
    assert!(!table.is_subclass(builtins.float, builtins.int));
}

#[test]
fn subclasses_and_promotions_are_assignable_and_nothing_else() {
    let mut builtins = builtins();
    let [object, int, boolean, float, complex, text, none] = instances(&mut builtins);
    let table = &builtins.table;
    for (from, to) in [
        (int, int),
        (boolean, int),
        (int, float),
        (boolean, float),
        (int, complex),
        (float, complex),
        (text, object),
        (none, object),
    ] {
        assert!(
            table.is_assignable(from, to),
            "{} to {}",
            table.display(from),
            table.display(to)
        );
    }
    for (from, to) in [
        (float, int),
        (int, boolean),
        (complex, float),
        (text, int),
        (object, int),
    ] {
        assert!(
            !table.is_assignable(from, to),
            "{} to {}",
            table.display(from),
            table.display(to)
        );
    }
}

#[test]
fn never_goes_anywhere_and_error_goes_and_takes_anything() {
    let mut builtins = builtins();
    let [_, int, _, _, _, text, _] = instances(&mut builtins);
    let table = &mut builtins.table;
    let never = table.intern(Type::Never);
    let error = table.intern(Type::Error);
    assert!(table.is_assignable(never, int));
    assert!(table.is_assignable(error, int));
    assert!(table.is_assignable(text, error));
    assert!(!table.is_assignable(int, never));
}

#[test]
fn a_union_takes_each_member_and_goes_where_every_member_goes() {
    let mut builtins = builtins();
    let [object, int, boolean, float, _, text, _] = instances(&mut builtins);
    let table = &mut builtins.table;
    let number = table.union(&[int, float]);
    assert!(table.is_assignable(boolean, number));
    assert!(table.is_assignable(float, number));
    assert!(!table.is_assignable(text, number));
    assert!(table.is_assignable(number, float));
    assert!(table.is_assignable(number, object));
    assert!(!table.is_assignable(number, int));
    let wider = table.union(&[int, float, text]);
    assert!(table.is_assignable(number, wider));
}

#[test]
fn functions_and_classes_go_only_where_they_are_themselves() {
    let mut builtins = builtins();
    let [object, int, _, float, _, _, _] = instances(&mut builtins);
    let table = &mut builtins.table;
    let to_int = table.intern(Type::Function(Signature::new(Vec::new(), int)));
    let to_float = table.intern(Type::Function(Signature::new(Vec::new(), float)));
    let int_class = table.intern(Type::ClassObject(builtins.int));
    assert!(!table.is_assignable(to_int, to_float));
    assert!(!table.is_assignable(int_class, int));
    assert!(table.is_assignable(to_int, object));
}

#[test]
fn a_union_is_flat_without_repeats_never_or_derived_members() {
    let mut builtins = builtins();
    let [_, int, boolean, float, _, text, none] = instances(&mut builtins);
    let table = &mut builtins.table;
    let never = table.intern(Type::Never);
    let inner = table.union(&[float, none]);
    let union = table.union(&[int, inner, float, never, boolean, int]);
    assert_eq!(table.get(union), &Type::Union(vec![int, float, none]));
    assert_eq!(table.union(&[boolean, int]), int);
    assert_eq!(table.union(&[text]), text);
    assert_eq!(table.union(&[never]), never);
    assert_eq!(table.union(&[]), never);
    let error = table.intern(Type::Error);
    assert_eq!(table.union(&[int, error]), error);
}

#[test]
fn a_join_takes_the_wider_of_two_types_or_their_union() {
    let mut builtins = builtins();
    let [_, int, boolean, float, _, text, _] = instances(&mut builtins);
    let table = &mut builtins.table;
    assert_eq!(table.join(int, float), float);
    assert_eq!(table.join(float, boolean), float);
    assert_eq!(table.join(boolean, int), int);
    let either = table.join(int, text);
    assert_eq!(table.get(either), &Type::Union(vec![int, text]));
}

proptest! {
    #[test]
    fn a_union_holds_each_member_and_is_the_same_set_in_any_order(
        chosen in proptest::collection::vec(0..7usize, 1..6)
    ) {
        let mut builtins = builtins();
        let all = instances(&mut builtins);
        let members: Vec<TypeId> = chosen.iter().map(|&index| all[index]).collect();
        let table = &mut builtins.table;
        let union = table.union(&members);
        let backwards: Vec<TypeId> = members.iter().rev().copied().collect();
        let reversed = table.union(&backwards);
        for &member in &members {
            prop_assert!(table.is_assignable(member, union));
        }
        prop_assert!(table.is_assignable(union, reversed));
        prop_assert!(table.is_assignable(reversed, union));
    }
}

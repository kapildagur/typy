use crate::signature::{Parameter, ParameterKind, Signature};
use crate::tests::builtins;
use crate::types::{Type, TypeTable};

#[test]
fn a_type_is_interned_once_and_read_back() {
    let mut table = TypeTable::new();
    let object = table.add_class("object", None);
    let first = table.instance(object);
    assert_eq!(table.intern(Type::Instance(object)), first);
    assert_ne!(table.intern(Type::ClassObject(object)), first);
    assert_eq!(table.get(first), &Type::Instance(object));
    assert_eq!(table.class_of(first), Some(object));
    let class = table.intern(Type::ClassObject(object));
    assert_eq!(table.class_of(class), None);
    assert_eq!(table.class(object).name(), "object");
    assert_eq!(table.class(object).base(), None);
}

#[test]
fn a_method_is_found_on_the_class_or_the_nearest_class_it_derives_from() {
    let mut builtins = builtins();
    let int = builtins.of(builtins.int);
    let boolean = builtins.of(builtins.bool_);
    let add = Signature::new(
        vec![
            Parameter::new("self", ParameterKind::PositionalOnly, int, false),
            Parameter::new("value", ParameterKind::PositionalOnly, int, false),
        ],
        int,
    );
    let and = Signature::new(Vec::new(), boolean);
    let table = &mut builtins.table;
    table.add_method(builtins.int, "__add__", vec![add.clone()]);
    table.add_method(builtins.bool_, "__and__", vec![and.clone()]);
    assert_eq!(
        table.method(builtins.bool_, "__add__"),
        Some((builtins.int, [add].as_slice()))
    );
    assert_eq!(
        table.method(builtins.bool_, "__and__"),
        Some((builtins.bool_, [and].as_slice()))
    );
    assert_eq!(table.method(builtins.int, "__and__"), None);
    assert_eq!(table.class(builtins.int).own_method("__and__"), None);
}

#[test]
fn a_parameter_and_a_signature_give_back_their_parts() {
    let mut builtins = builtins();
    let text = builtins.of(builtins.str_);
    let none = builtins.of(builtins.none);
    let parameter = Parameter::new("sep", ParameterKind::KeywordOnly, text, true);
    assert_eq!(
        (
            parameter.name(),
            parameter.kind(),
            parameter.ty(),
            parameter.has_default()
        ),
        ("sep", ParameterKind::KeywordOnly, text, true)
    );
    let signature = Signature::new(vec![parameter.clone()], none);
    assert_eq!(signature.parameters(), [parameter]);
    assert_eq!(signature.returns(), none);
}

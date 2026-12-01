use super::TableKind;

#[test]
fn each_kind_has_cpython_s_name_and_only_the_module_and_a_class_are_not_function_like() {
    for (kind, name, function_like) in [
        (TableKind::Module, "MODULE", false),
        (TableKind::Class, "CLASS", false),
        (TableKind::Function, "FUNCTION", true),
        (TableKind::Annotation, "ANNOTATION", true),
        (TableKind::TypeAlias, "TYPE_ALIAS", true),
        (TableKind::TypeParameters, "TYPE_PARAMETERS", true),
        (TableKind::TypeVariable, "TYPE_VARIABLE", true),
    ] {
        assert_eq!(kind.name(), name);
        assert_eq!(kind.is_function_like(), function_like, "{name}");
    }
}

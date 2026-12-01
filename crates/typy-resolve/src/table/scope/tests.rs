use super::Scope;

#[test]
fn each_scope_has_cpython_s_name() {
    for (scope, name) in [
        (Scope::Local, "LOCAL"),
        (Scope::GlobalExplicit, "GLOBAL_EXPLICIT"),
        (Scope::GlobalImplicit, "GLOBAL_IMPLICIT"),
        (Scope::Free, "FREE"),
        (Scope::Cell, "CELL"),
    ] {
        assert_eq!(scope.name(), name);
    }
}

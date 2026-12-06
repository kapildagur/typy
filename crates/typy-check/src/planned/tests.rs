use super::methods::METHODS;
use crate::builtins::Builtins;

#[test]
fn each_planned_method_is_of_a_class_the_stub_declares_without_it() {
    let builtins = Builtins::load().expect("the stub reads");
    for (class, name, _) in METHODS {
        let declared = builtins
            .class(class)
            .unwrap_or_else(|| panic!("the stub declares no class '{class}'"));
        assert!(
            builtins.types().method(declared, name).is_none(),
            "the stub declares {class}.{name}"
        );
    }
}

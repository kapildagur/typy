use std::borrow::Cow;

use proptest::prelude::*;

use super::mangle;

#[test]
fn a_private_name_takes_the_class_name_without_its_leading_underscores() {
    for (class_name, name, mangled) in [
        ("C", "__x", "_C__x"),
        ("C", "__x_", "_C__x_"),
        ("C", "___x", "_C___x"),
        ("_C", "__a", "_C__a"),
        ("__C", "__a", "_C__a"),
        ("C_", "__x", "_C___x"),
        ("C", "__x1", "_C__x1"),
        ("\u{c9}t\u{e9}", "__x", "_\u{c9}t\u{e9}__x"),
        ("C", "__\u{e9}", "_C__\u{e9}"),
    ] {
        assert_eq!(mangle(class_name, name), mangled, "{class_name:?} {name:?}");
    }
}

#[test]
fn a_name_that_is_not_private_is_kept_as_it_is() {
    for (class_name, name) in [
        ("C", "x"),
        ("C", "_x"),
        ("C", "x__"),
        ("C", "_"),
        // A name that ends with `__`, the three shortest included.
        ("C", "__"),
        ("C", "___"),
        ("C", "__x__"),
        ("C", "__init__"),
        // The module of `import __p.q`, which a package holds.
        ("C", "__p.q"),
        ("C", "__p.__q"),
        // A class named only with underscores mangles nothing.
        ("_", "__x"),
        ("__", "__x"),
        ("___", "__x"),
        ("", "__x"),
    ] {
        let kept = mangle(class_name, name);
        assert!(
            matches!(kept, Cow::Borrowed(text) if text == name),
            "{class_name:?} {name:?} gave {kept:?}"
        );
    }
}

/// An identifier as the parser gives it, after NFKC, with a share of leading and trailing
/// underscores high enough to reach every rule.
fn identifier() -> impl Strategy<Value = String> {
    "_{0,3}[a-zA-Z\u{e9}\u{4e2d}][_a-zA-Z0-9\u{e9}\u{4e2d}]{0,4}_{0,3}"
}

proptest! {
    #[test]
    fn mangling_a_mangled_name_changes_nothing(class_name in identifier(), name in identifier()) {
        let once = mangle(&class_name, &name).into_owned();
        prop_assert_eq!(mangle(&class_name, &once), once.as_str());
    }

    #[test]
    fn a_name_is_kept_or_ends_the_mangled_name(class_name in identifier(), name in identifier()) {
        let mangled = mangle(&class_name, &name);
        prop_assert!(mangled == name.as_str() || mangled.ends_with(name.as_str()));
    }
}

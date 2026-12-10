use typy_diagnostics::Code;

use super::Builtins;
use super::read::read;
use crate::tests::stub;

/// Returns the message of the internal error the reader gives for `text`.
fn refusal(text: &str) -> String {
    let error = read(text).expect_err("a stub the reader refuses");
    assert_eq!(error.code(), Code::INTERNAL);
    assert_eq!(error.span(), 0..0);
    error.message().to_owned()
}

#[test]
fn the_stub_typy_ships_declares_the_classes_and_functions_of_its_release() {
    let builtins = Builtins::load().expect("the shipped stub");
    for name in ["object", "int", "str", "NoneType"] {
        assert!(builtins.class(name).is_some(), "{name}");
    }
    let print = builtins.function("print").expect("print");
    assert_eq!(
        builtins.types().display_signature(&print[0]),
        "(*values: object, sep: str | None = ..., end: str | None = ...) -> None"
    );
    assert_eq!(builtins.function("sorted"), None);
    assert_eq!(builtins.class("list"), None);
}

#[test]
fn a_planned_declaration_is_kept_apart_with_its_release_and_its_result_unread() {
    let builtins = stub(
        "class str: ...\n\
         class int:\n    \
             @overload\n    \
             def __add__(self, value: int, /) -> int: ...\n    \
             @overload\n    \
             @planned(\"0.5\")\n    \
             def __add__(self, value: str, /) -> str: ...\n    \
             @planned(\"0.6\")\n    \
             def __truediv__(self, value: int, /) -> float: ...\n\
         @overload\n\
         def f(x: int, /) -> int: ...\n\
         @overload\n\
         @planned(\"0.7\")\n\
         def f(x: str, /) -> float: ...\n",
    );
    let int = builtins.class("int").expect("int");
    let types = builtins.types();
    let (_, add) = types.method(int, "__add__").expect("__add__");
    assert_eq!(add.len(), 1);
    let planned = builtins.planned_method(int, "__add__");
    assert_eq!(planned.len(), 1);
    assert_eq!(planned[0].release, "0.5");
    assert_eq!(
        types.display_signature(&planned[0].signature),
        "(self: int, value: str, /) -> Never"
    );
    assert_eq!(types.method(int, "__truediv__"), None);
    assert_eq!(
        builtins.planned_method(int, "__truediv__")[0].release,
        "0.6"
    );
    assert_eq!(builtins.function("f").map(<[_]>::len), Some(1));
    assert_eq!(builtins.planned_function("f")[0].release, "0.7");
    assert!(builtins.planned_function("g").is_empty());
    assert!(builtins.planned_method(int, "__sub__").is_empty());
}

#[test]
fn the_stub_typy_ships_plans_str_formatting_and_min_of_an_iterable() {
    let builtins = Builtins::load().expect("the shipped stub");
    let str_class = builtins.class("str").expect("str");
    assert_eq!(
        builtins.planned_method(str_class, "__mod__")[0].release,
        "0.7"
    );
    assert_eq!(builtins.function("min").map(<[_]>::len), Some(2));
    let releases: Vec<&str> = builtins
        .planned_function("min")
        .iter()
        .map(|planned| planned.release.as_str())
        .collect();
    assert_eq!(releases, ["0.5", "0.6", "0.6"]);
}

#[test]
fn a_class_derives_from_object_or_from_the_class_it_names() {
    let builtins = stub("class int:\n    pass\n\nclass bool(int):\n    pass\n");
    let types = builtins.types();
    let [object, int, boolean] =
        ["object", "int", "bool"].map(|name| builtins.class(name).expect("a class"));
    assert_eq!(types.class(object).base(), None);
    assert_eq!(types.class(int).base(), Some(object));
    assert_eq!(types.class(boolean).base(), Some(int));
}

#[test]
fn the_numbers_the_stub_holds_are_promoted_as_adr_0015_promotes_them() {
    let builtins = stub("class int: ...\nclass float: ...\nclass complex: ...\n");
    let mut types = builtins.types().clone();
    let [int, float, complex] = ["int", "float", "complex"]
        .map(|name| types.instance(builtins.class(name).expect("a class")));
    assert!(types.is_assignable(int, float));
    assert!(types.is_assignable(int, complex));
    assert!(types.is_assignable(float, complex));
    assert!(!types.is_assignable(float, int));
}

#[test]
fn self_cls_defaults_and_each_kind_of_parameter_are_read() {
    let builtins = stub(
        "class int:\n    \
         \"\"\"An integer.\"\"\"\n    \
         def __new__(cls, x: int = ..., /) -> int: ...\n    \
         def bit_count(self) -> int: ...\n\n\
         def f(a: int, /, b: int, c: int = 0, *rest: int, d: int, e: int = 1) -> None: ...\n",
    );
    let int = builtins.class("int").expect("int");
    let types = builtins.types();
    let (_, new) = types.method(int, "__new__").expect("__new__");
    assert_eq!(
        types.display_signature(&new[0]),
        "(cls: type[int], x: int = ..., /) -> int"
    );
    let f = builtins.function("f").expect("f");
    assert_eq!(
        types.display_signature(&f[0]),
        "(a: int, /, b: int, c: int = ..., *rest: int, d: int, e: int = ...) -> None"
    );
}

#[test]
fn overloads_keep_their_order() {
    let builtins = stub(
        "from typing import overload\n\n\
         class int: ...\n\n\
         @overload\ndef abs(x: int, /) -> int: ...\n\
         @overload\ndef abs(x: None, /) -> None: ...\n",
    );
    let overloads = builtins.function("abs").expect("abs");
    let written: Vec<String> = overloads
        .iter()
        .map(|signature| builtins.types().display_signature(signature))
        .collect();
    assert_eq!(written, ["(x: int, /) -> int", "(x: None, /) -> None"]);
}

/// Each stub the reader refuses, and what its message says of the reason.
const REFUSALS: [(&str, &str); 37] = [
    (
        "class object\n",
        "line 1 of the built-ins' stub: expected ':'",
    ),
    (
        "x = 1\0\n",
        "line 1 of the built-ins' stub: source code cannot contain null bytes",
    ),
    (
        "class object:\n    pass\nx = 1\n",
        "line 3 of the built-ins' stub: a statement a stub does not hold",
    ),
    (
        "class object:\n    pass\nclass object:\n    pass\n",
        "a class declared twice",
    ),
    ("class int:\n    pass\n", "a class declared before object"),
    (
        "class object:\n    pass\nclass int(str):\n    pass\n",
        "a base the stub has not declared",
    ),
    (
        "class object:\n    pass\nclass int(object, object):\n    pass\n",
        "a base that is not one class",
    ),
    (
        "class object:\n    pass\nclass int(metaclass=object):\n    pass\n",
        "keywords, decorators or type parameters",
    ),
    (
        "class object:\n    x = 1\n",
        "a statement a class of a stub does not hold",
    ),
    (
        "class object:\n    def f() -> None: ...\n",
        "a method without self or cls",
    ),
    (
        "class object:\n    def f(this) -> None: ...\n",
        "a parameter without an annotation",
    ),
    (
        "def f(x) -> None: ...\n",
        "a parameter without an annotation",
    ),
    (
        "def f(*x) -> None: ...\n",
        "a parameter without an annotation",
    ),
    (
        "def f(*, x) -> None: ...\n",
        "a parameter without an annotation",
    ),
    (
        "def f(**x: int) -> None: ...\n",
        "a **kwargs parameter or type parameters",
    ),
    (
        "def f[T]() -> None: ...\n",
        "a **kwargs parameter or type parameters",
    ),
    ("def f(): ...\n", "a function without a return annotation"),
    (
        "def f() -> int: ...\n",
        "an annotation that names no class of the stub",
    ),
    (
        "@staticmethod\ndef f() -> None: ...\n",
        "decorators other than @overload, @planned(\"RELEASE\") or both in that order",
    ),
    (
        "class object: ...\ndef f() -> object: ...\ndef f() -> object: ...\n",
        "a name defined twice without @overload",
    ),
    (
        "class object: ...\n@overload\ndef f() -> object: ...\ndef f() -> object: ...\n",
        "a name defined twice without @overload",
    ),
    ("from os import path\n", "a statement a stub does not hold"),
    ("len\n", "a statement a stub does not hold"),
    (
        "class object:\n    pass\n@final\nclass int:\n    pass\n",
        "keywords, decorators or type parameters",
    ),
    (
        "class object:\n    pass\nclass box[T]:\n    pass\n",
        "keywords, decorators or type parameters",
    ),
    (
        "class object:\n    len\n",
        "a statement a class of a stub does not hold",
    ),
    (
        "class object:\n    @staticmethod\n    def f(self) -> object: ...\n",
        "decorators other than @overload",
    ),
    (
        "class object:\n    def f(self) -> object: ...\n    def f(self) -> object: ...\n",
        "a name defined twice without @overload",
    ),
    (
        "@planned(\"0.5\")\n@overload\ndef f() -> None: ...\n",
        "decorators other than @overload",
    ),
    (
        "@planned(5)\ndef f() -> None: ...\n",
        "decorators other than @overload",
    ),
    (
        "@overload\n@staticmethod\ndef f() -> None: ...\n",
        "decorators other than @overload",
    ),
    (
        "@planned(\"0.5\", \"0.6\")\ndef f() -> None: ...\n",
        "decorators other than @overload",
    ),
    (
        "@planned(release=\"0.5\")\ndef f() -> None: ...\n",
        "decorators other than @overload",
    ),
    (
        "@later(\"0.5\")\ndef f() -> None: ...\n",
        "decorators other than @overload",
    ),
    (
        "@typing.planned(\"0.5\")\ndef f() -> None: ...\n",
        "decorators other than @overload",
    ),
    (
        "@planned(\"0.5\")\ndef f(x: float) -> float: ...\n",
        "an annotation that names no class of the stub",
    ),
    (
        "class object: ...\n@planned(\"0.5\")\ndef f() -> object: ...\n",
        "line 1 of the built-ins' stub: 'f' is planned without an overload TyPy runs",
    ),
];

#[test]
fn each_thing_a_stub_does_not_hold_is_an_internal_error_at_its_line() {
    for (text, expected) in REFUSALS {
        let message = refusal(text);
        assert!(message.starts_with("internal error: "), "{message}");
        assert!(message.ends_with("; please report it"), "{message}");
        assert!(message.contains(expected), "{text:?}: {message}");
    }
}

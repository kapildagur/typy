use crate::signature::{Parameter, ParameterKind, Signature};
use crate::tests::builtins;
use crate::types::Type;

#[test]
fn each_type_is_written_as_python_writes_it() {
    let mut builtins = builtins();
    let int = builtins.of(builtins.int);
    let none = builtins.of(builtins.none);
    let text = builtins.of(builtins.str_);
    let table = &mut builtins.table;
    let optional = table.union(&[int, none]);
    let class = table.intern(Type::ClassObject(builtins.int));
    let never = table.intern(Type::Never);
    let error = table.intern(Type::Error);
    let function = table.intern(Type::Function(Signature::new(
        vec![Parameter::new(
            "x",
            ParameterKind::PositionalOrKeyword,
            int,
            false,
        )],
        text,
    )));
    let written: Vec<String> = [int, none, optional, class, never, error, function]
        .map(|id| table.display(id))
        .into();
    assert_eq!(
        written,
        [
            "int",
            "None",
            "int | None",
            "type[int]",
            "Never",
            "<error>",
            "def (x: int) -> str"
        ]
    );
}

#[test]
fn a_signature_marks_positional_only_and_keyword_only_parameters() {
    let mut builtins = builtins();
    let int = builtins.of(builtins.int);
    let text = builtins.of(builtins.str_);
    let none = builtins.of(builtins.none);
    let parameter = |name: &str, kind, has_default| Parameter::new(name, kind, int, has_default);
    let print = Signature::new(
        vec![
            Parameter::new("values", ParameterKind::VarPositional, int, false),
            Parameter::new("sep", ParameterKind::KeywordOnly, text, true),
            Parameter::new("end", ParameterKind::KeywordOnly, text, true),
        ],
        none,
    );
    let range = Signature::new(
        vec![
            parameter("start", ParameterKind::PositionalOnly, false),
            parameter("stop", ParameterKind::PositionalOnly, false),
            parameter("step", ParameterKind::PositionalOrKeyword, true),
            parameter("strict", ParameterKind::KeywordOnly, true),
        ],
        none,
    );
    let only = Signature::new(
        vec![parameter("x", ParameterKind::PositionalOnly, false)],
        int,
    );
    let table = &builtins.table;
    assert_eq!(
        table.display_signature(&print),
        "(*values: int, sep: str = ..., end: str = ...) -> None"
    );
    assert_eq!(
        table.display_signature(&range),
        "(start: int, stop: int, /, step: int = ..., *, strict: int = ...) -> None"
    );
    assert_eq!(table.display_signature(&only), "(x: int, /) -> int");
}

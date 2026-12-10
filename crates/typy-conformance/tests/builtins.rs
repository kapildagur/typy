//! Every name of Python's built-ins, as CPython 3.15 lists them, is one TyPy implements,
//! one it refuses as planned with the release that plans it (DIA-12), or one OI-20 leaves
//! unsettled; none is refused as a name Python does not define.

mod support;

use std::fs;
use std::process::Command;

use typy_diagnostics::Code;
use typy_driver::{Request, Stage, run};

/// The built-ins the stub declares, which a later release lets a program use as values.
const DECLARED: [&str; 14] = [
    "print", "abs", "chr", "len", "min", "max", "ord", "repr", "int", "bool", "float", "str",
    "object", "range",
];

/// The built-ins whose meaning in a compiled program OI-20 leaves unsettled.
const UNSETTLED: [&str; 8] = [
    "breakpoint",
    "help",
    "copyright",
    "credits",
    "license",
    "eval",
    "exec",
    "compile",
];

#[test]
fn every_built_in_name_is_implemented_or_refused_as_planned() {
    let python = support::settings(&support::root(), &support::root(), false).python;
    let listed = Command::new(&python)
        .args([
            "-I",
            "-c",
            "import builtins; print(*dir(builtins), sep='\\n')",
        ])
        .output()
        .expect("CPython runs");
    let names = String::from_utf8(listed.stdout).expect("names are text");
    let folder = tempfile::tempdir().expect("a folder");
    let mut problems = Vec::new();
    for name in names.lines() {
        let known = ["True", "False", "None"].contains(&name)
            || DECLARED.contains(&name)
            || UNSETTLED.contains(&name);
        if name.starts_with('_') || known {
            continue;
        }
        let source = folder.path().join("name.py");
        fs::write(&source, format!("{name}\n")).expect("a source");
        let outcome = run(&Request::new(&source, Stage::Check));
        let planned = outcome.diagnostics().iter().any(|diagnostic| {
            diagnostic.code() == Code::PLANNED
                && diagnostic
                    .message()
                    .starts_with(&format!("the built-in '{name}' is planned for TyPy "))
        });
        if !planned {
            let given: Vec<&str> = outcome
                .diagnostics()
                .iter()
                .map(typy_diagnostics::Diagnostic::message)
                .collect();
            problems.push(format!("{name}: {given:?}"));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

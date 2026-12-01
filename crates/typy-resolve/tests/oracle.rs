//! Compares the resolver with CPython 3.15 (RES-01, RES-03).
//!
//! These tests run CPython: `TYPY_ORACLE_PYTHON` names it, `python3.15` by default, as the
//! development container provides, and `TYPY_ORACLE_CORPUS` names the directory of
//! CPython's sources. `make test-int` runs them.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use typy_resolve::{Flags, Scope, TableKind, mangle};

/// The CPython the resolver follows.
fn python() -> String {
    std::env::var("TYPY_ORACLE_PYTHON").unwrap_or_else(|_| "python3.15".to_owned())
}

/// Runs an oracle script with `input` as JSON on its standard input and returns its JSON
/// output.
fn ask_cpython(script: &str, input: &serde_json::Value) -> serde_json::Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/oracle")
        .join(script);
    let mut child = Command::new(python())
        .arg(path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap_or_else(|error| panic!("cannot run {}: {error}; set TYPY_ORACLE_PYTHON", python()));
    serde_json::to_writer(child.stdin.take().expect("piped stdin"), input)
        .expect("the input is written");
    let output = child.wait_with_output().expect("the oracle ends");
    assert!(output.status.success(), "the oracle script {script} failed");
    serde_json::from_slice(&output.stdout).expect("a JSON answer")
}

/// Runs an oracle script with `arguments` and `environment`, `input` on its standard input,
/// and returns its JSON lines.
fn cpython_lines(
    script: &str,
    arguments: &[&str],
    environment: &[(&str, &str)],
    input: &str,
) -> Vec<serde_json::Value> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/oracle")
        .join(script);
    let mut child = Command::new(python())
        .arg(path)
        .args(arguments)
        .envs(environment.iter().copied())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap_or_else(|error| panic!("cannot run {}: {error}; set TYPY_ORACLE_PYTHON", python()));
    child
        .stdin
        .take()
        .expect("piped stdin")
        .write_all(input.as_bytes())
        .expect("the input is written");
    let output = child.wait_with_output().expect("the oracle ends");
    assert!(output.status.success(), "the oracle script {script} failed");
    String::from_utf8(output.stdout)
        .expect("UTF-8 output")
        .lines()
        .map(|line| serde_json::from_str(line).expect("a JSON line"))
        .collect()
}

/// Returns the directory of CPython's standard library in its sources.
fn cpython_lib() -> String {
    let corpus = std::env::var("TYPY_ORACLE_CORPUS")
        .expect("TYPY_ORACLE_CORPUS names the directory of CPython's sources; run `make test-int`");
    format!("{corpus}/Lib")
}

/// Returns identifiers made of the characters that reach each rule of mangling: leading
/// and trailing underscores, ASCII, a Latin and a CJK letter, and a digit after the first
/// character. A linear congruential generator gives the same names on every run.
fn identifiers(count: usize, seed: u64) -> Vec<String> {
    const FIRST: [char; 6] = ['_', 'a', 'Z', '\u{e9}', '\u{4e2d}', '_'];
    const REST: [char; 7] = ['_', 'b', 'Y', '1', '\u{e9}', '\u{4e2d}', '_'];
    let mut state = seed;
    let mut next = move |bound: usize| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(state >> 33).expect("31 bits") % bound
    };
    (0..count)
        .map(|_| {
            let length = 1 + next(7);
            (0..length)
                .map(|position| {
                    if position == 0 {
                        FIRST[next(FIRST.len())]
                    } else {
                        REST[next(REST.len())]
                    }
                })
                .collect()
        })
        .collect()
}

#[test]
fn names_are_mangled_as_cpython_mangles_them() {
    let classes = identifiers(40, 7);
    let names = identifiers(50, 11);
    let mut pairs: Vec<(String, String)> = Vec::new();
    for (index, class_name) in classes.iter().enumerate() {
        for name in &names {
            pairs.push((class_name.clone(), name.clone()));
        }
        // The module of a package, whose name holds a dot.
        let module = format!("{}.{}", names[index], names[index + 1]);
        pairs.push((class_name.clone(), module));
    }
    for class_name in ["_", "__", "___", "C", "_C", "__C", "C_"] {
        for name in [
            "__x", "__", "___", "__x__", "__x_", "___x", "_x", "x", "__p.q",
        ] {
            pairs.push((class_name.to_owned(), name.to_owned()));
        }
    }
    let answers = ask_cpython("cpython_mangle.py", &serde_json::json!(pairs));
    let answers = answers.as_array().expect("a JSON list");
    assert_eq!(answers.len(), pairs.len());
    let mismatches: Vec<String> = pairs
        .iter()
        .zip(answers)
        .filter(|((class_name, name), cpython)| {
            cpython.as_str() != Some(mangle(class_name, name).as_ref())
        })
        .map(|((class_name, name), cpython)| {
            format!(
                "class {class_name:?}, name {name:?}: resolver {:?}, CPython {cpython}",
                mangle(class_name, name)
            )
        })
        .collect();
    assert!(
        mismatches.is_empty(),
        "{} of {} pairs differ:\n{}",
        mismatches.len(),
        pairs.len(),
        mismatches.join("\n")
    );
}

#[test]
fn flags_and_scopes_are_cpython_s() {
    let constants = ask_cpython("cpython_constants.py", &serde_json::json!(null));
    let ours = [
        Flags::DEF_GLOBAL,
        Flags::DEF_LOCAL,
        Flags::DEF_PARAM,
        Flags::DEF_NONLOCAL,
        Flags::USE,
        Flags::DEF_FREE_CLASS,
        Flags::DEF_IMPORT,
        Flags::DEF_ANNOT,
        Flags::DEF_COMP_ITER,
        Flags::DEF_TYPE_PARAM,
        Flags::DEF_COMP_CELL,
    ];
    let ours: serde_json::Map<String, serde_json::Value> = ours
        .iter()
        .map(|flag| (flag.to_string(), serde_json::json!(flag.bits())))
        .collect();
    assert_eq!(serde_json::Value::Object(ours), constants["flags"]);
    assert_eq!(
        serde_json::json!(Flags::DEF_BOUND.bits()),
        constants["def_bound"]
    );
    let scopes = [
        Scope::Local,
        Scope::GlobalExplicit,
        Scope::GlobalImplicit,
        Scope::Free,
        Scope::Cell,
    ]
    .map(Scope::name);
    assert_eq!(serde_json::json!(scopes), constants["scopes"]);
}

#[test]
fn table_kinds_are_cpython_s() {
    let constants = ask_cpython("cpython_constants.py", &serde_json::json!(null));
    // In the order of CPython's values, `TYPE_FUNCTION` first.
    let kinds = [
        TableKind::Function,
        TableKind::Class,
        TableKind::Module,
        TableKind::Annotation,
        TableKind::TypeAlias,
        TableKind::TypeParameters,
        TableKind::TypeVariable,
    ]
    .map(TableKind::name);
    assert_eq!(serde_json::json!(kinds), constants["kinds"]);
}

#[test]
fn the_table_oracle_reads_flag_words_as_cpython_s_predicates_do() {
    let lib = cpython_lib();
    for (arguments, minimum) in [
        (vec!["--check", "--cases"], 150),
        (vec!["--check", lib.as_str()], 2_000),
    ] {
        let records = cpython_lines("cpython_symtable.py", &arguments, &[], "");
        let dumped: Vec<&serde_json::Value> = records
            .iter()
            .filter(|record| record.get("hash").is_some())
            .collect();
        assert!(
            dumped.len() >= minimum,
            "{arguments:?}: {} sources dumped, expected {minimum} or more",
            dumped.len()
        );
        let found: Vec<String> = dumped
            .iter()
            .flat_map(|record| {
                record["disagreements"]
                    .as_array()
                    .expect("the disagreements of a checked source")
                    .iter()
                    .map(move |place| format!("{}: {place}", record["path"]))
            })
            .collect();
        assert!(
            found.is_empty(),
            "{} disagreements:\n{}",
            found.len(),
            found.join("\n")
        );
    }
}

#[test]
fn the_table_oracle_dumps_alike_under_any_hash_seed() {
    let dumps = ["0", "4242"].map(|seed| {
        cpython_lines(
            "cpython_symtable.py",
            &["--full", "--cases"],
            &[("PYTHONHASHSEED", seed)],
            "",
        )
    });
    assert_eq!(dumps[0].len(), 150);
    assert_eq!(dumps[0], dumps[1]);
}

#[test]
fn the_table_oracle_drops_a_load_of_debug_and_keeps_its_declaration() {
    let dump = |source: &str| {
        let records = cpython_lines("cpython_symtable.py", &["--stdin"], &[], source);
        records[0]["dump"].as_str().expect("a dump").to_owned()
    };
    assert_eq!(
        dump("print(__debug__)\n"),
        "MODULE 'top' @0\n  'print' GLOBAL_IMPLICIT USE\n"
    );
    let declared = dump("def f():\n    global __debug__\n    print(__debug__)\n");
    assert_eq!(
        declared
            .matches("'__debug__' GLOBAL_EXPLICIT DEF_GLOBAL\n")
            .count(),
        2
    );
    assert!(!declared.contains("'__debug__' GLOBAL_EXPLICIT DEF_GLOBAL|USE"));
}

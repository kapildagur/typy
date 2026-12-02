//! Compares the resolver with CPython 3.15 (RES-01 to RES-06).
//!
//! These tests run CPython: `TYPY_ORACLE_PYTHON` names it, `python3.15` by default, as the
//! development container provides, and `TYPY_ORACLE_CORPUS` names the directory of
//! CPython's sources. `make test-int` runs them.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use typy_lexer::Source;
use typy_parser::{ParseOptions, parse_module};
use typy_resolve::{Flags, Scope, SymbolTable, Table, TableKind, mangle, resolve_module};

#[path = "support/dump.rs"]
mod dump;
#[path = "support/error_cases.rs"]
#[expect(
    dead_code,
    reason = "the oracle checks the table and runs none of its assertions"
)]
mod error_cases;
#[path = "support/place.rs"]
mod place;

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

/// Returns the 64-bit FNV-1a hash of the UTF-8 bytes of `text`, in hex, as the table
/// oracle hashes a dump.
fn fnv1a(text: &str) -> String {
    let mut value: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.bytes() {
        value = (value ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
    }
    format!("{value:016x}")
}

/// Returns the tables of `text` after parsing and resolving, or the first error.
fn resolved(text: &str) -> Result<SymbolTable, typy_parser::SyntaxError> {
    let source = Source::new(text).expect("a source the oracle did not skip");
    let module = parse_module(&source, ParseOptions::default())?.into_module();
    resolve_module(&module, &source)
}

/// Returns a report as the oracles write an error: its class, message, line, offset, end
/// line and end offset, the place four nulls when there is none.
fn report_json((class, message, at): &error_cases::Report) -> serde_json::Value {
    let place = at.map_or([None; 4], |place| place.map(Some));
    serde_json::json!([class, message, place[0], place[1], place[2], place[3]])
}

/// Returns what the resolver gives for `text` in the form of the table oracle's record:
/// the hash of the dump of its tables, or its error with its class, message and place.
fn resolver_record(text: &str) -> serde_json::Value {
    match resolved(text) {
        Ok(tables) => serde_json::json!({ "hash": fnv1a(&dump::dump(&tables, text)) }),
        Err(error) => {
            serde_json::json!({ "error": report_json(&error_cases::report(text, &error)) })
        }
    }
}

/// Returns the text of the file at `path`, decoded as the table oracle decodes it.
fn file_text(path: &str) -> String {
    let bytes = std::fs::read(path).unwrap_or_else(|error| panic!("{path}: {error}"));
    let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes);
    String::from_utf8(bytes.to_vec()).expect("a file the oracle decoded")
}

/// Returns the first line where `actual` departs from `expected`, with the line before.
fn first_difference(expected: &str, actual: &str) -> String {
    let expected: Vec<&str> = expected.lines().collect();
    let actual: Vec<&str> = actual.lines().collect();
    let index = expected
        .iter()
        .zip(&actual)
        .position(|(left, right)| left != right)
        .unwrap_or_else(|| expected.len().min(actual.len()));
    let line =
        |lines: &[&str], index: usize| lines.get(index).copied().unwrap_or("<end>").to_owned();
    format!(
        "after {:?}: CPython {:?}, resolver {:?}",
        index
            .checked_sub(1)
            .map_or_else(String::new, |before| line(&expected, before)),
        line(&expected, index),
        line(&actual, index)
    )
}

/// Compares the resolver with each record the table oracle writes for `arguments`, which
/// are at least `minimum`, and returns a line for each source whose result differs: its
/// first differing line for a dump, or both results.
fn table_differences(arguments: &[&str], minimum: usize) -> Vec<String> {
    let records = cpython_lines("cpython_symtable.py", arguments, &[], "");
    let compared: Vec<&serde_json::Value> = records
        .iter()
        .filter(|record| record.get("hash").is_some() || record.get("error").is_some())
        .collect();
    assert!(
        compared.len() >= minimum,
        "{arguments:?}: {} sources compared, expected {minimum} or more",
        compared.len()
    );
    let mut found = Vec::new();
    for record in compared {
        let path = record["path"].as_str().expect("a path");
        let text = record["source"]
            .as_str()
            .map_or_else(|| file_text(path), str::to_owned);
        let ours = resolver_record(&text);
        let theirs = record.get("hash").map_or_else(
            || serde_json::json!({ "error": record["error"] }),
            |hash| serde_json::json!({ "hash": hash }),
        );
        if ours == theirs {
            continue;
        }
        let detail = if theirs.get("hash").is_some() && ours.get("hash").is_some() {
            let full = cpython_lines("cpython_symtable.py", &["--stdin"], &[], &text);
            let expected = full[0]["dump"].as_str().expect("a dump");
            let actual = dump::dump(&resolved(&text).expect("tables"), &text);
            first_difference(expected, &actual)
        } else {
            format!("CPython {theirs}, resolver {ours}")
        };
        found.push(format!("{path}: {detail}"));
    }
    found
}

#[test]
fn tables_are_cpython_s_for_the_cases_and_every_file_of_lib() {
    let mut found = table_differences(&["--cases"], 150);
    found.extend(table_differences(&[cpython_lib().as_str()], 2_000));
    assert!(
        found.is_empty(),
        "{} sources differ:\n{}",
        found.len(),
        found.join("\n")
    );
}

#[test]
fn the_error_table_is_what_cpython_s_compiler_reports() {
    let errors = error_cases::ERRORS.iter().copied().flatten();
    let accepted = error_cases::ACCEPTED.iter().copied().flatten();
    let mut cases: Vec<(&str, &str, serde_json::Value)> = errors
        .map(|case| (case.0, case.1, report_json(&error_cases::expected(case))))
        .collect();
    cases.extend(accepted.map(|&(name, source)| (name, source, serde_json::Value::Null)));
    let sources: Vec<&str> = cases.iter().map(|&(_, source, _)| source).collect();
    let answers = ask_cpython("cpython_compile.py", &serde_json::json!(sources));
    let answers = answers.as_array().expect("a JSON list");
    assert_eq!(answers.len(), cases.len());
    let mismatches: Vec<String> = cases
        .iter()
        .zip(answers)
        .filter(|((_, _, table), cpython)| table != *cpython)
        .map(|((name, _, table), cpython)| format!("{name}: table {table}, CPython {cpython}"))
        .collect();
    assert!(
        mismatches.is_empty(),
        "{} of {} cases differ from CPython:\n{}",
        mismatches.len(),
        cases.len(),
        mismatches.join("\n")
    );
}

/// Compares `resolve_module` with each record the error oracle writes for `arguments`,
/// which compares `minimum` sources or more and finds `refusals` or more refused, and
/// returns a line for each source whose result differs.
fn error_differences(arguments: &[&str], minimum: usize, refusals: usize) -> Vec<String> {
    let records = cpython_lines("cpython_compile.py", arguments, &[], "");
    let compared: Vec<&serde_json::Value> = records
        .iter()
        .filter(|record| record.get("error").is_some())
        .collect();
    let refused = compared
        .iter()
        .filter(|record| !record["error"].is_null())
        .count();
    assert!(
        compared.len() >= minimum && refused >= refusals,
        "{arguments:?}: {} sources compared and {refused} refused, expected {minimum} and \
         {refusals} or more",
        compared.len()
    );
    compared
        .iter()
        .filter_map(|record| {
            let path = record["path"].as_str().expect("a path");
            let text = record["source"]
                .as_str()
                .map_or_else(|| file_text(path), str::to_owned);
            let ours = resolved(&text)
                .err()
                .map_or(serde_json::Value::Null, |error| {
                    report_json(&error_cases::report(&text, &error))
                });
            let theirs = &record["error"];
            (&ours != theirs).then(|| format!("{path}: CPython {theirs}, resolver {ours}"))
        })
        .collect()
}

#[test]
fn each_file_of_lib_gets_the_error_cpython_s_compiler_raises_or_none() {
    let found = error_differences(&[cpython_lib().as_str()], 2_000, 6);
    assert!(
        found.is_empty(),
        "{} files differ:\n{}",
        found.len(),
        found.join("\n")
    );
}

#[test]
fn each_snippet_of_lib_gets_the_error_cpython_s_compiler_raises_or_none() {
    let found = error_differences(&["--snippets", cpython_lib().as_str()], 40_000, 600);
    assert!(
        found.is_empty(),
        "{} snippets differ:\n{}",
        found.len(),
        found.join("\n")
    );
}

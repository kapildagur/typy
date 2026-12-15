//! Compares the parser with CPython 3.15's `ast.parse` and `compile` (SYN-01, SYN-03,
//! SYN-06).
//!
//! These tests run CPython: `TYPY_ORACLE_PYTHON` names it, `python3.15` by default, as the
//! development container provides. `make test-int` runs them.

#[path = "support/error_cases.rs"]
mod error_cases;
#[path = "support/place.rs"]
mod place;

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::Value;
use typy_lexer::Source;
use typy_parser::{ParseOptions, SyntaxError, parse_module};

/// The CPython the parser follows.
fn python() -> String {
    std::env::var("TYPY_ORACLE_PYTHON").unwrap_or_else(|_| "python3.15".to_owned())
}

fn crate_directory() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn oracle_script() -> PathBuf {
    crate_directory().join("tests/oracle/cpython_ast.py")
}

/// Returns the directory of CPython's standard library.
fn standard_library() -> PathBuf {
    let output = Command::new(python())
        .args([
            "-c",
            "import sysconfig; print(sysconfig.get_paths()['stdlib'])",
        ])
        .output()
        .unwrap_or_else(|error| panic!("cannot run {}: {error}; set TYPY_ORACLE_PYTHON", python()));
    assert!(output.status.success(), "{} failed", python());
    PathBuf::from(
        String::from_utf8(output.stdout)
            .expect("a UTF-8 path")
            .trim(),
    )
}

/// What the oracle reads from the files it is given.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Input {
    /// Each file, whole.
    Files,
    /// Each snippet of each file, as CPython's regression tests compile strings.
    Snippets,
}

/// Runs the oracle script on `paths` and calls `each` with its record of each file or
/// snippet.
fn cpython_records(
    paths: &[&Path],
    options: ParseOptions,
    input: Input,
    full: bool,
    mut each: impl FnMut(Value),
) {
    let mut command = Command::new(python());
    command.arg(oracle_script());
    if options.type_comments() {
        command.arg("--type-comments");
    }
    if input == Input::Snippets {
        command.arg("--snippets");
    }
    if full {
        command.arg("--full");
    }
    let mut child = command
        .args(paths)
        .stdout(Stdio::piped())
        .spawn()
        .unwrap_or_else(|error| panic!("cannot run {}: {error}; set TYPY_ORACLE_PYTHON", python()));
    let stdout = child.stdout.take().expect("piped stdout");
    for line in BufReader::new(stdout).lines() {
        each(serde_json::from_str(&line.expect("a line")).expect("a JSON line"));
    }
    assert!(
        child.wait().expect("the oracle ends").success(),
        "the oracle script failed"
    );
}

/// Returns whether the parser's error is CPython's: class, message and place.
fn same_error(source: &Source<'_>, error: &SyntaxError, expected: &Value) -> bool {
    let class = expected[0].as_str().unwrap_or_default();
    let message = expected[1].as_str().unwrap_or_default();
    let place = [2, 3, 4, 5].map(|index| expected[index].as_i64().unwrap_or(-1));
    error.class().name() == class
        && error.message() == message
        && place::same_place(source, error, place)
}

/// Returns what the parser gives for a file, in the oracle's terms: the dump of its tree
/// or its error.
fn parse(text: &str, options: ParseOptions) -> (Source<'_>, Result<String, SyntaxError>) {
    let source = Source::new(text).expect("a source within the limits");
    let result =
        parse_module(&source, options).map(|parsed| typy_parser::dump(parsed.module(), &source));
    (source, result)
}

/// Returns the first line where two dumps differ, with the lines before it.
fn first_difference(actual: &str, expected: &str) -> String {
    let actual: Vec<&str> = actual.lines().collect();
    let expected: Vec<&str> = expected.lines().collect();
    let index = actual
        .iter()
        .zip(&expected)
        .position(|(left, right)| left != right)
        .unwrap_or_else(|| actual.len().min(expected.len()));
    let context = expected
        .get(index.saturating_sub(6)..index)
        .unwrap_or_default()
        .join("\n");
    format!(
        "line {}\n{context}\n    parser:  {}\n    CPython: {}",
        index + 1,
        actual.get(index).unwrap_or(&"<end>"),
        expected.get(index).unwrap_or(&"<end>"),
    )
}

/// Returns CPython's full dump of a source: a snippet's text, sent to the oracle alone, or
/// the file at `path`.
fn cpython_dump(path: &Path, snippet: Option<&str>, options: ParseOptions) -> String {
    let Some(text) = snippet else {
        let mut expected = String::new();
        cpython_records(&[path], options, Input::Files, true, |full| {
            full["dump"]
                .as_str()
                .unwrap_or_default()
                .clone_into(&mut expected);
        });
        return expected;
    };
    let mut command = Command::new(python());
    command.arg(oracle_script()).args(["--full", "--stdin"]);
    if options.type_comments() {
        command.arg("--type-comments");
    }
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap_or_else(|error| panic!("cannot run {}: {error}; set TYPY_ORACLE_PYTHON", python()));
    child
        .stdin
        .take()
        .expect("piped stdin")
        .write_all(text.as_bytes())
        .expect("the snippet is written");
    let output = child.wait_with_output().expect("the oracle ends");
    let record: Value = serde_json::from_slice(&output.stdout).expect("a JSON line");
    record["dump"].as_str().unwrap_or_default().to_owned()
}

/// Describes how the parser differs from CPython on one file or snippet, or `None`.
fn difference(path: &Path, record: &Value, options: ParseOptions) -> Option<String> {
    let snippet = record.get("source").and_then(Value::as_str);
    let text = snippet.map_or_else(
        || std::fs::read_to_string(path).expect("a UTF-8 file the oracle read"),
        str::to_owned,
    );
    let (source, result) = parse(&text, options);
    match (result, record.get("error")) {
        (Ok(dump), None) => {
            if fnv1a(&dump) == record["hash"].as_str().unwrap_or_default() {
                return None;
            }
            Some(first_difference(
                &dump,
                &cpython_dump(path, snippet, options),
            ))
        }
        (Ok(_), Some(error)) => Some(format!("the parser accepts it; CPython raises {error}")),
        (Err(error), None) => Some(format!(
            "CPython parses it; the parser raises {error} at {:?}",
            place::cpython_place(&source, &error)
        )),
        (Err(error), Some(expected)) => (!same_error(&source, &error, expected)).then(|| {
            format!(
                "the parser raises {error} at {:?}; CPython raises {expected}",
                place::cpython_place(&source, &error)
            )
        }),
    }
}

/// Whether a file CPython refuses fails the test.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Corpus {
    /// The committed cases, which are all valid Python 3.15.
    Strict,
    /// Code written by others, which may hold files that are invalid on purpose.
    Found,
}

fn assert_agrees(
    roots: &[&Path],
    options: ParseOptions,
    corpus: Corpus,
    input: Input,
    minimum: usize,
) {
    let mut compared = 0;
    let mut failures = Vec::new();
    cpython_records(roots, options, input, false, |record| {
        let path = PathBuf::from(record["path"].as_str().expect("a path"));
        if corpus == Corpus::Strict
            && (record.get("skipped").is_some() || record.get("error").is_some())
        {
            failures.push(format!(
                "{}: CPython refuses a committed case: {record}",
                path.display()
            ));
            return;
        }
        if record.get("skipped").is_some() {
            return;
        }
        compared += 1;
        if let Some(difference) = difference(&path, &record, options) {
            failures.push(format!("{}: {difference}", path.display()));
        }
    });
    assert!(
        failures.is_empty(),
        "{} of {compared} sources differ from CPython:\n{}",
        failures.len(),
        failures
            .iter()
            .take(20)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
    assert!(
        compared >= minimum,
        "only {compared} sources were compared, expected {minimum} or more"
    );
}

#[test]
fn committed_cases_parse_as_cpython_parses_them() {
    let cases = crate_directory().join("tests/oracle/cases");
    assert_agrees(
        &[&cases],
        ParseOptions::default(),
        Corpus::Strict,
        Input::Files,
        10,
    );
}

#[test]
fn committed_cases_with_type_comments_parse_as_cpython_parses_them() {
    let cases = crate_directory().join("tests/oracle/cases");
    assert_agrees(
        &[&cases],
        ParseOptions::default().with_type_comments(true),
        Corpus::Strict,
        Input::Files,
        10,
    );
}

#[test]
fn standard_library_parses_as_cpython_parses_it() {
    // CPython 3.15's installed library has 1,100 modules; far fewer means a wrong path.
    assert_agrees(
        &[&standard_library()],
        ParseOptions::default(),
        Corpus::Found,
        Input::Files,
        1_000,
    );
}

#[test]
#[ignore = "slow: every file of CPython's sources, the standard library's included; `make test-slow` and the nightly gate run it"]
fn cpython_sources_parse_as_cpython_parses_them() {
    let roots = cpython_sources();
    let roots: Vec<&Path> = roots.iter().map(PathBuf::as_path).collect();
    assert_agrees(
        &roots,
        ParseOptions::default(),
        Corpus::Found,
        Input::Files,
        1_000,
    );
}

/// Returns the directories of CPython's sources, which `make test-int` fetches and names in
/// `TYPY_ORACLE_CORPUS`, `:`-separated.
fn cpython_sources() -> Vec<PathBuf> {
    let corpus = std::env::var("TYPY_ORACLE_CORPUS").expect(
        "TYPY_ORACLE_CORPUS names the directories of CPython's sources; run `make test-int`",
    );
    corpus.split(':').map(PathBuf::from).collect()
}

#[test]
fn regression_test_snippets_parse_as_cpython_parses_them() {
    // CPython's regression tests compile many strings, a deliberate syntax error in many of
    // them; about 73,000 snippets of `Lib/test` reach the parser.
    let tests: Vec<PathBuf> = cpython_sources()
        .iter()
        .map(|root| root.join("Lib/test"))
        .collect();
    let tests: Vec<&Path> = tests.iter().map(PathBuf::as_path).collect();
    assert_agrees(
        &tests,
        ParseOptions::default(),
        Corpus::Found,
        Input::Snippets,
        50_000,
    );
}

#[test]
#[ignore = "slow: every snippet of CPython's sources; `make test-slow` and the nightly gate run it"]
fn cpython_source_snippets_parse_as_cpython_parses_them() {
    let roots = cpython_sources();
    let roots: Vec<&Path> = roots.iter().map(PathBuf::as_path).collect();
    assert_agrees(
        &roots,
        ParseOptions::default(),
        Corpus::Found,
        Input::Snippets,
        100_000,
    );
}

#[test]
fn error_cases_are_what_cpython_reports() {
    let cases = error_cases::cases();
    let sources: Vec<(&str, bool)> = cases
        .iter()
        .map(|case| (case.source.as_str(), case.type_comments))
        .collect();
    let mut child = Command::new(python())
        .arg(crate_directory().join("tests/oracle/cpython_errors.py"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap_or_else(|error| panic!("cannot run {}: {error}; set TYPY_ORACLE_PYTHON", python()));
    serde_json::to_writer(child.stdin.take().expect("piped stdin"), &sources)
        .expect("the sources are written");
    let output = child.wait_with_output().expect("the oracle ends");
    assert!(output.status.success(), "the oracle script failed");
    let reports: Vec<Value> = serde_json::from_slice(&output.stdout).expect("a JSON list");
    let mismatches: Vec<String> = cases
        .iter()
        .zip(&reports)
        .filter_map(|(case, report)| {
            let [line, offset, end_line, end_offset] = case.place;
            let expected =
                serde_json::json!([case.class, case.message, line, offset, end_line, end_offset]);
            // CPython's MemoryError, UnicodeDecodeError and ValueError have no place.
            let matches = if matches!(
                case.class,
                "MemoryError" | "UnicodeDecodeError" | "ValueError"
            ) {
                report[0] == expected[0] && report[1] == expected[1]
            } else {
                report == &expected
            };
            (!matches).then(|| {
                format!(
                    "{:?}\n    table:   {expected}\n    CPython: {report}",
                    case.source
                )
            })
        })
        .collect();
    assert!(
        mismatches.is_empty(),
        "{} cases differ from CPython:\n{}",
        mismatches.len(),
        mismatches.join("\n")
    );
}

/// Returns the 64-bit FNV-1a hash of `text`, in hex, as the oracle script hashes a dump.
fn fnv1a(text: &str) -> String {
    let hash = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{hash:016x}")
}

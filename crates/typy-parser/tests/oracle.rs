//! Compares the parser with CPython 3.15's `ast.parse` and `compile` (SYN-01, SYN-03,
//! SYN-06).
//!
//! These tests run CPython: `TYPY_ORACLE_PYTHON` names it, `python3.15` by default, as the
//! development container provides. `make test-int` runs them.

#[path = "support/error_cases.rs"]
mod error_cases;
#[path = "support/tree.rs"]
mod tree;

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::Value;
use typy_lexer::{Source, Span};
use typy_parser::{ErrorClass, ParseOptions, SyntaxError, parse_module};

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

/// Runs the oracle script on `paths` and calls `each` with its record of each file.
fn cpython_records(
    paths: &[&Path],
    options: ParseOptions,
    full: bool,
    mut each: impl FnMut(Value),
) {
    let mut command = Command::new(python());
    command.arg(oracle_script());
    if options.type_comments() {
        command.arg("--type-comments");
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

/// Returns CPython's place of an error at `span`: its line, offset, end line and end
/// offset, columns counted in characters from 1 on the error's first line, as CPython
/// counts even the end column.
fn cpython_place(text: &str, start_of_text: u32, span: Span) -> [i64; 4] {
    let bytes = text.as_bytes();
    let mut line_starts = vec![start_of_text as usize];
    for (index, &byte) in bytes.iter().enumerate() {
        if byte == b'\n' || (byte == b'\r' && bytes.get(index + 1) != Some(&b'\n')) {
            line_starts.push(index + 1);
        }
    }
    let line_of = |offset: usize| line_starts.partition_point(|&start| start <= offset).max(1);
    let start = span.start() as usize;
    let end = span.end() as usize;
    let line = line_of(start);
    let line_start = line_starts[line - 1];
    let line_end = line_starts.get(line).copied().unwrap_or(text.len());
    let first_line = &text[line_start..line_end];
    let column = |byte_column: usize| {
        let mut boundary = byte_column.min(first_line.len());
        while !first_line.is_char_boundary(boundary) {
            boundary -= 1;
        }
        i64::try_from(first_line[..boundary].chars().count() + 1).expect("a column")
    };
    // An end just after a newline is at the end of that newline's line, as CPython ends a
    // NEWLINE token.
    let after_newline = end > start && matches!(bytes[end - 1], b'\n' | b'\r');
    let end_line = line_of(if after_newline { end - 1 } else { end });
    let as_i64 = |value: usize| i64::try_from(value).expect("a line");
    [
        as_i64(line),
        column(start - line_start),
        as_i64(end_line),
        column(end - line_starts[end_line - 1]),
    ]
}

/// Returns whether the parser's error is CPython's: class, message and place.
fn same_error(text: &str, start_of_text: u32, error: &SyntaxError, expected: &Value) -> bool {
    let class = expected[0].as_str().unwrap_or_default();
    let message = expected[1].as_str().unwrap_or_default();
    if error.class().name() != class || error.message() != message {
        return false;
    }
    if matches!(
        error.class(),
        ErrorClass::MemoryError | ErrorClass::UnicodeDecodeError
    ) {
        return true;
    }
    let place = cpython_place(text, start_of_text, error.span());
    let cpython: Vec<i64> = (2..6)
        .map(|index| expected[index].as_i64().unwrap_or(-1))
        .collect();
    // An offset of 0 is CPython's way of giving a line and no column.
    if cpython[1] <= 0 {
        return cpython[0] == place[0];
    }
    // Where CPython gives no end after the start, the parser's error may span more, as a
    // lexical error spans its character (DIA-13).
    let no_end = cpython[3] <= 0 || (cpython[2], cpython[3]) <= (cpython[0], cpython[1]);
    if no_end || error.span().is_empty() {
        return cpython[..2] == place[..2] && no_end;
    }
    cpython == place
}

/// Returns what the parser gives for a file, in the oracle's terms: the dump of its tree
/// or its error.
fn parse(text: &str, options: ParseOptions) -> (Source<'_>, Result<String, SyntaxError>) {
    let source = Source::new(text).expect("a source within the limits");
    let result = parse_module(&source, options)
        .map(|parsed| tree::Dumper::new(&source).write(parsed.module()));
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

/// Describes how the parser differs from CPython on one file, or `None`.
fn difference(path: &Path, record: &Value, options: ParseOptions) -> Option<String> {
    let text = std::fs::read_to_string(path).expect("a UTF-8 file the oracle read");
    let (source, result) = parse(&text, options);
    match (result, record.get("error")) {
        (Ok(dump), None) => {
            if tree::fnv1a(&dump) == record["hash"].as_str().unwrap_or_default() {
                return None;
            }
            let mut expected = String::new();
            cpython_records(&[path], options, true, |full| {
                full["dump"]
                    .as_str()
                    .unwrap_or_default()
                    .clone_into(&mut expected);
            });
            Some(first_difference(&dump, &expected))
        }
        (Ok(_), Some(error)) => Some(format!("the parser accepts it; CPython raises {error}")),
        (Err(error), None) => Some(format!(
            "CPython parses it; the parser raises {error} at {:?}",
            cpython_place(&text, source.start(), error.span())
        )),
        (Err(error), Some(expected)) => (!same_error(&text, source.start(), &error, expected))
            .then(|| {
                format!(
                    "the parser raises {error} at {:?}; CPython raises {expected}",
                    cpython_place(&text, source.start(), error.span())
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

fn assert_agrees(roots: &[&Path], options: ParseOptions, corpus: Corpus, minimum_files: usize) {
    let mut compared = 0;
    let mut failures = Vec::new();
    cpython_records(roots, options, false, |record| {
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
        "{} of {compared} files differ from CPython:\n{}",
        failures.len(),
        failures
            .iter()
            .take(20)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
    assert!(
        compared >= minimum_files,
        "only {compared} files were compared, expected {minimum_files} or more"
    );
}

#[test]
fn committed_cases_parse_as_cpython_parses_them() {
    let cases = crate_directory().join("tests/oracle/cases");
    assert_agrees(&[&cases], ParseOptions::default(), Corpus::Strict, 10);
}

#[test]
fn committed_cases_with_type_comments_parse_as_cpython_parses_them() {
    let cases = crate_directory().join("tests/oracle/cases");
    assert_agrees(
        &[&cases],
        ParseOptions::default().with_type_comments(true),
        Corpus::Strict,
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
        1_000,
    );
}

#[test]
#[ignore = "slow: every file of CPython's sources, the standard library's included; `make test-slow` and the nightly gate run it"]
fn cpython_sources_parse_as_cpython_parses_them() {
    // `make test-int` fetches CPython's sources and names their directories, `:`-separated.
    let corpus = std::env::var("TYPY_ORACLE_CORPUS").expect(
        "TYPY_ORACLE_CORPUS names the directories of CPython's sources; run `make test-int`",
    );
    let roots: Vec<PathBuf> = corpus.split(':').map(PathBuf::from).collect();
    let roots: Vec<&Path> = roots.iter().map(PathBuf::as_path).collect();
    assert_agrees(&roots, ParseOptions::default(), Corpus::Found, 1_000);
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
            // CPython's MemoryError and UnicodeDecodeError have no place.
            let matches = if matches!(case.class, "MemoryError" | "UnicodeDecodeError") {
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

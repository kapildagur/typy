//! Compares the lexer with CPython 3.15 on the standard library and the committed cases.
//!
//! These tests run CPython: `TYPY_ORACLE_PYTHON` names it, `python3.15` by default, as the
//! development container provides. `make test-int` runs them.

use std::fmt::Write as _;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::Value;
use typy_lexer::{
    Number, Severity, Source, StringValue, TokenKind, decode_number, decode_string, tokenize,
};

/// The CPython the lexer follows.
fn python() -> String {
    std::env::var("TYPY_ORACLE_PYTHON").unwrap_or_else(|_| "python3.15".to_owned())
}

fn crate_directory() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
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
    assert!(
        output.status.success(),
        "{} failed: {}",
        python(),
        String::from_utf8_lossy(&output.stderr)
    );
    PathBuf::from(
        String::from_utf8(output.stdout)
            .expect("a UTF-8 path")
            .trim(),
    )
}

/// What CPython says about one file.
struct Verdict {
    path: PathBuf,
    record: Value,
}

/// Runs the oracle script on `roots` and returns its verdict on each file.
fn cpython_verdicts(roots: &[&Path]) -> Vec<Verdict> {
    let script = crate_directory().join("tests/oracle/cpython_tokens.py");
    let mut child = Command::new(python())
        .arg(&script)
        .args(roots)
        .stdout(Stdio::piped())
        .spawn()
        .unwrap_or_else(|error| panic!("cannot run {}: {error}; set TYPY_ORACLE_PYTHON", python()));
    let stdout = child.stdout.take().expect("piped stdout");
    let verdicts = BufReader::new(stdout)
        .lines()
        .map(|line| {
            let record: Value = serde_json::from_str(&line.expect("a line")).expect("a JSON line");
            let path = PathBuf::from(record["path"].as_str().expect("a path"));
            Verdict { path, record }
        })
        .collect();
    assert!(
        child.wait().expect("the oracle ends").success(),
        "the oracle script failed"
    );
    verdicts
}

/// Returns the lexer's tokens of `text` in the oracle's terms: type name, start and end.
fn lexer_tokens(text: &str) -> (Vec<(String, u32, u32)>, Vec<String>) {
    let source = Source::new(text).expect("a source within the limits");
    let tokens = tokenize(&source);
    let errors = tokens
        .diagnostics()
        .iter()
        .filter(|diagnostic| diagnostic.severity() == Severity::Error)
        .map(|diagnostic| format!("{} at {:?}", diagnostic.message(), diagnostic.span()))
        .collect();
    let compared = tokens
        .tokens()
        .iter()
        .map(|token| {
            (
                token.kind().cpython_name().to_owned(),
                token.span().start(),
                token.span().end(),
            )
        })
        .collect();
    (compared, errors)
}

fn expected_tokens(record: &Value) -> Vec<(String, u32, u32)> {
    record["tokens"]
        .as_array()
        .expect("tokens")
        .iter()
        .map(|token| {
            let number = |index: usize| {
                u32::try_from(token[index].as_u64().expect("an offset")).expect("a u32")
            };
            (
                token[0].as_str().expect("a type").to_owned(),
                number(1),
                number(2),
            )
        })
        .collect()
}

/// Returns the value of each number and each string in `text`, in the oracle's terms.
fn literal_values(text: &str) -> (Vec<Value>, Vec<Value>) {
    let source = Source::new(text).expect("a source within the limits");
    let mut numbers = Vec::new();
    let mut strings = Vec::new();
    for token in tokenize(&source).tokens() {
        let start = token.span().start();
        let literal = source.slice(token.span());
        match token.kind() {
            TokenKind::Number(_) => {
                let value = match decode_number(literal, start).into_parts().0 {
                    Number::Integer(integer) => serde_json::json!(["integer", integer.to_string()]),
                    Number::Float(float) => serde_json::json!(["float", float.to_bits()]),
                    Number::Imaginary(float) => serde_json::json!(["imaginary", float.to_bits()]),
                };
                numbers.push(serde_json::json!([start, value]));
            }
            TokenKind::String(..) => {
                let value = match decode_string(literal, start).into_parts().0 {
                    StringValue::Text(text) => serde_json::json!(["text", hex(text.as_bytes())]),
                    StringValue::Bytes(bytes) => serde_json::json!(["bytes", hex(&bytes)]),
                };
                strings.push(serde_json::json!([start, value]));
            }
            _ => {}
        }
    }
    (numbers, strings)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut text, byte| {
        write!(text, "{byte:02x}").expect("writing to a String");
        text
    })
}

/// Describes the first literal whose value differs from CPython's.
fn value_difference(kind: &str, actual: &[Value], expected: &Value) -> Option<String> {
    let expected = expected.as_array().expect("a list of values");
    let index = actual
        .iter()
        .zip(expected)
        .position(|(left, right)| left != right)
        .or_else(|| (actual.len() != expected.len()).then(|| actual.len().min(expected.len())))?;
    Some(format!(
        "{kind} {index}\n    lexer:   {:?}\n    CPython: {:?}",
        actual.get(index),
        expected.get(index)
    ))
}

/// Describes the first difference between two token lists, with the text around it.
fn first_difference(
    text: &str,
    actual: &[(String, u32, u32)],
    expected: &[(String, u32, u32)],
) -> Option<String> {
    let index = actual
        .iter()
        .zip(expected)
        .position(|(left, right)| left != right)
        .or_else(|| (actual.len() != expected.len()).then(|| actual.len().min(expected.len())))?;
    let show = |tokens: &[(String, u32, u32)]| {
        tokens
            .get(index.saturating_sub(2)..(index + 3).min(tokens.len()))
            .unwrap_or_default()
            .iter()
            .map(|(name, start, end)| {
                let piece = text.get(*start as usize..*end as usize).unwrap_or("?");
                format!("{name}{piece:?}@{start}..{end}")
            })
            .collect::<Vec<_>>()
            .join(" ")
    };
    Some(format!(
        "token {index}\n    lexer:   {}\n    CPython: {}",
        show(actual),
        show(expected)
    ))
}

/// Whether a file CPython does not parse, or cannot be compared, fails the test.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Corpus {
    /// The committed cases, which are all valid Python 3.15.
    Strict,
    /// Code written by others, which may hold files that are invalid on purpose.
    Found,
}

/// Compares every file CPython parses; returns the number compared and the failures.
fn compare(verdicts: &[Verdict], corpus: Corpus) -> (usize, Vec<String>) {
    let mut compared = 0;
    let mut failures = Vec::new();
    for verdict in verdicts {
        if verdict.record.get("skipped").is_some() || verdict.record["parses"] != Value::Bool(true)
        {
            if corpus == Corpus::Strict {
                failures.push(format!(
                    "{}: not comparable: {}",
                    verdict.path.display(),
                    verdict.record
                ));
            }
            continue;
        }
        let text = std::fs::read_to_string(&verdict.path).expect("a UTF-8 file the oracle read");
        let (actual, errors) = lexer_tokens(&text);
        compared += 1;
        if let Some(error) = errors.first() {
            failures.push(format!(
                "{}: CPython parses it, the lexer reports {error}",
                verdict.path.display()
            ));
            continue;
        }
        if verdict.record.get("tokens").is_none() {
            continue;
        }
        let expected = expected_tokens(&verdict.record);
        if let Some(difference) = first_difference(&text, &actual, &expected) {
            failures.push(format!("{}: {difference}", verdict.path.display()));
            continue;
        }
        let (numbers, strings) = literal_values(&text);
        let differences = [
            value_difference("number", &numbers, &verdict.record["numbers"]),
            value_difference("string", &strings, &verdict.record["strings"]),
        ];
        if let Some(difference) = differences.into_iter().flatten().next() {
            failures.push(format!("{}: {difference}", verdict.path.display()));
        }
    }
    (compared, failures)
}

fn assert_agrees(roots: &[&Path], corpus: Corpus, minimum_files: usize) {
    let verdicts = cpython_verdicts(roots);
    let (compared, failures) = compare(&verdicts, corpus);
    assert!(
        failures.is_empty(),
        "{} of {compared} files differ from CPython:\n{}",
        failures.len(),
        failures
            .iter()
            .take(25)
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
fn committed_cases_tokenize_as_cpython_does() {
    let cases = crate_directory().join("tests/oracle/cases");
    assert_agrees(&[&cases], Corpus::Strict, 10);
}

#[test]
fn standard_library_tokenizes_as_cpython_does() {
    // CPython 3.15's installed library has 1,100 modules; far fewer means a wrong path.
    assert_agrees(&[&standard_library()], Corpus::Found, 1_000);
}

#[test]
fn cpython_sources_tokenize_as_cpython_does() {
    // `make test-int` fetches CPython's sources and names their directories, `:`-separated.
    let corpus = std::env::var("TYPY_ORACLE_CORPUS").expect(
        "TYPY_ORACLE_CORPUS names the directories of CPython's sources; run `make test-int`",
    );
    let roots: Vec<PathBuf> = corpus.split(':').map(PathBuf::from).collect();
    let roots: Vec<&Path> = roots.iter().map(PathBuf::as_path).collect();
    assert_agrees(&roots, Corpus::Found, 1_000);
}

#[path = "support/diagnostic_cases.rs"]
mod diagnostic_cases;

#[test]
fn diagnostic_cases_are_what_cpython_reports() {
    let cases = diagnostic_cases::cases();
    let sources: Vec<&str> = cases.iter().map(|case| case.source.as_str()).collect();
    let script = crate_directory().join("tests/oracle/cpython_diagnostics.py");
    let mut child = Command::new(python())
        .arg(&script)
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
            let [line, column, end_line, end_column] = case.place;
            let expected =
                serde_json::json!([case.class, case.message, line, column, end_line, end_column]);
            (report != &expected).then(|| {
                format!(
                    "{:?}\n    table:   {expected}\n    CPython: {report}",
                    case.source
                )
            })
        })
        .collect();
    assert!(
        mismatches.is_empty(),
        "the table differs from CPython:\n{}",
        mismatches.join("\n")
    );
}

#[test]
fn comment_kinds_are_what_cpython_reads() {
    let comments = [
        "# a plain comment",
        "#",
        "# type: int",
        "#type:int",
        "# \t type:\t list[int]",
        "# type: list[int]  ",
        "# type: ignore",
        "# type: ignore[misc]",
        "# type: ignore[misc, name-defined]",
        "# type: ignore  # another comment",
        "# type: ignore_this",
        "# type: ignored",
        "# type: ignore9",
        "# type: ignoreé",
        "# type : int",
        "# types: int",
        "# Type: int",
        "# mypy: ignore",
    ];
    let script = crate_directory().join("tests/oracle/cpython_comments.py");
    let mut child = Command::new(python())
        .arg(&script)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap_or_else(|error| panic!("cannot run {}: {error}; set TYPY_ORACLE_PYTHON", python()));
    serde_json::to_writer(child.stdin.take().expect("piped stdin"), &comments)
        .expect("the comments are written");
    let output = child.wait_with_output().expect("the oracle ends");
    assert!(output.status.success(), "the oracle script failed");
    let answers: Vec<(String, String)> =
        serde_json::from_slice(&output.stdout).expect("a JSON list");
    let mismatches: Vec<String> = comments
        .iter()
        .zip(&answers)
        .filter_map(|(comment, (cpython_kind, cpython_text))| {
            let (kind, text) = typy_lexer::CommentKind::classify(comment);
            let ours = (format!("{kind:?}"), text.to_owned());
            (ours != (cpython_kind.clone(), cpython_text.clone())).then(|| {
                format!(
                    "{comment:?}: lexer {ours:?}, CPython {:?}",
                    (cpython_kind, cpython_text)
                )
            })
        })
        .collect();
    assert!(
        mismatches.is_empty(),
        "comment kinds differ from CPython:\n{}",
        mismatches.join("\n")
    );
}

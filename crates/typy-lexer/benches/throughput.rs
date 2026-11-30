//! Measures how fast the lexer reads source, against the budget of NFR-01.
//!
//! The input is the committed oracle cases, valid Python 3.15 of every lexical kind,
//! repeated to just under 16 MiB. `make bench` runs it in release mode; the best of seven
//! runs counts, so a busy machine slows only some of them.

use std::time::{Duration, Instant};

use typy_lexer::{MAX_SOURCE_LENGTH, Source, tokenize};

/// The least throughput NFR-01 allows, in MiB per second.
const BUDGET_MIB_PER_SECOND: f64 = 40.0;

const RUNS: usize = 7;

fn corpus() -> String {
    let cases = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/oracle/cases");
    let mut paths: Vec<_> = std::fs::read_dir(&cases)
        .expect("the cases directory")
        .map(|entry| entry.expect("an entry").path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "py"))
        .collect();
    paths.sort();
    let mut unit = String::new();
    for path in paths {
        let text = std::fs::read_to_string(&path).expect("a UTF-8 case");
        // Each case is a module of its own; a byte-order mark is valid only at the start.
        unit.push_str(text.trim_start_matches('\u{feff}'));
        if !unit.ends_with('\n') {
            unit.push('\n');
        }
    }
    unit.repeat(MAX_SOURCE_LENGTH / unit.len())
}

fn main() {
    let text = corpus();
    let source = Source::new(&text).expect("the corpus fits the limit");
    let mut best = Duration::MAX;
    let mut count = 0;
    for _ in 0..RUNS {
        let started = Instant::now();
        let tokens = tokenize(&source);
        best = best.min(started.elapsed());
        count = tokens.tokens().len();
        assert!(!tokens.has_errors(), "the corpus is valid Python");
    }
    #[allow(
        clippy::cast_precision_loss,
        reason = "a size under 16 MiB is exact in an f64"
    )]
    let mebibytes = text.len() as f64 / (1024.0 * 1024.0);
    let rate = mebibytes / best.as_secs_f64();
    println!(
        "{mebibytes:.1} MiB, {count} tokens in {best:.2?}: {rate:.0} MiB/s (budget {BUDGET_MIB_PER_SECOND} MiB/s)"
    );
    assert!(
        rate >= BUDGET_MIB_PER_SECOND,
        "{rate:.0} MiB/s is under the budget of NFR-01"
    );
}

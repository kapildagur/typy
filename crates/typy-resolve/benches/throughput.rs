//! Measures how fast the resolver reads modules, against the budget of NFR-40.
//!
//! The input is the `Lib` directory of CPython 3.15.2's sources, which `make bench`
//! fetches and names in `TYPY_BENCH_CORPUS`: 38 MiB of real Python, each file a module of
//! its own. Each file is parsed first and only `resolve_module` is timed, its thread
//! included, so the rate is the resolver's own; the parser's is NFR-35's. The best of three
//! runs counts, so a busy machine slows only some of them.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use typy_lexer::Source;
use typy_parser::{ParseOptions, parse_module};
use typy_resolve::resolve_module;

/// The least throughput NFR-40 allows, in MiB of source per second.
const BUDGET_MIB_PER_SECOND: f64 = 20.0;

const RUNS: usize = 3;

/// Returns the text of every `*.py` file under `root`, in a fixed order.
fn corpus(root: &Path) -> Vec<String> {
    let mut paths = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(path) = pending.pop() {
        if path.is_dir() {
            let entries = std::fs::read_dir(&path).expect("a directory of the corpus");
            pending.extend(entries.map(|entry| entry.expect("an entry").path()));
        } else if path.extension().is_some_and(|extension| extension == "py") {
            paths.push(path);
        }
    }
    paths.sort();
    // A file that is not UTF-8 is a test of CPython's decoder, which a caller handles.
    paths
        .iter()
        .filter_map(|path| std::fs::read_to_string(path).ok())
        .collect()
}

/// Returns how long resolving every file of `files` the parser accepts takes, and the
/// bytes of those files.
fn resolve_all(files: &[String]) -> (Duration, usize) {
    let mut spent = Duration::ZERO;
    let mut bytes = 0;
    for text in files {
        let Ok(source) = Source::new(text) else {
            continue;
        };
        let Ok(parsed) = parse_module(&source, ParseOptions::default()) else {
            continue;
        };
        let started = Instant::now();
        let _ = resolve_module(parsed.module(), &source);
        spent += started.elapsed();
        bytes += text.len();
    }
    (spent, bytes)
}

fn main() {
    let root: PathBuf = std::env::var("TYPY_BENCH_CORPUS")
        .expect("TYPY_BENCH_CORPUS names the Lib directory of CPython's sources; run `make bench`")
        .into();
    let files = corpus(&root);
    let mut best = Duration::MAX;
    let mut bytes = 0;
    for _ in 0..RUNS {
        let (spent, resolved) = resolve_all(&files);
        best = best.min(spent);
        bytes = resolved;
    }
    #[allow(
        clippy::cast_precision_loss,
        reason = "a size under 2^52 bytes is exact in an f64"
    )]
    let mebibytes = bytes as f64 / (1024.0 * 1024.0);
    let rate = mebibytes / best.as_secs_f64();
    println!(
        "{} files, {mebibytes:.1} MiB resolved in {best:.2?}: {rate:.1} MiB/s (budget {BUDGET_MIB_PER_SECOND} MiB/s)",
        files.len()
    );
    assert!(
        rate >= BUDGET_MIB_PER_SECOND,
        "{rate:.1} MiB/s is under the budget of NFR-40"
    );
}

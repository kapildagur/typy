//! The credits of the suite (ADR-0058): a requirement that refuses nothing, which needs
//! no refused program, and the test that shows a requirement of the command, its
//! diagnostics, its sources or its comparison with the oracle in place of a program, read
//! from `credits.txt`.

#[cfg(test)]
mod tests;

use std::fs;
use std::path::Path;

use crate::program::{Expect, Program};

/// The areas whose requirements a test may show in place of a program: the command, its
/// diagnostics, its sources and its comparison with the oracle, which no program of one
/// Python file can show.
const TESTED: [&str; 4] = ["CLI", "DIA", "SRC", "STD"];

/// What a credit stands for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Credit {
    /// The requirement refuses nothing, so it needs no refused program.
    RunsOnly,
    /// The test function `name` in the file `path`, from the repository's root, which
    /// stands for both programs of a requirement of the command, its diagnostics, its
    /// sources or its comparison with the oracle.
    Test {
        /// The file that holds the test, from the repository's root.
        path: String,
        /// The name of the test function.
        name: String,
    },
}

/// Returns the credits of `text`, each with the requirement it credits, or a line for
/// each line of `text` that is not one. A line is `ID runs-only` or `ID test PATH::NAME`;
/// an empty line and a line that starts `#` are skipped.
pub fn parse_credits(text: &str) -> Result<Vec<(String, Credit)>, Vec<String>> {
    let mut credits = Vec::new();
    let mut problems = Vec::new();
    for (number, line) in text.lines().enumerate() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let words: Vec<&str> = line.split(' ').collect();
        let credit = match words.as_slice() {
            [_, "runs-only"] => Some(Credit::RunsOnly),
            [_, "test", location] => location.split_once("::").map(|(path, name)| Credit::Test {
                path: path.to_owned(),
                name: name.to_owned(),
            }),
            _ => None,
        };
        match credit {
            Some(credit) => credits.push((words[0].to_owned(), credit)),
            None => problems.push(format!(
                "credits.txt:{}: {line:?} is not ID runs-only or ID test PATH::NAME",
                number + 1
            )),
        }
    }
    if problems.is_empty() {
        Ok(credits)
    } else {
        Err(problems)
    }
}

/// Returns a line for each of `credits` that does not hold: one for a requirement not of
/// `requirements`, a test credited for a requirement of another area than those a test
/// may show, a test that the file under `root` does not hold, and `runs-only` for a
/// requirement a program of `programs` refuses.
#[must_use]
pub fn check_credits(
    credits: &[(String, Credit)],
    requirements: &[String],
    programs: &[Program],
    root: &Path,
) -> Vec<String> {
    let mut problems = Vec::new();
    for (requirement, credit) in credits {
        if !requirements.contains(requirement) {
            problems.push(format!(
                "{requirement}: credited, but not a requirement of the release"
            ));
            continue;
        }
        match credit {
            Credit::RunsOnly => {
                let refusing = programs.iter().find(|program| {
                    matches!(program.expect, Expect::Refused(_))
                        && program.requirements.contains(requirement)
                });
                if let Some(program) = refusing {
                    problems.push(format!(
                        "{requirement}: credited runs-only, but {} refuses it",
                        program.path.display()
                    ));
                }
            }
            Credit::Test { path, name } => {
                let area = requirement.split('-').next().unwrap_or_default();
                if !TESTED.contains(&area) {
                    problems.push(format!(
                        "{requirement}: only a requirement of the command, its diagnostics, \
                         its sources or the oracle is credited to a test"
                    ));
                }
                let text = fs::read_to_string(root.join(path)).unwrap_or_default();
                if !text.contains(&format!("fn {name}(")) {
                    problems.push(format!("{requirement}: {path} holds no test {name}"));
                }
            }
        }
    }
    problems
}

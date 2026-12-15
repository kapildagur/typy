//! The functional requirements of a release that lack a run program or a refused one
//! (NFR-18), read from the tables of the software requirements specification.

#[cfg(test)]
mod tests;

use std::fs;
use std::path::Path;

use crate::credits::Credit;
use crate::program::{Expect, Program};

/// Returns the ID of each requirement of the tables of `text` whose last cell, its
/// release, is `release`. A row of a table starts `   * - ID` and each further cell
/// `     - `.
#[must_use]
pub(crate) fn of_release(text: &str, release: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut row: Vec<&str> = Vec::new();
    for line in text.lines().chain(["   * - "]) {
        if let Some(first) = line.strip_prefix("   * - ") {
            if is_id(row.first().copied().unwrap_or("")) && row.last() == Some(&release) {
                found.push(row[0].to_owned());
            }
            row = vec![first];
        } else if let Some(cell) = line.strip_prefix("     - ") {
            row.push(cell);
        }
    }
    found
}

/// Returns whether `cell` is a requirement's ID: capitals, a hyphen and digits.
fn is_id(cell: &str) -> bool {
    cell.split_once('-').is_some_and(|(area, number)| {
        !area.is_empty()
            && area.bytes().all(|byte| byte.is_ascii_uppercase())
            && !number.is_empty()
            && number.bytes().all(|byte| byte.is_ascii_digit())
    })
}

/// Returns the functional requirements of `release`, those of section 4, in the
/// specification's folder `folder`: the rows of every page but its index, which holds
/// the non-functional requirements, the constraints and the open issues, and its
/// appendix of typy-lang's IDs, which maps IDs rather than states them.
///
/// # Panics
///
/// Panics when the folder or a page cannot be read, which fails the suite.
#[must_use]
pub fn planned(folder: &Path, release: &str) -> Vec<String> {
    let mut found = Vec::new();
    for entry in fs::read_dir(folder).expect("the specification's folder") {
        let path = entry.expect("an entry").path();
        if path.extension().is_some_and(|extension| extension == "rst")
            && path
                .file_stem()
                .is_some_and(|stem| stem != "typy-lang" && stem != "index")
        {
            let text = fs::read_to_string(&path).expect("a page of the specification");
            found.extend(of_release(&text, release));
        }
    }
    found.sort();
    found
}

/// Returns a line for each of `requirements` that no program of `programs` runs or no
/// program refuses, and no credit of `credits` stands in for (ADR-0058).
#[must_use]
pub fn uncovered(
    requirements: &[String],
    programs: &[Program],
    credits: &[(String, Credit)],
) -> Vec<String> {
    let mut lines = Vec::new();
    for requirement in requirements {
        for (kind, runs) in [("run", true), ("refused", false)] {
            let tested = programs.iter().any(|program| {
                (program.expect == Expect::Runs) == runs
                    && program.requirements.contains(requirement)
            });
            let credited = credits.iter().any(|(credited, credit)| {
                credited == requirement
                    && match credit {
                        Credit::RunsOnly => !runs,
                        Credit::Test { .. } => true,
                    }
            });
            if !tested && !credited {
                lines.push(format!("{requirement}: no {kind} program"));
            }
        }
    }
    lines
}

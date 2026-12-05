//! A program of the suite: a Python file whose first comment lines say which
//! requirements it tests and whether it runs or TyPy refuses it.

#[cfg(test)]
mod tests;

use std::fs;
use std::path::{Path, PathBuf};

/// What a program is expected to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expect {
    /// It runs, as CPython runs it.
    Runs,
    /// TyPy refuses it with the diagnostic of this code, such as `TY2004`.
    Refused(String),
}

/// A program and what its first lines say of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    /// The path of the source.
    pub path: PathBuf,
    /// The requirements it tests, such as `EXP-02`.
    pub requirements: Vec<String>,
    /// What it is expected to do.
    pub expect: Expect,
}

impl Program {
    /// Returns the program whose source is `text`, at `path`, or what is wrong with its
    /// first lines: each is `# requirement: ID, ...` or `# expect: runs` or
    /// `# expect: refused CODE`, and both are given.
    pub fn parse(path: &Path, text: &str) -> Result<Self, String> {
        let mut requirements = Vec::new();
        let mut expect = None;
        for line in text.lines().map_while(|line| line.strip_prefix("# ")) {
            let Some((key, value)) = line.split_once(": ") else {
                return Err(format!("{}: {line:?} is not KEY: VALUE", path.display()));
            };
            match (key, value.split_once(' ')) {
                ("requirement", _) => {
                    requirements.extend(value.split(", ").map(str::to_owned));
                }
                ("expect", None) if value == "runs" => expect = Some(Expect::Runs),
                ("expect", Some(("refused", code))) => {
                    expect = Some(Expect::Refused(code.to_owned()));
                }
                _ => return Err(format!("{}: {line:?} is not a known line", path.display())),
            }
        }
        let Some(expect) = expect.filter(|_| !requirements.is_empty()) else {
            return Err(format!(
                "{}: the first lines give no requirement or no expect",
                path.display()
            ));
        };
        Ok(Self {
            path: path.to_path_buf(),
            requirements,
            expect,
        })
    }

    /// Returns the path of the file of its recorded figures, beside it.
    #[must_use]
    pub fn figures_path(&self) -> PathBuf {
        self.path.with_extension("figures")
    }
}

/// Returns the path of every program under `root`, in order.
///
/// # Panics
///
/// Panics when a folder cannot be read, which fails the suite with the reason.
#[must_use]
pub fn discover(root: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut folders = vec![root.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(&folder).expect("a folder of programs") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|extension| extension == "py") {
                found.push(path);
            }
        }
    }
    found.sort();
    found
}

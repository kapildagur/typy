//! The surface of a built-in class (ADR-0050): every member CPython 3.15 gives the class,
//! each marked as run by a program of the suite or as planned, with a line of Python that
//! uses it. CPython runs each planned line and TyPy refuses it as planned (`TY7000`), so a
//! member a release implements cannot stay marked planned, and a planned use is real. A
//! member a later CPython removes, which TyPy refuses as that CPython does, is marked
//! refused with the code TyPy gives its line, which CPython 3.15 still runs (ADR-0057).

#[cfg(test)]
mod tests;

use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use typy_check::Builtins;
use typy_driver::{Request, Stage};

use crate::check::Settings;
use crate::program::{Expect, Program};

/// Prints each member of the class named by the first argument, a built-in or one of
/// `types`, such as `NoneType`, one a line.
const MEMBERS: &str = "\
import builtins, sys, types
name = sys.argv[1]
print(*dir(getattr(builtins, name, None) or getattr(types, name)), sep='\\n')
";

/// Runs each line of its input as a program of its own, its output dropped, and prints an
/// empty line for each that runs, else the exception it raises.
const RUN_EACH: &str = "\
import contextlib, io, sys
for line in sys.stdin.read().splitlines():
    try:
        with contextlib.redirect_stdout(io.StringIO()):
            exec(compile(line, '<planned>', 'exec'), {'__name__': '__main__'})
        print()
    except Exception as error:
        print(f'{type(error).__name__}: {error}'.replace('\\n', ' '))
";

/// How the suite uses a member of a class.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Usage {
    /// A program of the suite runs it: the program's path under the folder of programs.
    Runs(PathBuf),
    /// No release has it yet; the line of Python uses it.
    Planned(String),
    /// TyPy refuses the line of Python, which uses it, with the code, as a later CPython
    /// does, though CPython 3.15 runs it.
    Refused {
        /// The code TyPy gives, such as `TY2002`.
        code: String,
        /// The line.
        line: String,
    },
}

/// A member of a class and how the suite uses it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    /// The member's name, such as `__add__` or `bit_length`.
    pub name: String,
    /// How the suite uses it.
    pub usage: Usage,
}

/// The table of a class's members.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Surface {
    /// The path of the table.
    pub path: PathBuf,
    /// The class, named by the table's file, such as `int`.
    pub class: String,
    /// Its members, in the table's order.
    pub members: Vec<Member>,
}

impl Surface {
    /// Returns the surface the table `text` at `path` gives, or a line for each row that is
    /// wrong. A row is `MEMBER runs PROGRAM` or `MEMBER planned LINE`, each member once; a
    /// line that starts with `#` is a comment.
    ///
    /// # Panics
    ///
    /// Panics when `path` names no file, which no table read from a folder does.
    pub fn parse(path: &Path, text: &str) -> Result<Self, Vec<String>> {
        let mut members: Vec<Member> = Vec::new();
        let mut problems = Vec::new();
        for (number, line) in (1..).zip(text.lines()) {
            if line.starts_with('#') {
                continue;
            }
            let row = line
                .split_once(' ')
                .and_then(|(name, rest)| Some((name, rest.split_once(' ')?)));
            let member = match row {
                Some((name, ("runs", program))) => Member {
                    name: name.to_owned(),
                    usage: Usage::Runs(PathBuf::from(program)),
                },
                Some((name, ("planned", example))) => Member {
                    name: name.to_owned(),
                    usage: Usage::Planned(example.to_owned()),
                },
                Some((name, ("refused", rest))) if rest.contains(' ') => {
                    let (code, line) = rest.split_once(' ').expect("a code and a line");
                    Member {
                        name: name.to_owned(),
                        usage: Usage::Refused {
                            code: code.to_owned(),
                            line: line.to_owned(),
                        },
                    }
                }
                _ => {
                    problems.push(format!(
                        "{}:{number}: {line:?} is not MEMBER runs PROGRAM, MEMBER planned \
                         LINE or MEMBER refused CODE LINE",
                        path.display()
                    ));
                    continue;
                }
            };
            if members.iter().any(|listed| listed.name == member.name) {
                problems.push(format!(
                    "{}:{number}: '{}' is listed twice",
                    path.display(),
                    member.name
                ));
            }
            members.push(member);
        }
        if !problems.is_empty() {
            return Err(problems);
        }
        let class = path.file_stem().expect("a table's file");
        Ok(Self {
            path: path.to_path_buf(),
            class: class.to_string_lossy().into_owned(),
            members,
        })
    }

    /// Returns how many of its members a program of the suite runs.
    #[must_use]
    pub fn running(&self) -> usize {
        self.members
            .iter()
            .filter(|member| matches!(member.usage, Usage::Runs(_)))
            .count()
    }
}

/// Returns a line for each way `surface` differs from CPython 3.15's class, from the
/// programs of the suite, or from TyPy: a member it lacks or adds, a program that does not
/// run, a method the stub declares that no program runs, and a planned line that CPython
/// does not run or TyPy does not refuse as planned.
///
/// # Panics
///
/// Panics when CPython, the stub or a temporary file fails, which fails the suite.
#[must_use]
pub fn check_surface(surface: &Surface, settings: &Settings) -> Vec<String> {
    let mut problems = members(surface, &settings.python);
    let builtins = Builtins::load().expect("the stub reads");
    let declared = builtins
        .class(&surface.class)
        .map(|class| builtins.types().class(class));
    let mut planned = Vec::new();
    for member in &surface.members {
        let name = &member.name;
        match &member.usage {
            Usage::Runs(program) if !runs(&settings.programs.join(program)) => {
                problems.push(format!(
                    "'{name}' runs in {}, which is not a program of the suite that runs",
                    program.display()
                ));
            }
            Usage::Runs(_) => {}
            Usage::Planned(line) => {
                if declared.is_some_and(|class| class.own_method(name).is_some()) {
                    problems.push(format!(
                        "'{name}' is declared by the stub, so a program of the suite runs it"
                    ));
                }
                planned.push((name.as_str(), line.as_str(), "TY7000"));
            }
            Usage::Refused { code, line } => {
                planned.push((name.as_str(), line.as_str(), code.as_str()));
            }
        }
    }
    let lines: Vec<(&str, &str)> = planned
        .iter()
        .map(|&(name, line, _)| (name, line))
        .collect();
    problems.extend(in_cpython(&settings.python, &lines));
    problems.extend(in_typy(&planned));
    let path = surface.path.display();
    problems
        .into_iter()
        .map(|problem| format!("{path}: {problem}"))
        .collect()
}

/// Returns a line for each member CPython gives the class and the table lacks, and each
/// the table lists and CPython does not give, or CPython's error when it has no such class.
fn members(surface: &Surface, python: &OsStr) -> Vec<String> {
    let output = Command::new(python)
        .args(["-I", "-c", MEMBERS, surface.class.as_str()])
        .stdin(Stdio::null())
        .output()
        .expect("CPython runs");
    if !output.status.success() {
        let error = String::from_utf8_lossy(&output.stderr);
        return vec![format!(
            "CPython has no class '{}': {}",
            surface.class,
            error.trim_end()
        )];
    }
    let given = String::from_utf8(output.stdout).expect("names are text");
    let given: BTreeSet<&str> = given.lines().collect();
    let listed: BTreeSet<&str> = surface
        .members
        .iter()
        .map(|member| member.name.as_str())
        .collect();
    let lacked = given.difference(&listed).map(|name| {
        format!(
            "'{name}' is a member of {} in CPython, and the table lacks it",
            surface.class
        )
    });
    let added = listed
        .difference(&given)
        .map(|name| format!("'{name}' is not a member of {} in CPython", surface.class));
    lacked.chain(added).collect()
}

/// Returns whether `path` is a program of the suite that runs.
fn runs(path: &Path) -> bool {
    fs::read_to_string(path)
        .ok()
        .and_then(|text| Program::parse(path, &text).ok())
        .is_some_and(|program| program.expect == Expect::Runs)
}

/// Returns a line for each of the `planned` members whose line CPython does not run, with
/// the exception it raises.
fn in_cpython(python: &OsStr, planned: &[(&str, &str)]) -> Vec<String> {
    let mut child = Command::new(python)
        .args(["-I", "-c", RUN_EACH])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("CPython runs");
    let lines: Vec<&str> = planned.iter().map(|&(_, line)| line).collect();
    let mut input = child.stdin.take().expect("CPython's input");
    writeln!(input, "{}", lines.join("\n")).expect("CPython reads its input");
    drop(input);
    let output = child.wait_with_output().expect("CPython runs");
    let outcomes = String::from_utf8(output.stdout).expect("outcomes are text");
    planned
        .iter()
        .zip(outcomes.lines())
        .filter(|(_, error)| !error.is_empty())
        .map(|((name, line), error)| format!("'{name}': CPython does not run {line:?}: {error}"))
        .collect()
}

/// Returns a line for each of the `planned` members whose line TyPy accepts, or refuses
/// with a code other than `TY7000`.
fn in_typy(planned: &[(&str, &str, &str)]) -> Vec<String> {
    let folder = tempfile::tempdir().expect("a folder");
    let source = folder.path().join("planned.py");
    let mut problems = Vec::new();
    for &(name, line, expected) in planned {
        fs::write(&source, format!("{line}\n")).expect("a source");
        let outcome = typy_driver::run(&Request::new(&source, Stage::Check));
        let codes: Vec<String> = outcome
            .diagnostics()
            .iter()
            .map(|diagnostic| diagnostic.code().to_string())
            .collect();
        if codes.is_empty() {
            problems.push(format!(
                "'{name}': TyPy accepts {line:?}; mark it runs, with a program that runs it"
            ));
        } else if codes.iter().any(|code| code != expected) {
            let given = if expected == "TY7000" {
                "is planned".to_owned()
            } else {
                "is given".to_owned()
            };
            problems.push(format!(
                "'{name}': TyPy refuses {line:?} with {codes:?}, where only {expected} {given}"
            ));
        }
    }
    problems
}

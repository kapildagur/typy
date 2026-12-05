//! The figures of a program: what it costs, measured, and the figures recorded before,
//! which a measurement must match (ADR-0048, NFR-42): its memory figures, committed
//! beside it, and the figures of the machine, kept in the build folder.

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::fmt::Write as _;

/// The memory figures, held exactly: the runtime counts them, the same on every run and
/// every machine, so they are committed beside each program.
const MEMORY: [&str; 2] = ["allocations", "peak-heap-bytes"];

/// How far a figure not held exactly may move either way, in percent.
const TOLERANCE_PERCENT: u64 = 5;

/// How far the peak resident memory may move either way at least, in KiB: two pages, as
/// where the stack and the mappings fall moves it by that much from run to run
/// (ADR-0047).
const RESIDENT_SLACK_KIB: u64 = 8;

/// The first line of a file of figures.
const HEADER: &str = "# Recorded by `make -C crates/typy-conformance record`.\n";

/// Figures by name, such as `allocations` or `release instructions`, in order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Figures(BTreeMap<String, u64>);

impl Figures {
    /// Returns the figures of the text of a file of figures: a name and a number a line,
    /// and comment lines starting with `#`.
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut figures = BTreeMap::new();
        for line in text.lines().filter(|line| !line.starts_with('#')) {
            let parsed = line
                .rsplit_once(' ')
                .and_then(|(name, value)| Some((name.to_owned(), value.parse().ok()?)));
            let Some((name, value)) = parsed else {
                return Err(format!("{line:?} is not a name and a number"));
            };
            figures.insert(name, value);
        }
        Ok(Self(figures))
    }

    /// Records `value` as the figure `name`.
    pub fn insert(&mut self, name: &str, value: u64) {
        self.0.insert(name.to_owned(), value);
    }

    /// Returns the memory figures of `self`.
    #[must_use]
    pub fn memory(&self) -> Self {
        self.part(true)
    }

    /// Returns the figures of `self` that depend on the machine: instructions, sizes and
    /// resident memory.
    #[must_use]
    pub fn machine(&self) -> Self {
        self.part(false)
    }

    /// Returns the memory figures of `self`, or the others.
    fn part(&self, memory: bool) -> Self {
        let figures = self
            .0
            .iter()
            .filter(|(name, _)| MEMORY.contains(&name.as_str()) == memory)
            .map(|(name, &value)| (name.clone(), value))
            .collect();
        Self(figures)
    }

    /// Returns the figure `name`, if there is one.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<u64> {
        self.0.get(name).copied()
    }

    /// Returns the text of a file of the figures.
    #[must_use]
    pub fn text(&self) -> String {
        let mut text = HEADER.to_owned();
        for (name, value) in &self.0 {
            let _ = writeln!(text, "{name} {value}");
        }
        text
    }

    /// Returns a line for each figure of `self`, measured, that `recorded` does not
    /// match: one held exactly that differs, one that moved more than its tolerance
    /// either way, or one never recorded.
    #[must_use]
    pub fn compare(&self, recorded: &Self) -> Vec<String> {
        let mut problems = Vec::new();
        for (name, &measured) in &self.0 {
            let Some(was) = recorded.get(name) else {
                problems.push(format!("{name} is {measured}, and no figure is recorded"));
                continue;
            };
            if !within(name, measured, was) {
                problems.push(format!("{name} is {measured}, and {was} is recorded"));
            }
        }
        problems
    }
}

/// Returns whether the figure `name`, `measured`, matches the figure recorded, `was`.
fn within(name: &str, measured: u64, was: u64) -> bool {
    if MEMORY.contains(&name) {
        return measured == was;
    }
    let mut allowed = was * TOLERANCE_PERCENT / 100;
    if name.ends_with("peak-rss-kib") {
        allowed = allowed.max(RESIDENT_SLACK_KIB);
    }
    measured.abs_diff(was) <= allowed
}

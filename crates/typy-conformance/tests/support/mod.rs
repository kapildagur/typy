//! What the suite's tests share: the settings of the suite in this checkout.

use std::env;
use std::path::{Path, PathBuf};

use typy_conformance::Settings;

/// Returns the root of the repository.
pub(crate) fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Returns the settings of the suite: the CPython `TYPY_CONFORMANCE_PYTHON` names, the
/// homes `make runtimes` lays out, and recording when `TYPY_CONFORMANCE_RECORD` is set.
pub(crate) fn settings(record: bool) -> Settings {
    Settings {
        python: env::var_os("TYPY_CONFORMANCE_PYTHON").unwrap_or_else(|| "python3.15".into()),
        home: root().join("build/home"),
        measured_home: root().join("build/conformance/home"),
        record,
    }
}

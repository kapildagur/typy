//! What the suite's tests share: the settings of the suite in this checkout.

use std::env;
use std::path::{Path, PathBuf};

use typy_conformance::{Settings, interpreter};

/// Returns the root of the repository.
pub(crate) fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Returns the settings of the suite for the programs in `programs`, with this machine's
/// figures in `machine`: the CPython `TYPY_CONFORMANCE_PYTHON` names, and the homes
/// `make runtimes` lays out.
pub(crate) fn settings(programs: &Path, machine: &Path, record: bool) -> Settings {
    let python = env::var_os("TYPY_CONFORMANCE_PYTHON").unwrap_or_else(|| "python3.15".into());
    Settings {
        interpreter: interpreter(&python),
        python,
        home: root().join("build/home"),
        measured_home: root().join("build/conformance/home"),
        programs: programs.to_path_buf(),
        machine: machine.to_path_buf(),
        record,
    }
}

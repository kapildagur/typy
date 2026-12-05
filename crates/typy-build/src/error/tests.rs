use std::error::Error;
use std::io;
use std::os::unix::process::ExitStatusExt;
use std::path::PathBuf;
use std::process::ExitStatus;

use super::BuildError;

#[test]
fn each_error_names_what_was_wrong_and_how_to_fix_it() {
    let cases = [
        (
            BuildError::Executable(io::Error::other("no /proc")),
            "the path of the running typy is unknown, so its home is too: no /proc; set \
             TYPY_HOME to the folder TyPy is installed in",
        ),
        (
            BuildError::MissingRuntime {
                archive: PathBuf::from("/opt/typy/lib/typy/t/libtypy_runtime.a"),
            },
            "the runtime archive /opt/typy/lib/typy/t/libtypy_runtime.a is missing; set \
             TYPY_HOME to the folder TyPy is installed in",
        ),
        (
            BuildError::LinkerNotStarted {
                linker: "musl-gcc".to_owned(),
                source: io::Error::from(io::ErrorKind::NotFound),
            },
            "the linker driver musl-gcc did not start: entity not found; install musl's \
             tools, such as Debian's musl-tools",
        ),
        (
            BuildError::LinkerFailed {
                linker: "musl-gcc".to_owned(),
                status: ExitStatus::from_raw(1 << 8),
                stderr: "ld: cannot find -lc".to_owned(),
            },
            "the linker driver musl-gcc failed with exit status: 1:\nld: cannot find -lc",
        ),
        (
            BuildError::Io {
                path: PathBuf::from("out/hello"),
                source: io::Error::from(io::ErrorKind::PermissionDenied),
            },
            "out/hello: permission denied",
        ),
    ];
    for (error, message) in cases {
        assert_eq!(error.to_string(), message);
    }
}

#[test]
fn an_error_of_the_system_is_the_source_of_the_error_that_wraps_it() {
    let wrapping = [
        BuildError::Executable(io::Error::other("cause")),
        BuildError::LinkerNotStarted {
            linker: "musl-gcc".to_owned(),
            source: io::Error::other("cause"),
        },
        BuildError::Io {
            path: PathBuf::from("out"),
            source: io::Error::other("cause"),
        },
    ];
    for error in wrapping {
        assert_eq!(
            error.source().map(ToString::to_string).as_deref(),
            Some("cause")
        );
    }
    let alone = [
        BuildError::MissingRuntime {
            archive: PathBuf::from("a"),
        },
        BuildError::LinkerFailed {
            linker: "musl-gcc".to_owned(),
            status: ExitStatus::from_raw(1 << 8),
            stderr: String::new(),
        },
    ];
    for error in alone {
        assert!(error.source().is_none());
    }
}

use std::io;
use std::os::unix::process::ExitStatusExt;
use std::path::PathBuf;
use std::process::ExitStatus;

use typy_build::BuildError;
use typy_diagnostics::Code;
use typy_lexer::Span;
use typy_parser::{ErrorClass, SyntaxError};

use super::{CLASSES, build, syntax};

#[test]
fn each_class_of_cpython_s_errors_has_its_code_and_keeps_its_place() {
    for (class, code) in CLASSES {
        let error = SyntaxError::new(class, "a message".to_owned(), Span::new(3, 5));
        let diagnostic = syntax(&error);
        assert_eq!(
            (diagnostic.code(), diagnostic.message(), diagnostic.span()),
            (code, "a message", 3..5)
        );
    }
}

#[test]
fn an_error_cpython_raises_without_a_place_has_none() {
    let error = SyntaxError::without_place(
        ErrorClass::UnicodeEncodeError,
        "'utf-8' codec can't encode character '\\ud800'".to_owned(),
    );
    let diagnostic = syntax(&error);
    assert_eq!(
        (diagnostic.code(), diagnostic.is_placed()),
        (Code::UNICODE_ENCODE_ERROR, false)
    );
}

#[test]
fn each_error_of_a_link_has_the_code_of_who_can_fix_it() {
    let cases = [
        (
            BuildError::Executable(io::Error::other("no /proc")),
            Code::MISSING_RUNTIME,
        ),
        (
            BuildError::MissingRuntime {
                archive: PathBuf::from("lib/typy/t/libtypy_runtime.a"),
            },
            Code::MISSING_RUNTIME,
        ),
        (
            BuildError::LinkerNotStarted {
                linker: "musl-gcc".to_owned(),
                source: io::Error::from(io::ErrorKind::NotFound),
            },
            Code::MISSING_LINKER,
        ),
        (
            BuildError::LinkerFailed {
                linker: "musl-gcc".to_owned(),
                status: ExitStatus::from_raw(1 << 8),
                stderr: "ld: bad object".to_owned(),
            },
            Code::INTERNAL,
        ),
        (
            BuildError::Io {
                path: PathBuf::from("out/hello"),
                source: io::Error::from(io::ErrorKind::PermissionDenied),
            },
            Code::OUTPUT_UNWRITABLE,
        ),
    ];
    for (error, code) in cases {
        let diagnostic = build(&error);
        assert_eq!(
            (diagnostic.code(), diagnostic.is_placed()),
            (code, false),
            "{error}"
        );
    }
}

#[test]
fn a_failed_link_is_an_internal_error_and_an_unwritable_output_names_its_path() {
    let failed = build(&BuildError::LinkerFailed {
        linker: "musl-gcc".to_owned(),
        status: ExitStatus::from_raw(1 << 8),
        stderr: "ld: bad object".to_owned(),
    });
    assert_eq!(
        failed.message(),
        "internal error: the linker driver musl-gcc failed with exit status: 1:\nld: bad \
         object; please report it"
    );
    let unwritable = build(&BuildError::Io {
        path: PathBuf::from("out/hello"),
        source: io::Error::from(io::ErrorKind::PermissionDenied),
    });
    assert_eq!(
        unwritable.message(),
        "out/hello cannot be written: permission denied"
    );
}

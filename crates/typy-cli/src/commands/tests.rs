use std::io;
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::ExitStatus;

use super::{NOT_STARTED, finished};

#[test]
fn run_ends_with_the_program_s_status_or_a_shell_s() {
    let program = Path::new("/tmp/hello");
    let cases = [
        (Ok(ExitStatus::from_raw(0)), 0),
        (Ok(ExitStatus::from_raw(3 << 8)), 3),
        // SIGKILL, 9, ends the program: a shell gives 128 + 9.
        (Ok(ExitStatus::from_raw(9)), 137),
        (
            Err(io::Error::from(io::ErrorKind::PermissionDenied)),
            NOT_STARTED,
        ),
    ];
    for (status, code) in cases {
        assert_eq!(finished(program, status), code);
    }
}

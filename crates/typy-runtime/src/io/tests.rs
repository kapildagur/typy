use std::sync::Mutex;

use super::{CAPACITY, flush, set_terminal, write};
use crate::str::{Str, typy_write_stdout};
use crate::tests::serial;

/// What the tests have written to standard output.
pub(super) static CAPTURED: Mutex<Vec<u8>> = Mutex::new(Vec::new());

/// What the tests have written to standard error.
pub(super) static CAPTURED_ERROR: Mutex<Vec<u8>> = Mutex::new(Vec::new());

/// Returns what the tests wrote to standard error since the last call, and forgets it.
pub(crate) fn written_error() -> Vec<u8> {
    std::mem::take(
        &mut *CAPTURED_ERROR
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner),
    )
}

/// Returns what was written since the last call, and forgets it.
pub(crate) fn written() -> Vec<u8> {
    std::mem::take(
        &mut *CAPTURED
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner),
    )
}

#[test]
fn output_waits_in_the_buffer_until_it_is_flushed() {
    let _state = serial();
    set_terminal(false);
    flush();
    written();
    typy_write_stdout(Str::from_ascii(b"3\n"));
    assert_eq!(written(), b"");
    flush();
    assert_eq!(written(), b"3\n");
}

#[test]
fn a_terminal_gets_each_line_as_it_ends() {
    let _state = serial();
    flush();
    written();
    set_terminal(true);
    write(b"a");
    assert_eq!(written(), b"");
    write(b"b\n");
    assert_eq!(written(), b"ab\n");
    set_terminal(false);
}

#[test]
fn a_full_buffer_is_flushed_first_and_a_write_larger_than_it_goes_straight_out() {
    let _state = serial();
    set_terminal(false);
    flush();
    written();
    write(&[b'x'; CAPACITY - 1]);
    write(b"yz");
    assert_eq!(written().len(), CAPACITY - 1);
    write(&vec![b'w'; CAPACITY + 1]);
    let out = written();
    assert_eq!(out.len(), 2 + CAPACITY + 1);
    assert!(out.starts_with(b"yz"));
}

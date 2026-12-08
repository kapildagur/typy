//! Standard output's buffer, flushed by line when it is a terminal and by blocks of 8 KiB
//! otherwise, as CPython buffers it, and at the program's finish; and standard error,
//! which is not buffered.

#![allow(unsafe_code, reason = "the C library writes the buffer to its file")]

#[cfg(test)]
pub(crate) mod tests;

use core::cell::UnsafeCell;

use crate::state::Global;
use crate::str::Str;

/// The size of the buffer.
const CAPACITY: usize = 8192;

/// The buffer of standard output.
struct Output {
    bytes: [u8; CAPACITY],
    length: usize,
    terminal: bool,
}

static OUTPUT: Global<Output> = Global(UnsafeCell::new(Output {
    bytes: [0; CAPACITY],
    length: 0,
    terminal: false,
}));

/// Sets whether standard output is a terminal, which flushes it at each line.
pub(crate) fn set_terminal(terminal: bool) {
    OUTPUT.get().terminal = terminal;
}

/// Writes the `str` `text` to standard output.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_write_stdout(text: Str) {
    write(text.bytes());
}

/// Writes `bytes` to standard output's buffer, flushing it when it fills or, on a
/// terminal, when a line ends.
pub(crate) fn write(bytes: &[u8]) {
    let output = OUTPUT.get();
    if output.length + bytes.len() > CAPACITY {
        flush();
    }
    let output = OUTPUT.get();
    if bytes.len() > CAPACITY {
        emit(bytes);
    } else {
        output.bytes[output.length..output.length + bytes.len()].copy_from_slice(bytes);
        output.length += bytes.len();
    }
    if output.terminal && bytes.contains(&b'\n') {
        flush();
    }
}

/// Writes what the buffer holds to standard output, and empties it.
pub(crate) fn flush() {
    let output = OUTPUT.get();
    let length = output.length;
    output.length = 0;
    emit(&output.bytes[..length]);
}

/// Writes `bytes` to standard error at once.
pub(crate) fn write_error(bytes: &[u8]) {
    send(2, bytes);
}

/// Writes `bytes` to standard output.
fn emit(bytes: &[u8]) {
    send(1, bytes);
}

/// Writes `bytes` to the file `descriptor`, all of them, unless the file refuses them.
#[cfg(not(test))]
fn send(descriptor: core::ffi::c_int, mut bytes: &[u8]) {
    while !bytes.is_empty() {
        // SAFETY: the buffer is `bytes`, and the count its length.
        let written = unsafe { crate::libc::write(descriptor, bytes.as_ptr().cast(), bytes.len()) };
        let Ok(written) = usize::try_from(written) else {
            return;
        };
        bytes = &bytes[written..];
    }
}

/// Keeps what the tests write to standard output and to standard error, as a test's
/// output is not the program's.
#[cfg(test)]
fn send(descriptor: core::ffi::c_int, bytes: &[u8]) {
    let captured = if descriptor == 1 {
        &tests::CAPTURED
    } else {
        &tests::CAPTURED_ERROR
    };
    captured
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .extend_from_slice(bytes);
}

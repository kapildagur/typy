//! The start and the finish of a program, which its `main` calls around `__main__`.

#![allow(
    unsafe_code,
    reason = "the C library says whether standard output is a terminal"
)]

#[cfg(test)]
mod tests;

use core::ffi::c_int;

use crate::{alloc, io, libc};

/// Starts the program: standard output is flushed by line when it is a terminal.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_start() {
    // SAFETY: `isatty` reads no memory of the caller's.
    let terminal = unsafe { libc::isatty(1) } == 1;
    io::set_terminal(terminal);
}

/// Finishes the program: flushes standard output, frees the pages of memory, and returns
/// the exit status, 0, or 3 when the runtime counts leaks and finds some (NFR-17).
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_finish() -> c_int {
    io::flush();
    #[cfg(feature = "leak-check")]
    if alloc::live() != 0 {
        alloc::release_pages();
        let message = b"typy: memory leaked\n";
        // SAFETY: the buffer is the message, and its length is the message's.
        unsafe { libc::write(2, message.as_ptr().cast(), message.len()) };
        return 3;
    }
    alloc::release_pages();
    0
}

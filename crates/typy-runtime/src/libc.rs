//! The functions of the C library the runtime calls, declared here, as the crate depends
//! on nothing but `core`. musl and glibc both provide each (ADR-0042).

#![allow(
    unsafe_code,
    reason = "a function of C is declared and called unsafely"
)]

use core::ffi::{c_int, c_void};

unsafe extern "C" {
    /// Returns `size` bytes aligned to `alignment`, or null when memory is out.
    pub(crate) fn aligned_alloc(alignment: usize, size: usize) -> *mut c_void;
    /// Frees what `aligned_alloc` gave.
    pub(crate) fn free(pointer: *mut c_void);
    /// Writes `count` bytes to the file `descriptor`; the tests capture their output.
    #[cfg(any(not(test), feature = "leak-check"))]
    pub(crate) fn write(descriptor: c_int, buffer: *const c_void, count: usize) -> isize;
    /// Returns 1 when the file `descriptor` is a terminal.
    pub(crate) fn isatty(descriptor: c_int) -> c_int;
    /// Ends the process with `status`, which no test does.
    #[cfg(not(test))]
    pub(crate) fn exit(status: c_int) -> !;
}

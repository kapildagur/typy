//! The functions of the C library the runtime calls, declared here, as the crate depends
//! on nothing but `core`. musl and glibc both provide each (ADR-0042).

#![allow(
    unsafe_code,
    reason = "a function of C is declared and called unsafely"
)]

#[cfg(any(test, feature = "leak-check"))]
use core::ffi::c_char;
use core::ffi::{c_int, c_void};

/// The resource of `getrlimit` that is the size of the main thread's stack.
pub(crate) const RLIMIT_STACK: c_int = 3;

/// A limit of a resource: the soft limit, which the process keeps to, and the hard one.
#[repr(C)]
pub(crate) struct Rlimit {
    pub(crate) current: u64,
    pub(crate) maximum: u64,
}

/// The flag of `open` that opens a file for reading only.
#[cfg(any(test, feature = "leak-check"))]
pub(crate) const O_RDONLY: c_int = 0;

unsafe extern "C" {
    /// Returns `size` bytes aligned to `alignment`, or null when memory is out.
    pub(crate) fn aligned_alloc(alignment: usize, size: usize) -> *mut c_void;
    /// Frees what `aligned_alloc` gave.
    pub(crate) fn free(pointer: *mut c_void);
    /// Writes `count` bytes to the file `descriptor`; the tests capture their output.
    #[cfg(any(not(test), feature = "leak-check"))]
    pub(crate) fn write(descriptor: c_int, buffer: *const c_void, count: usize) -> isize;
    /// Writes the limit of `resource` to `limit`, and returns 0, or -1.
    pub(crate) fn getrlimit(resource: c_int, limit: *mut Rlimit) -> c_int;
    /// Returns 1 when the file `descriptor` is a terminal.
    pub(crate) fn isatty(descriptor: c_int) -> c_int;
    /// Opens the file at the C string `path` with `flags`, and returns its descriptor,
    /// or -1.
    #[cfg(any(test, feature = "leak-check"))]
    pub(crate) fn open(path: *const c_char, flags: c_int, ...) -> c_int;
    /// Reads at most `count` bytes of the file `descriptor` into `buffer`, and returns how
    /// many it read, or -1.
    #[cfg(any(test, feature = "leak-check"))]
    pub(crate) fn read(descriptor: c_int, buffer: *mut c_void, count: usize) -> isize;
    /// Closes the file `descriptor`.
    #[cfg(any(test, feature = "leak-check"))]
    pub(crate) fn close(descriptor: c_int) -> c_int;
    /// Ends the process with `status`, which no test does.
    #[cfg(not(test))]
    pub(crate) fn exit(status: c_int) -> !;
}

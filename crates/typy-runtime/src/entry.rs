//! The start and the finish of a program, which its `main` calls around `__main__`, and
//! the figures the runtime built with `leak-check` reports when the program ends.

#![allow(
    unsafe_code,
    reason = "the C library says whether standard output is a terminal"
)]

#[cfg(test)]
mod tests;

use core::ffi::c_int;
use core::sync::atomic::{AtomicUsize, Ordering};

use crate::{alloc, exception, io, libc};

/// The stack's size assumed when its limit is unlimited, as Linux gives a main thread by
/// default.
const DEFAULT_STACK: u64 = 8 << 20;

/// The stack below the limit kept for the runtime's own frames and for what lies above
/// `typy_start`'s frame: `main`'s, the arguments and the environment (FUN-02).
const MARGIN: u64 = 64 << 10;

/// The lowest address a function's frame may start at; a function whose frame starts
/// below it raises `RecursionError`. Generated code reads it as the word
/// `typy_stack_limit`, which `typy_start` sets; it is 0, no limit, until then.
#[unsafe(export_name = "typy_stack_limit")]
static STACK_LIMIT: AtomicUsize = AtomicUsize::new(0);

/// The longest text of the figures: three lines of a name, a space, at most 20 digits
/// and a newline.
#[cfg(any(test, feature = "leak-check"))]
const FIGURES_LENGTH: usize = 128;

/// The file descriptor the conformance suite opens to read the figures (NFR-42).
#[cfg(feature = "leak-check")]
const FIGURES: c_int = 3;

/// Starts the program: standard output is flushed by line when it is a terminal, and the
/// stack's limit is set from where this frame lies and the size the process may grow its
/// stack to.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_start() {
    // SAFETY: `isatty` reads no memory of the caller's.
    let terminal = unsafe { libc::isatty(1) } == 1;
    io::set_terminal(terminal);
    let mut limit = libc::Rlimit {
        current: u64::MAX,
        maximum: u64::MAX,
    };
    // SAFETY: `getrlimit` writes the limit to the structure it is given; on failure it
    // leaves it as it is, unlimited.
    unsafe { libc::getrlimit(libc::RLIMIT_STACK, &raw mut limit) };
    let marker = 0_u8;
    let here = core::ptr::from_ref(&marker) as usize;
    STACK_LIMIT.store(stack_limit(here, limit.current), Ordering::Relaxed);
}

/// Returns the lowest address a frame may start at on a stack that grows down from
/// `here` and may take `size` bytes, or `DEFAULT_STACK` when it is unlimited, less the
/// margin.
fn stack_limit(here: usize, size: u64) -> usize {
    let size = if size == u64::MAX {
        DEFAULT_STACK
    } else {
        size
    };
    let usable = usize::try_from(size.saturating_sub(MARGIN)).unwrap_or(usize::MAX);
    here.saturating_sub(usable)
}

/// Finishes the program: flushes standard output, frees the pages of memory, and returns
/// the exit status: 0, or 1 after an exception nothing caught (STD-07), or 3 when the
/// runtime counts leaks and finds some (NFR-17).
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_finish() -> c_int {
    io::flush();
    #[cfg(feature = "leak-check")]
    {
        let figures = Figures::of(alloc::counts(), peak_rss_kib());
        let text = figures.text();
        // SAFETY: the buffer is the figures' text, and its length is the text's. A
        // program started without the descriptor open writes nothing, as the write
        // fails.
        unsafe { libc::write(FIGURES, text.as_ptr().cast(), text.len()) };
    }
    #[cfg(feature = "leak-check")]
    if alloc::live() != 0 {
        alloc::release_pages();
        let message = b"typy: memory leaked\n";
        // SAFETY: the buffer is the message, and its length is the message's.
        unsafe { libc::write(2, message.as_ptr().cast(), message.len()) };
        return 3;
    }
    alloc::release_pages();
    c_int::from(exception::uncaught())
}

/// Returns the peak resident memory of the program, in KiB: the line `VmHWM` of
/// `/proc/self/status`, the peak of the program's own memory, which `exec` starts afresh.
/// `getrusage` keeps the peak of what the process ran before `exec`, such as the shell
/// that started it, so it does not serve. A status that cannot be read gives 0.
#[cfg(any(test, feature = "leak-check"))]
fn peak_rss_kib() -> usize {
    let mut status = [0_u8; 4096];
    // SAFETY: the path is a C string, and `read` writes at most the buffer's length; a
    // failed `open` gives -1, which `read` and `close` refuse without harm.
    let length = unsafe {
        let file = libc::open(c"/proc/self/status".as_ptr(), libc::O_RDONLY);
        let length = libc::read(file, status.as_mut_ptr().cast(), status.len());
        libc::close(file);
        length
    };
    peak_in(&status[..usize::try_from(length).unwrap_or(0)])
}

/// Returns the number of the line `VmHWM:` of the process status `status`, or 0 when it
/// has none.
#[cfg(any(test, feature = "leak-check"))]
fn peak_in(status: &[u8]) -> usize {
    status
        .split(|&byte| byte == b'\n')
        .find_map(|line| line.strip_prefix(b"VmHWM:"))
        .map_or(0, |rest| {
            rest.iter()
                .filter(|byte| byte.is_ascii_digit())
                .fold(0, |number, &digit| number * 10 + usize::from(digit - b'0'))
        })
}

/// The figures of a program, as text: one line for each, its name and its value.
#[cfg(any(test, feature = "leak-check"))]
struct Figures {
    bytes: [u8; FIGURES_LENGTH],
    length: usize,
}

#[cfg(any(test, feature = "leak-check"))]
impl Figures {
    /// Returns the figures of `counts` and of the peak resident memory `rss_kib`.
    fn of(counts: alloc::Counts, rss_kib: usize) -> Self {
        let mut figures = Self {
            bytes: [0; FIGURES_LENGTH],
            length: 0,
        };
        figures.line(b"allocations", counts.allocations);
        figures.line(b"peak-heap-bytes", counts.peak_heap_bytes);
        figures.line(b"peak-rss-kib", rss_kib);
        figures
    }

    /// Adds the line of the figure `name`, `value` in decimal.
    fn line(&mut self, name: &[u8], value: usize) {
        let mut digits = [0_u8; 20];
        let mut start = digits.len();
        let mut rest = value;
        loop {
            start -= 1;
            digits[start] = b"0123456789"[rest % 10];
            rest /= 10;
            if rest == 0 {
                break;
            }
        }
        for part in [name, b" ", &digits[start..], b"\n"] {
            self.bytes[self.length..self.length + part.len()].copy_from_slice(part);
            self.length += part.len();
        }
    }

    /// Returns the text.
    fn text(&self) -> &[u8] {
        &self.bytes[..self.length]
    }
}

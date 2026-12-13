//! The exception being raised (ADR-0041): its class and message, and its traceback, a
//! line for each frame it leaves, which the program's `main` writes to standard error as
//! CPython writes an exception nothing catches (EXC-24, STD-07).
//!
//! The class, the message and each frame's place are constants of the program or of the
//! runtime, or a message the runtime builds in a buffer of its own, so raising allocates
//! nothing but for `float()`'s message, which quotes a whole text and is freed once
//! written. The traceback keeps a run of the same place
//! as one entry with its count, as a recursion repeats one line, and CPython writes such
//! a run as three lines and a count of the rest.

#![allow(
    unsafe_code,
    reason = "the code generator's constants are read through their addresses"
)]

#[cfg(test)]
pub(crate) mod tests;

use core::cell::UnsafeCell;
use core::ptr;

use crate::state::Global;
use crate::{alloc, io};

/// The runs of places a traceback keeps. A program CPython runs without
/// `RecursionError` is fewer than 1,000 frames deep, so its traceback fits.
const CAPACITY: usize = 1024;

/// The lines of a run CPython writes before it counts the rest.
const CUTOFF: u32 = 3;

/// The bytes a message built as the program runs may take in its buffer, which each
/// caller's message fits: the longest is `int()`'s for an invalid literal, which quotes
/// 200 code points of a `repr()`, each of up to four bytes. `float()`'s, which quotes a
/// whole text, is allocated instead.
const MESSAGE: usize = 1024;

/// A text the code generator or the runtime lays out as a constant: its address and its
/// length in bytes, passed in two registers.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub(crate) struct Text {
    pointer: *const u8,
    length: usize,
}

impl Text {
    /// Returns the text of the constant `bytes`.
    pub(crate) const fn of(bytes: &'static [u8]) -> Self {
        Self {
            pointer: bytes.as_ptr(),
            length: bytes.len(),
        }
    }

    /// Returns the bytes of the text.
    fn bytes(&self) -> &'static [u8] {
        // SAFETY: a text is a constant of the program or of the runtime, which lives as
        // long as the program, of `length` bytes from `pointer`.
        unsafe { core::slice::from_raw_parts(self.pointer, self.length) }
    }
}

/// A place an exception leaves a frame at, a constant of the program: the path of the
/// source, the name of the function, `<module>` for the module's code, and the line.
#[repr(C)]
#[derive(Debug)]
pub(crate) struct Site {
    pub(crate) path: Text,
    pub(crate) function: Text,
    pub(crate) line: u32,
}

impl Site {
    /// Returns whether the site names the same place as `other`, as CPython compares
    /// the lines of a traceback: by path, line and function.
    fn same(&self, other: &Self) -> bool {
        self.line == other.line
            && self.path.bytes() == other.path.bytes()
            && self.function.bytes() == other.function.bytes()
    }
}

/// A run of frames at the same place, the innermost first.
#[derive(Clone, Copy)]
struct Run {
    site: *const Site,
    count: u32,
}

/// The class and the message of the exception being raised, how to free the message
/// when it is an allocation the exception owns, and whether one reached the program's
/// end. Only `raise_allocated` sets `free`, so a program links the allocator's freeing
/// for a message only when it makes one.
struct Raised {
    class: Text,
    message: Text,
    free: Option<fn(Text)>,
    uncaught: bool,
}

impl Raised {
    /// Frees the message when the exception owns it, which leaves the message empty.
    fn release(&mut self) {
        if let Some(free) = self.free.take() {
            free(self.message);
        }
        self.message = Text::of(b"");
    }
}

static RAISED: Global<Raised> = Global(UnsafeCell::new(Raised {
    class: Text::of(b""),
    message: Text::of(b""),
    free: None,
    uncaught: false,
}));

/// The traceback of the exception being raised: its runs, the innermost first. It starts
/// as zeros, so the program's file holds none of its bytes.
struct Traceback {
    runs: [Run; CAPACITY],
    length: usize,
}

static TRACEBACK: Global<Traceback> = Global(UnsafeCell::new(Traceback {
    runs: [Run {
        site: ptr::null(),
        count: 0,
    }; CAPACITY],
    length: 0,
}));

/// Raises an exception of the built-in class named `class`, with `message`, which may be
/// empty: the function that calls it returns that it raised.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_raise(class: Text, message: Text) {
    let raised = RAISED.get();
    raised.release();
    raised.class = class;
    raised.message = message;
    TRACEBACK.get().length = 0;
}

/// Raises `RecursionError: maximum recursion depth exceeded`, as a function whose frame
/// passes the stack's limit does (FUN-02).
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_raise_recursion() {
    raise(b"RecursionError", b"maximum recursion depth exceeded");
}

/// Raises the exception of the runtime's constants `class` and `message`.
pub(crate) fn raise(class: &'static [u8], message: &'static [u8]) {
    typy_raise(Text::of(class), Text::of(message));
}

/// The message of the exception being raised when the runtime builds it from its parts,
/// as `ord() expected a character, but string of length 2 found`.
struct Built {
    bytes: [u8; MESSAGE],
}

static BUILT: Global<Built> = Global(UnsafeCell::new(Built {
    bytes: [0; MESSAGE],
}));

/// Raises an exception of the built-in class named by the constant `class`, whose
/// message is `parts` joined, written to a buffer that lives as long as the program,
/// which each caller's message fits.
pub(crate) fn raise_built(class: &'static [u8], parts: &[&[u8]]) {
    let built = BUILT.get();
    let mut length = 0;
    for part in parts {
        let taken = part.len().min(MESSAGE - length);
        built.bytes[length..length + taken].copy_from_slice(&part[..taken]);
        length += taken;
    }
    let message = Text {
        pointer: built.bytes.as_ptr(),
        length,
    };
    typy_raise(Text::of(class), message);
}

/// Raises an exception of the built-in class named by the constant `class`, whose
/// message is `parts` joined, of any length, written to an allocation the exception
/// frees once it is written or when another exception replaces it.
pub(crate) fn raise_allocated(class: &'static [u8], parts: &[&[u8]]) {
    let length = parts.iter().map(|part| part.len()).sum();
    let pointer = alloc::allocate(length).cast::<u8>();
    // SAFETY: the allocation holds `length` bytes, which nothing else reads.
    let bytes = unsafe { core::slice::from_raw_parts_mut(pointer, length) };
    let mut written = 0;
    for part in parts {
        bytes[written..written + part.len()].copy_from_slice(part);
        written += part.len();
    }
    typy_raise(Text::of(class), Text { pointer, length });
    RAISED.get().free = Some(free_allocated);
}

/// Frees the message `raise_allocated` allocated.
fn free_allocated(message: Text) {
    // SAFETY: the message is what `allocate` gave for its length, and the exception no
    // longer reads it.
    unsafe { alloc::deallocate(message.pointer.cast_mut().cast(), message.length) };
}

/// Adds the frame the exception being raised leaves at `site` to its traceback. When the
/// traceback is full, the outermost frame takes the last run's place, so the frame of
/// the module's code is written last, as CPython writes it.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_traceback_add(site: &'static Site) {
    let traceback = TRACEBACK.get();
    if let Some(last) = traceback.runs[..traceback.length].last_mut() {
        // SAFETY: each run's site is a constant the program passed.
        if unsafe { &*last.site }.same(site) {
            last.count += 1;
            return;
        }
    }
    if traceback.length == CAPACITY {
        traceback.length -= 1;
    }
    traceback.runs[traceback.length] = Run { site, count: 1 };
    traceback.length += 1;
}

/// Writes the exception that reached the program's end to standard error, as CPython
/// writes it: its traceback, the outermost frame first, then its class and message; and
/// makes the program's exit status 1.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_report_uncaught() {
    let raised = RAISED.get();
    raised.uncaught = true;
    let traceback = TRACEBACK.get();
    if traceback.length > 0 {
        io::write_error(b"Traceback (most recent call last):\n");
    }
    for run in traceback.runs[..traceback.length].iter().rev() {
        // SAFETY: each run's site is a constant the program passed.
        let site = unsafe { &*run.site };
        for _ in 0..run.count.min(CUTOFF) {
            frame(site);
        }
        if run.count > CUTOFF {
            let more = run.count - CUTOFF;
            io::write_error(b"  [Previous line repeated ");
            number(more);
            let plural: &[u8] = if more > 1 { b"s" } else { b"" };
            for part in [b" more time".as_slice(), plural, b"]\n"] {
                io::write_error(part);
            }
        }
    }
    io::write_error(raised.class.bytes());
    let message = raised.message.bytes();
    if !message.is_empty() {
        for part in [b": ".as_slice(), message] {
            io::write_error(part);
        }
    }
    io::write_error(b"\n");
    raised.release();
    traceback.length = 0;
}

/// Returns whether an exception reached the program's end.
pub(crate) fn uncaught() -> bool {
    RAISED.get().uncaught
}

/// Writes the line of a frame at `site`: `  File "PATH", line N, in NAME`.
fn frame(site: &Site) {
    for part in [b"  File \"".as_slice(), site.path.bytes(), b"\", line "] {
        io::write_error(part);
    }
    number(site.line);
    for part in [b", in ".as_slice(), site.function.bytes(), b"\n"] {
        io::write_error(part);
    }
}

/// Writes `value` in decimal to standard error.
fn number(value: u32) {
    let mut digits = [0_u8; 20];
    io::write_error(decimal(value.into(), &mut digits));
}

/// Returns `value` in decimal, written at the end of `digits`.
pub(crate) fn decimal(value: u64, digits: &mut [u8; 20]) -> &[u8] {
    let mut start = digits.len();
    let mut rest = value;
    loop {
        start -= 1;
        digits[start] = b"0123456789"[usize::try_from(rest % 10).unwrap_or(0)];
        rest /= 10;
        if rest == 0 {
            break;
        }
    }
    &digits[start..]
}

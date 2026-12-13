//! `float()` of a `str`, as CPython's `PyFloat_FromString` reads it. Each code point is
//! first read as an ASCII byte, as `int()` reads it: itself when ASCII, a space for
//! Unicode white space, and its ASCII digit for a Unicode decimal digit. ASCII white
//! space at either end is dropped, then single underscores between digits, and the rest
//! is a decimal number, an infinity or a NaN, with a sign or without, which `core`'s
//! parser rounds to the nearest double, as CPython's `dtoa` does. A text it does not read
//! raises `ValueError`, whose message quotes the whole `repr()` of the text.

#![allow(
    unsafe_code,
    reason = "a scratch area for a long text is allocated and freed"
)]

#[cfg(test)]
mod tests;

use super::repr::typy_str_repr;
use super::to_int::Cursor;
use super::{Str, typy_str_release};
use crate::alloc;
use crate::exception::raise_allocated;

/// The bytes of a text read on the stack; a longer one is read in an allocation.
const STACK: usize = 64;

/// Gives, in `result`, `float(text)`, and returns whether it raised `ValueError: could
/// not convert string to float: ...` instead, for a text CPython does not read as a
/// `float`.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_str_to_float(text: Str, result: &mut f64) -> bool {
    let bytes = text.bytes();
    let Some(value) = with_scratch(bytes.len(), |scratch| parsed(bytes, scratch)) else {
        let quoted = typy_str_repr(text);
        raise_allocated(
            b"ValueError",
            &[b"could not convert string to float: ", quoted.bytes()],
        );
        typy_str_release(quoted);
        return true;
    };
    *result = value;
    false
}

/// Returns what `work` returns of a scratch area of `length` bytes: on the stack for
/// `STACK` bytes or fewer, else allocated and freed once `work` returns.
fn with_scratch<R>(length: usize, work: impl FnOnce(&mut [u8]) -> R) -> R {
    let mut stack = [0_u8; STACK];
    let allocated = (length > STACK).then(|| alloc::allocate(length).cast::<u8>());
    let scratch: &mut [u8] = match allocated {
        // SAFETY: the allocation holds `length` bytes.
        Some(pointer) => unsafe { core::slice::from_raw_parts_mut(pointer, length) },
        None => &mut stack[..length],
    };
    let result = work(scratch);
    if let Some(pointer) = allocated {
        // SAFETY: the scratch area is what `allocate` gave for its length, and is no
        // longer read.
        unsafe { alloc::deallocate(pointer.cast(), length) };
    }
    result
}

/// Returns the double CPython reads `text`, generalized UTF-8, as, written in ASCII into
/// `scratch`, which holds a byte for each of its bytes, or `None` when it reads none.
fn parsed(text: &[u8], scratch: &mut [u8]) -> Option<f64> {
    let mut cursor = Cursor::new(text);
    let mut length = 0;
    while !cursor.at_end() {
        scratch[length] = cursor.peek();
        length += 1;
        cursor.advance();
    }
    let ascii = &mut scratch[..length];
    let start = ascii.iter().position(|&byte| !space(byte))?;
    let end = ascii.len() - ascii.iter().rev().take_while(|&&byte| space(byte)).count();
    let number = without_underscores(&mut ascii[start..end])?;
    // Each byte is below 0x80, as `Cursor` reads every code point as ASCII.
    core::str::from_utf8(number).expect("ASCII").parse().ok()
}

/// Returns whether `byte` is ASCII white space, as `Py_ISSPACE` tells it.
fn space(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t'..=b'\r')
}

/// Returns `text` without its underscores, each of which must have a digit on either
/// side, moved to its start, or `None` when one does not.
fn without_underscores(text: &mut [u8]) -> Option<&[u8]> {
    let (mut kept, mut previous) = (0, 0_u8);
    for index in 0..text.len() {
        let byte = text[index];
        if byte == b'_' {
            if !previous.is_ascii_digit() {
                return None;
            }
        } else {
            if previous == b'_' && !byte.is_ascii_digit() {
                return None;
            }
            text[kept] = byte;
            kept += 1;
        }
        previous = byte;
    }
    (previous != b'_').then_some(&text[..kept])
}

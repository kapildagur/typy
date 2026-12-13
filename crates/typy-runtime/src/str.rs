//! `str`: 16 bytes, a text of 15 bytes or less held in them, or a reference to its text
//! on the heap (ADR-0036). A text is UTF-8 that keeps lone surrogates, with its length in
//! code points and whether it is all ASCII (ADR-0043).

#![allow(
    unsafe_code,
    reason = "a text on the heap is read and freed through its address"
)]

mod compare;
mod convert;
mod from_float;
pub(crate) mod from_int;
mod getitem;
mod join;
mod repeat;
mod repr;
#[cfg(test)]
mod tests;
mod to_float;
mod to_int;

use core::ptr;

use crate::alloc;
use crate::io;
use crate::object::Header;

/// The kind of a text's header.
pub(crate) const KIND: u32 = 2;

/// The flag of the last byte of an inline `str`.
const INLINE: u8 = 0x80;

/// The flag of a text that is all ASCII, in the last byte of an inline `str`.
const ASCII: u8 = 0x40;

/// The longest text held inline.
const INLINE_LENGTH: usize = 15;

/// A `str` value, passed and returned by value in two registers: inline, its bytes then a
/// last byte of `INLINE`, the ASCII flag and the length; on the heap, the address of its
/// `Text`, then its length in bytes, whose last byte is below `INLINE`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Str {
    words: [u64; 2],
}

/// The text of a long `str` on the heap: its header, its length in bytes and in code
/// points, whether it is all ASCII, then its bytes.
#[repr(C)]
struct Text {
    header: Header,
    length: usize,
    characters: usize,
    ascii: usize,
    bytes: [u8; 0],
}

/// The bytes a text of `length` bytes takes.
const fn size(length: usize) -> usize {
    size_of::<Text>() + length
}

impl Str {
    /// Returns the `str` of the ASCII bytes `bytes`: inline when they are 15 or fewer, else
    /// a new text on the heap.
    pub(crate) fn from_ascii(bytes: &[u8]) -> Self {
        Self::of(bytes, bytes.len(), true)
    }

    /// Returns the `str` of `bytes`, generalized UTF-8 of `characters` code points, all
    /// ASCII when `ascii`: inline when they are 15 or fewer, else a new text on the heap.
    pub(crate) fn of(bytes: &[u8], characters: usize, ascii: bool) -> Self {
        Self::filled(bytes.len(), characters, ascii, |into| {
            into.copy_from_slice(bytes);
        })
    }

    /// Returns the `str` of `length` bytes that `fill` writes, generalized UTF-8 of
    /// `characters` code points, all ASCII when `ascii`: inline when they are 15 or fewer,
    /// else a new text on the heap, which `fill` writes in place.
    pub(crate) fn filled(
        length: usize,
        characters: usize,
        ascii: bool,
        fill: impl FnOnce(&mut [u8]),
    ) -> Self {
        let allocate = |size| Some(alloc::allocate(size));
        Self::made((length, characters, ascii), fill, allocate)
            .expect("allocate ends the program when memory is out")
    }

    /// Returns the `str` `filled` returns, or `None` when memory is out for its text.
    pub(crate) fn try_filled(
        length: usize,
        characters: usize,
        ascii: bool,
        fill: impl FnOnce(&mut [u8]),
    ) -> Option<Self> {
        Self::made((length, characters, ascii), fill, alloc::try_allocate)
    }

    /// Returns the `str` of `length` bytes that `fill` writes, of `characters` code
    /// points, all ASCII when `ascii`, its text on the heap from `allocate`, or `None`
    /// when `allocate` has no memory for it.
    fn made(
        (length, characters, ascii): (usize, usize, bool),
        fill: impl FnOnce(&mut [u8]),
        allocate: impl FnOnce(usize) -> Option<*mut u64>,
    ) -> Option<Self> {
        if length <= INLINE_LENGTH {
            let mut inline = [0_u8; 16];
            fill(&mut inline[..length]);
            let flags = if ascii { INLINE | ASCII } else { INLINE };
            inline[15] = flags | u8::try_from(length).expect("15 bytes or fewer");
            return Some(Self {
                words: [
                    u64::from_ne_bytes(inline[..8].try_into().expect("8 bytes")),
                    u64::from_ne_bytes(inline[8..].try_into().expect("8 bytes")),
                ],
            });
        }
        let text = allocate(size(length))?.cast::<Text>();
        // SAFETY: the allocation holds the fields and `length` bytes after them, which
        // `fill` writes before the text is read.
        unsafe {
            text.write(Text {
                header: Header::new(KIND),
                length,
                characters,
                ascii: usize::from(ascii),
                bytes: [],
            });
            let start = ptr::addr_of_mut!((*text).bytes).cast::<u8>();
            fill(core::slice::from_raw_parts_mut(start, length));
        }
        Some(Self {
            words: [text as u64, length as u64],
        })
    }

    /// Returns the number of code points of the text.
    pub(crate) fn characters(&self) -> usize {
        if self.is_inline() {
            let bytes = self.bytes();
            return bytes.iter().filter(|&&byte| byte & 0xC0 != 0x80).count();
        }
        let text = self.words[0] as *const Text;
        // SAFETY: a `str` not inline refers to a live text.
        unsafe { (*text).characters }
    }

    /// Returns whether every code point of the text is ASCII.
    pub(crate) fn is_ascii(&self) -> bool {
        if self.is_inline() {
            return self.words[1].to_ne_bytes()[7] & ASCII != 0;
        }
        let text = self.words[0] as *const Text;
        // SAFETY: a `str` not inline refers to a live text.
        unsafe { (*text).ascii != 0 }
    }

    /// Returns whether the text is held inline.
    const fn is_inline(&self) -> bool {
        self.words[1].to_ne_bytes()[7] & INLINE != 0
    }

    /// Returns the bytes of the text.
    pub(crate) fn bytes(&self) -> &[u8] {
        if self.is_inline() {
            let length = usize::from(self.words[1].to_ne_bytes()[7] & 0x1f);
            // SAFETY: the value's 16 bytes hold the text, `length` of them.
            return unsafe {
                core::slice::from_raw_parts(self.words.as_ptr().cast::<u8>(), length)
            };
        }
        let text = self.words[0] as *const Text;
        // SAFETY: a `str` not inline refers to a live text, whose bytes follow its fields.
        unsafe {
            let start = ptr::addr_of!((*text).bytes).cast::<u8>();
            core::slice::from_raw_parts(start, (*text).length)
        }
    }
}

/// Returns the number of code points of the `str` `text`, an `int` word, as `len()`
/// counts them.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_str_len(text: Str) -> u64 {
    // A text of fewer than 2^62 code points is held inline in an `int`'s word.
    let characters = i64::try_from(text.characters()).unwrap_or(i64::MAX);
    crate::int::inline(characters)
}

/// Writes the `str` `text` to standard output.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_write_stdout(text: Str) {
    io::write(text.bytes());
}

/// Adds a reference to the `str` `text`, which counts only for a text on the heap.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_str_retain(text: Str) {
    if text.is_inline() {
        return;
    }
    let pointer = text.words[0] as *mut Text;
    // SAFETY: a `str` not inline refers to a live text the caller holds a reference to.
    unsafe { (*pointer).header.retain() };
}

/// Ends a reference to the `str` `text`, freeing a text on the heap at its last.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_str_release(text: Str) {
    if text.is_inline() {
        return;
    }
    let pointer = text.words[0] as *mut Text;
    // SAFETY: a `str` not inline refers to a live text the caller holds a reference to.
    unsafe {
        if (*pointer).header.release() {
            alloc::deallocate(pointer.cast::<u64>(), size((*pointer).length));
        }
    }
}

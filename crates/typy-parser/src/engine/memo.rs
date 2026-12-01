//! The map in which a memoized rule keeps its results, by position.

use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

use super::Mark;

/// A map from positions to what a rule found there: the memo of one rule.
pub(crate) type MarkMap<T> = HashMap<Mark, T, BuildHasherDefault<MarkHasher>>;

/// Hashes a position by one multiplication, as the keys of a memo are small numbers that
/// the input does not choose but the parser's progress does.
#[derive(Debug, Default)]
pub(crate) struct MarkHasher(u64);

impl Hasher for MarkHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.0 = (self.0.rotate_left(8) ^ u64::from(byte)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        }
    }

    fn write_usize(&mut self, value: usize) {
        self.0 = (value as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    }
}

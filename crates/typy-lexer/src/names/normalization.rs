//! Names normalized to NFKC, as CPython normalizes a name that holds a non-ASCII
//! character (LR 2.3.4, NAM-04, ADR-0025).

#[cfg(test)]
mod tests;

use std::borrow::Cow;

use super::normalization_tables::{COMBINING_CLASSES, COMPOSITIONS, DECOMPOSITIONS};

const HANGUL_FIRST: u32 = 0xAC00;
const LEAD_FIRST: u32 = 0x1100;
const VOWEL_FIRST: u32 = 0x1161;
/// The trailing consonants start one after this, since a syllable may have none.
const TAIL_BEFORE_FIRST: u32 = 0x11A7;
const LEADS: u32 = 19;
const VOWELS: u32 = 21;
const TAILS: u32 = 28;

/// Returns `name` in NFKC, so two spellings of one name compare equal; an ASCII name, which
/// NFKC leaves as it is, is borrowed.
///
/// ```
/// use typy_lexer::normalize_name;
///
/// assert_eq!(normalize_name("\u{fb01}le"), "file");
/// assert_eq!(normalize_name("caf\u{65}\u{301}"), "caf\u{e9}");
/// ```
#[must_use]
pub fn normalize_name(name: &str) -> Cow<'_, str> {
    if name.is_ascii() {
        return Cow::Borrowed(name);
    }
    let mut decomposed = Vec::with_capacity(name.len());
    for character in name.chars() {
        decompose(character, &mut decomposed);
    }
    reorder(&mut decomposed);
    Cow::Owned(compose(&decomposed).into_iter().collect())
}

/// Appends the full compatibility decomposition of `character`.
fn decompose(character: char, decomposed: &mut Vec<char>) {
    let code_point = u32::from(character);
    let syllable = code_point.wrapping_sub(HANGUL_FIRST);
    if syllable < LEADS * VOWELS * TAILS {
        decomposed.push(char_of(LEAD_FIRST + syllable / (VOWELS * TAILS)));
        decomposed.push(char_of(VOWEL_FIRST + syllable % (VOWELS * TAILS) / TAILS));
        let tail = syllable % TAILS;
        if tail != 0 {
            decomposed.push(char_of(TAIL_BEFORE_FIRST + tail));
        }
        return;
    }
    match DECOMPOSITIONS.binary_search_by_key(&code_point, |&(from, _)| from) {
        Ok(index) => decomposed.extend(DECOMPOSITIONS[index].1.chars()),
        Err(_) => decomposed.push(character),
    }
}

/// Returns the canonical combining class of `character`, 0 for a starter.
fn combining_class(character: char) -> u8 {
    let code_point = u32::from(character);
    let after = COMBINING_CLASSES.partition_point(|&(low, _, _)| low <= code_point);
    after
        .checked_sub(1)
        .map(|index| COMBINING_CLASSES[index])
        .filter(|&(_, high, _)| code_point <= high)
        .map_or(0, |(_, _, class)| class)
}

/// Puts each run of non-starters in the order of their combining classes, keeping the order
/// of equal classes: canonical ordering.
fn reorder(characters: &mut [char]) {
    let mut start = 0;
    while start < characters.len() {
        if combining_class(characters[start]) == 0 {
            start += 1;
            continue;
        }
        let length = characters[start..]
            .iter()
            .position(|&character| combining_class(character) == 0)
            .unwrap_or(characters.len() - start);
        characters[start..start + length].sort_by_key(|&character| combining_class(character));
        start += length;
    }
}

/// Joins each character into the starter before it where canonical composition joins
/// them and no character between them blocks it.
fn compose(characters: &[char]) -> Vec<char> {
    let mut composed: Vec<char> = Vec::with_capacity(characters.len());
    let mut starter: Option<usize> = None;
    let mut last_class = 0;
    for &character in characters {
        let class = combining_class(character);
        if let Some(index) = starter {
            // A character between the starter and this one is a non-starter, and blocks it
            // unless its class is lower; canonical ordering puts the highest of them last.
            let adjacent = composed.len() == index + 1;
            let unblocked = adjacent || last_class < class;
            if let Some(joined) = unblocked
                .then(|| joined(composed[index], character))
                .flatten()
            {
                composed[index] = joined;
                continue;
            }
        }
        if class == 0 {
            starter = Some(composed.len());
        }
        last_class = class;
        composed.push(character);
    }
    composed
}

/// Returns what canonical composition joins `first` and `second` into, if anything.
fn joined(first: char, second: char) -> Option<char> {
    let (first, second) = (u32::from(first), u32::from(second));
    let lead = first.wrapping_sub(LEAD_FIRST);
    let vowel = second.wrapping_sub(VOWEL_FIRST);
    if lead < LEADS && vowel < VOWELS {
        return Some(char_of(HANGUL_FIRST + (lead * VOWELS + vowel) * TAILS));
    }
    let syllable = first.wrapping_sub(HANGUL_FIRST);
    let tail = second.wrapping_sub(TAIL_BEFORE_FIRST);
    if syllable < LEADS * VOWELS * TAILS && syllable % TAILS == 0 && (1..TAILS).contains(&tail) {
        return Some(char_of(first + tail));
    }
    COMPOSITIONS
        .binary_search_by_key(&(first, second), |&(left, right, _)| (left, right))
        .ok()
        .map(|index| char_of(COMPOSITIONS[index].2))
}

/// Returns the character of a code point the tables or the Hangul formula give.
fn char_of(code_point: u32) -> char {
    char::from_u32(code_point).unwrap_or(char::REPLACEMENT_CHARACTER)
}

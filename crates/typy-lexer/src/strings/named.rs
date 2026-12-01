//! The character a `\N{...}` escape names, as `unicodedata.lookup` finds it, named
//! sequences left out (LR 2.5.4, ADR-0025).

#[cfg(test)]
mod tests;

use std::cmp::Ordering;

use super::character_names::{ALIASES, DERIVED, HANGUL_LEADS, HANGUL_TAILS, HANGUL_VOWELS, NAMES};

const HANGUL_PREFIX: &str = "HANGUL SYLLABLE ";
const HANGUL_FIRST: u32 = 0xAC00;

/// Returns the code point `name` names, its letters in either case, or `None`.
pub(crate) fn character_named(name: &str) -> Option<u32> {
    let name = name.to_ascii_uppercase();
    find(NAMES, &name)
        .or_else(|| find(ALIASES, &name))
        .or_else(|| derived(&name))
        .or_else(|| hangul_syllable(&name))
}

/// Finds `name` in a table of sorted `NAME;HEX` lines by bisecting its bytes: each probe
/// reads the line it lands in.
fn find(table: &str, name: &str) -> Option<u32> {
    let bytes = table.as_bytes();
    let (mut low, mut high) = (0, bytes.len());
    while low < high {
        let middle = low + (high - low) / 2;
        let start = bytes[..middle]
            .iter()
            .rposition(|&byte| byte == b'\n')
            .map_or(0, |newline| newline + 1);
        let length = bytes[start..]
            .iter()
            .position(|&byte| byte == b'\n')
            .unwrap_or(bytes.len() - start);
        let end = start + length;
        let (entry, code_point) = table[start..end].split_once(';').unwrap_or_default();
        match entry.cmp(name) {
            Ordering::Equal => return u32::from_str_radix(code_point, 16).ok(),
            Ordering::Less => low = end + 1,
            Ordering::Greater => high = start,
        }
    }
    None
}

/// Finds a name Unicode derives from the code point, written as CPython writes it: the
/// prefix and at least four hexadecimal digits, without a leading zero beyond them.
fn derived(name: &str) -> Option<u32> {
    DERIVED.iter().find_map(|&(low, high, prefix)| {
        let digits = name.strip_prefix(prefix)?;
        let code_point = u32::from_str_radix(digits, 16).ok()?;
        let canonical = format!("{code_point:04X}") == digits;
        (canonical && (low..=high).contains(&code_point)).then_some(code_point)
    })
}

/// Finds a Hangul syllable by the short names of its leading consonant, vowel and
/// trailing consonant; no two syllables share a name, so one reading is the only one.
fn hangul_syllable(name: &str) -> Option<u32> {
    let rest = name.strip_prefix(HANGUL_PREFIX)?;
    for (lead, lead_name) in (0_u32..).zip(HANGUL_LEADS) {
        let Some(after_lead) = rest.strip_prefix(lead_name) else {
            continue;
        };
        for (vowel, vowel_name) in (0_u32..).zip(HANGUL_VOWELS) {
            let Some(tail_name) = after_lead.strip_prefix(vowel_name) else {
                continue;
            };
            if let Some(tail) = (0_u32..)
                .zip(HANGUL_TAILS)
                .find(|(_, tail)| *tail == tail_name)
            {
                let vowels = u32::try_from(HANGUL_VOWELS.len()).unwrap_or(0);
                let tails = u32::try_from(HANGUL_TAILS.len()).unwrap_or(0);
                return Some(HANGUL_FIRST + (lead * vowels + vowel) * tails + tail.0);
            }
        }
    }
    None
}

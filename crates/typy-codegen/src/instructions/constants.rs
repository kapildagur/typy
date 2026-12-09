//! `const.int` and `const.str`: a value held in the word or the two words themselves,
//! or the word of an immortal object compiled into the program.

use inkwell::values::StructValue;
use typy_ir::Value;
use typy_lexer::{Integer, Text};

use crate::generator::Generator;
use crate::layout::{BIG_INT_KIND, IMMORTAL, TEXT_KIND};

/// The largest `int` an inline word holds, 2^62 - 1.
const INLINE_LARGEST: u64 = (1 << 62) - 1;

/// The longest text an inline `str` holds.
const INLINE_LENGTH: usize = 15;

/// The flags of the last byte of an inline `str`: the text is inline, and it is all
/// ASCII.
const INLINE: u8 = 0x80;
const ASCII: u8 = 0x40;

/// Generates `const.int value`: the value shifted left by one when it fits in 63 bits,
/// else the tagged address of an immortal big integer.
pub(super) fn int(generator: &mut Generator<'_>, result: Value, value: &Integer) {
    let word = generator.types.word;
    let llvm = match value.to_u64() {
        Some(small) if small <= INLINE_LARGEST => word.const_int(small << 1, false),
        _ => {
            let limbs = value.limbs();
            // The runtime holds the length as a signed 32-bit number.
            let length = i32::try_from(limbs.len())
                .expect("fewer than 2^31 limbs")
                .cast_unsigned();
            let half = generator.types.half;
            let fields = [
                half.const_int(IMMORTAL.into(), false).into(),
                half.const_int(BIG_INT_KIND.into(), false).into(),
                half.const_int(length.into(), false).into(),
                half.const_int(length.into(), false).into(),
                word.const_array(
                    &limbs
                        .iter()
                        .map(|&limb| word.const_int(limb, false))
                        .collect::<Vec<_>>(),
                )
                .into(),
            ];
            let object = generator.types.big_int(length).const_named_struct(&fields);
            generator.object(object, 1)
        }
    };
    generator.define(result, llvm.into());
}

/// Generates `const.bool value`: the bit 1 for `True` and 0 for `False`.
pub(super) fn bool(generator: &mut Generator<'_>, result: Value, value: bool) {
    let bit = generator.types.bit.const_int(value.into(), false);
    generator.define(result, bit.into());
}

/// Returns the inline `str` of the ASCII text `text`, of 15 bytes or fewer, as a
/// constant.
pub(super) fn inline_str<'ctx>(generator: &Generator<'ctx>, text: &str) -> StructValue<'ctx> {
    let word = generator.types.word;
    let [first, second] = inline(text.as_bytes(), true);
    generator.types.str.const_named_struct(&[
        word.const_int(first, false).into(),
        word.const_int(second, false).into(),
    ])
}

/// Generates `const.str text`: its bytes held in the two words when they are 15 or
/// fewer, else the address of an immortal text and its length.
pub(super) fn str(generator: &mut Generator<'_>, result: Value, text: &Text) {
    let bytes = text.as_bytes();
    let ascii = bytes.is_ascii();
    let word = generator.types.word;
    let words = if bytes.len() <= INLINE_LENGTH {
        let [first, second] = inline(bytes, ascii);
        [word.const_int(first, false), word.const_int(second, false)]
    } else {
        let length = word.const_int(bytes.len() as u64, false);
        let fields = [
            generator
                .types
                .half
                .const_int(IMMORTAL.into(), false)
                .into(),
            generator
                .types
                .half
                .const_int(TEXT_KIND.into(), false)
                .into(),
            length.into(),
            word.const_int(text.len() as u64, false).into(),
            word.const_int(ascii.into(), false).into(),
            generator.context.const_string(bytes, false).into(),
        ];
        let size = u32::try_from(bytes.len()).expect("a text of less than 4 GiB");
        let object = generator.types.text(size).const_named_struct(&fields);
        [generator.object(object, 0), length]
    };
    let llvm = generator
        .types
        .str
        .const_named_struct(&[words[0].into(), words[1].into()]);
    generator.define(result, llvm.into());
}

/// Returns the two words of the inline `str` of `bytes`, 15 or fewer: the bytes, then in
/// the last byte the flags and the length, as x86-64 lays them out, least significant
/// byte first.
fn inline(bytes: &[u8], ascii: bool) -> [u64; 2] {
    let mut layout = [0_u8; 16];
    layout[..bytes.len()].copy_from_slice(bytes);
    let flags = if ascii { INLINE | ASCII } else { INLINE };
    layout[15] = flags | u8::try_from(bytes.len()).expect("15 bytes or fewer");
    let [first, second] = [&layout[..8], &layout[8..]]
        .map(|half| u64::from_le_bytes(half.try_into().expect("8 bytes")));
    [first, second]
}

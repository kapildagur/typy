use super::{typy_str_from_int, typy_str_from_int_whole};
use crate::alloc::live;
use crate::exception::tests::reported;
use crate::int::{from_limbs, inline, typy_int_release};
use crate::str::{Str, typy_str_release};
use crate::tests::serial;

/// CPython's message for the text of an `int` of more than 4,300 digits.
const REFUSED: &str = "ValueError: Exceeds the limit (4300 digits) for integer string \
                       conversion; use sys.set_int_max_str_digits() to increase the limit\n";

/// Returns the `int` 10 to the power of `exponent`, of sign `negative`.
fn power_of_ten(exponent: usize, negative: bool) -> u64 {
    let mut limbs = vec![1_u64];
    for _ in 0..exponent {
        let mut carry = 0_u128;
        for limb in &mut limbs {
            let product = u128::from(*limb) * 10 + carry;
            *limb = u64::try_from(product & u128::from(u64::MAX)).expect("the low half");
            carry = product >> 64;
        }
        if carry > 0 {
            limbs.push(u64::try_from(carry).expect("a carry below 10"));
        }
    }
    from_limbs(negative, &limbs)
}

/// Returns the length of `str()` of the `int` `word`, or the exception it raised.
fn written(word: u64) -> Result<usize, String> {
    let mut text = Str::from_ascii(b"");
    if typy_str_from_int(word, &mut text) {
        return Err(reported());
    }
    let length = text.bytes().len();
    typy_str_release(text);
    Ok(length)
}

#[test]
fn str_writes_4300_digits_and_a_sign_and_refuses_more() {
    let _state = serial();
    let before = live();
    let most = power_of_ten(4299, false);
    let negative = power_of_ten(4299, true);
    let more = power_of_ten(4300, false);
    assert_eq!(written(inline(-7)), Ok(2));
    assert_eq!(written(most), Ok(4300));
    assert_eq!(written(negative), Ok(4301));
    assert_eq!(written(more), Err(REFUSED.to_owned()));
    let whole = typy_str_from_int_whole(more);
    assert_eq!(whole.bytes().len(), 4301);
    typy_str_release(whole);
    for word in [most, negative, more] {
        typy_int_release(word);
    }
    assert_eq!(live(), before);
}

#[test]
fn a_value_of_14286_bits_is_refused_before_it_is_divided() {
    let _state = serial();
    let before = live();
    let mut limbs = [0_u64; 224];
    limbs[223] = 1 << 13;
    let word = from_limbs(false, &limbs);
    let allocated = live();
    assert_eq!(written(word), Err(REFUSED.to_owned()));
    assert_eq!(live(), allocated);
    typy_int_release(word);
    assert_eq!(live(), before);
}

//! The constants of patterns: CPython's folding of a signed number and of a complex one,
//! Python's equality of the folded values, by which a mapping pattern's duplicate keys are
//! found, and Python's `repr` of them, which the error names.

#[cfg(test)]
mod tests;

use std::fmt::Write as _;

use typy_lexer::{Integer, Number, Text};
use typy_parser::ast::{self, ConstantValue, Operator, Unaryop};

/// The most decimal digits CPython writes of an `int`, its default
/// `sys.get_int_max_str_digits()`.
const MAX_INT_DIGITS: usize = 4300;

/// A constant of a pattern, after CPython's folding.
#[derive(Debug, Clone, Copy)]
pub(super) enum Value<'tree> {
    None,
    True,
    False,
    Ellipsis,
    Int {
        negative: bool,
        magnitude: &'tree Integer,
    },
    Float(f64),
    Complex(f64, f64),
    Str(&'tree Text),
    Bytes(&'tree [u8]),
}

/// A value as Python compares and hashes it: numbers of every type by their value, so
/// `1`, `1.0`, `True` and `1+0j` are one key, and a `str` and a `bytes` by their contents.
#[derive(Debug, PartialEq, Eq, Hash)]
pub(super) enum Key {
    None,
    Ellipsis,
    /// An integral number: its sign, and its magnitude's limbs, least significant first.
    Int(bool, Vec<u64>),
    /// A real number that is no integer, by its bits.
    Float(u64),
    /// A complex number with an imaginary part, by the bits of its parts, a zero as +0.
    Complex(u64, u64),
    Str(Vec<u8>),
    Bytes(Vec<u8>),
}

/// Returns the constant `expression` folds to, as CPython's `fold_const_match_patterns`
/// folds a pattern's value or key: a unary minus or plus of a constant, and a sum or a
/// difference whose right side is a constant and whose left side folds. `None` when the
/// expression is no constant, or when Python's arithmetic refuses it, as for an `int` too
/// large for a `float`.
pub(super) fn fold(expression: &ast::Expr) -> Option<Value<'_>> {
    match expression {
        ast::Expr::Constant(constant) => Some(Value::of(&constant.value)),
        ast::Expr::UnaryOp(operation) => {
            let ast::Expr::Constant(operand) = &*operation.operand else {
                return None;
            };
            let operand = Value::of(&operand.value);
            match operation.op {
                Unaryop::USub => operand.negative(),
                Unaryop::UAdd => operand.positive(),
                _ => None,
            }
        }
        ast::Expr::BinOp(operation) => {
            let ast::Expr::Constant(right) = &*operation.right else {
                return None;
            };
            let left = fold(&operation.left)?;
            let right = Value::of(&right.value);
            match operation.op {
                Operator::Add => left.add(right, false),
                Operator::Sub => left.add(right, true),
                _ => None,
            }
        }
        _ => None,
    }
}

impl<'tree> Value<'tree> {
    /// Returns the value a constant holds.
    fn of(value: &'tree ConstantValue) -> Self {
        match value {
            ConstantValue::None => Self::None,
            ConstantValue::True => Self::True,
            ConstantValue::False => Self::False,
            ConstantValue::Ellipsis => Self::Ellipsis,
            ConstantValue::Number(Number::Integer(magnitude)) => Self::Int {
                negative: false,
                magnitude,
            },
            ConstantValue::Number(Number::Float(value)) => Self::Float(*value),
            ConstantValue::Number(Number::Imaginary(value)) => Self::Complex(0.0, *value),
            ConstantValue::Text(text) => Self::Str(text),
            ConstantValue::Bytes(bytes) => Self::Bytes(bytes),
        }
    }

    /// Returns `-value`, as Python's `PyNumber_Negative` gives it, or `None` for a value
    /// that is no number. The grammar gives a pattern's minus a number, never a `bool`.
    fn negative(self) -> Option<Self> {
        match self {
            // A constant `int` is never negative, and `-0` is zero.
            Self::Int { magnitude, .. } => Some(Self::Int {
                negative: !is_zero(magnitude),
                magnitude,
            }),
            Self::Float(value) => Some(Self::Float(-value)),
            Self::Complex(real, imaginary) => Some(Self::Complex(-real, -imaginary)),
            _ => None,
        }
    }

    /// Returns `+value`, as Python's `PyNumber_Positive` gives it, or `None` for a value
    /// that is no number.
    fn positive(self) -> Option<Self> {
        match self {
            Self::Int { .. } | Self::Float(_) | Self::Complex(..) => Some(self),
            _ => None,
        }
    }

    /// Returns `self + other`, or `self - other` when `subtract`, for a real `self` and
    /// a complex `other`, the only sum a pattern holds: Python 3.15 adds the real number
    /// to the real part alone, and a difference negates the imaginary part.
    fn add(self, other: Self, subtract: bool) -> Option<Self> {
        let real = self.to_real()?;
        let Self::Complex(other_real, other_imaginary) = other else {
            return None;
        };
        Some(if subtract {
            Self::Complex(real - other_real, -other_imaginary)
        } else {
            Self::Complex(real + other_real, other_imaginary)
        })
    }

    /// Returns the value of a real number as a `float`, or `None` for no real number or
    /// an `int` too large for one, which Python refuses with `OverflowError`.
    fn to_real(self) -> Option<f64> {
        match self {
            Self::Int {
                negative,
                magnitude,
            } => {
                integer_to_f64(magnitude.limbs()).map(|value| if negative { -value } else { value })
            }
            Self::Float(value) => Some(value),
            _ => None,
        }
    }

    /// Returns the value's key, by which Python finds it equal to another: `True` and
    /// `False` are worth 1 and 0.
    pub(super) fn key(self) -> Key {
        match self {
            Self::None => Key::None,
            Self::Ellipsis => Key::Ellipsis,
            Self::True => Key::Int(false, vec![1]),
            Self::False => Key::Int(false, Vec::new()),
            Self::Int {
                negative,
                magnitude,
            } => Key::Int(negative, trimmed(magnitude.limbs())),
            Self::Float(value) => real_key(value),
            // A zero imaginary part, of either sign, leaves the real number.
            Self::Complex(real, 0.0) => real_key(real),
            Self::Complex(real, imaginary) => Key::Complex(
                unsigned_zero(real).to_bits(),
                unsigned_zero(imaginary).to_bits(),
            ),
            Self::Str(text) => Key::Str(text.as_bytes().to_vec()),
            Self::Bytes(bytes) => Key::Bytes(bytes.to_vec()),
        }
    }

    /// Returns the value as Python's `repr` writes it, or `None` for an `int` of more
    /// than 4,300 digits, which Python refuses to write.
    pub(super) fn repr(self) -> Option<String> {
        Some(match self {
            Self::None => "None".to_owned(),
            Self::True => "True".to_owned(),
            Self::False => "False".to_owned(),
            Self::Ellipsis => "Ellipsis".to_owned(),
            Self::Int {
                negative,
                magnitude,
            } => {
                let digits = magnitude.to_string();
                if digits.len() > MAX_INT_DIGITS {
                    return None;
                }
                if negative {
                    format!("-{digits}")
                } else {
                    digits
                }
            }
            Self::Float(value) => float_repr(value, true),
            Self::Complex(real, imaginary) => complex_repr(real, imaginary),
            Self::Str(text) => text.repr(),
            Self::Bytes(bytes) => bytes_repr(bytes),
        })
    }
}

/// Returns the key of a real number: an integral one as an integer, as Python finds
/// `1.0 == 1`, and any other by its bits.
fn real_key(value: f64) -> Key {
    match f64_to_integer(value) {
        Some((negative, limbs)) => Key::Int(negative, limbs),
        None => Key::Float(value.to_bits()),
    }
}

/// Returns `value` with a negative zero made positive, as Python finds `-0.0 == 0.0`.
fn unsigned_zero(value: f64) -> f64 {
    if value == 0.0 { 0.0 } else { value }
}

/// Returns whether an integer is zero.
fn is_zero(magnitude: &Integer) -> bool {
    magnitude.limbs().iter().all(|&limb| limb == 0)
}

/// Returns the limbs of a magnitude without its zero limbs at the top.
fn trimmed(limbs: &[u64]) -> Vec<u64> {
    let length = limbs
        .iter()
        .rposition(|&limb| limb != 0)
        .map_or(0, |last| last + 1);
    limbs[..length].to_vec()
}

/// Returns the magnitude of the limbs, least significant first, as the nearest `float`,
/// ties to even, as Python converts an `int`; `None` past the largest finite `float`.
fn integer_to_f64(limbs: &[u64]) -> Option<f64> {
    let limbs = trimmed(limbs);
    let Some(&top) = limbs.last() else {
        return Some(0.0);
    };
    let bits = 64 * (limbs.len() - 1) + (64 - top.leading_zeros() as usize);
    if bits <= 64 {
        // Exact below 2^53; above, Rust rounds a `u64` to nearest, ties to even.
        #[expect(
            clippy::cast_precision_loss,
            reason = "the conversion rounds as Python's does"
        )]
        return Some(top as f64);
    }
    // The top 64 bits, with a sticky bit for any lower one, round as the whole does.
    let shift = bits - 64;
    let bit = |index: usize| limbs[index / 64] >> (index % 64) & 1;
    let mut high: u64 = 0;
    for index in (shift..bits).rev() {
        high = high << 1 | bit(index);
    }
    let sticky = (0..shift).any(|index| bit(index) == 1);
    let high = if sticky { high | 1 } else { high };
    #[expect(
        clippy::cast_precision_loss,
        reason = "the conversion rounds as Python's does"
    )]
    let rounded = high as f64;
    // Past 2^1100 any value is past the largest finite `float`.
    let exponent = i32::try_from(shift.min(1100)).expect("below 1100");
    let value = rounded * 2f64.powi(exponent);
    value.is_finite().then_some(value)
}

/// Returns an integral finite `value` as a sign and limbs, least significant first, or
/// `None` for one with a fraction or an infinity.
fn f64_to_integer(value: f64) -> Option<(bool, Vec<u64>)> {
    if !value.is_finite() || value.fract() != 0.0 {
        return None;
    }
    // An integral `float` is its 53 bits of mantissa, the implicit one included, shifted
    // by its exponent: right below 2^53, by 64 places or more for zero, else left.
    let bits = value.abs().to_bits();
    let exponent = i64::try_from(bits >> 52).expect("11 bits") - 1075;
    let mantissa = (bits & ((1 << 52) - 1)) | 1 << 52;
    let mut limbs = vec![0u64; 18];
    if exponent <= 0 {
        let shift = u32::try_from(exponent.unsigned_abs()).unwrap_or(u32::MAX);
        limbs[0] = mantissa.checked_shr(shift).unwrap_or(0);
    } else {
        let shift = usize::try_from(exponent).expect("971 at most");
        let (limb, offset) = (shift / 64, shift % 64);
        limbs[limb] |= mantissa << offset;
        limbs[limb + 1] |= mantissa
            .checked_shr(64 - u32::try_from(offset).expect("below 64"))
            .unwrap_or(0);
    }
    let limbs = trimmed(&limbs);
    Some((value < 0.0 && !limbs.is_empty(), limbs))
}

/// Returns a `float` as Python's `repr` writes it, its shortest digits that read back the
/// same, with `.0` after an integral one when `add_dot_zero`: in positional notation from
/// 1e-4 to below 1e16, else with an exponent of two digits at least.
fn float_repr(value: f64, add_dot_zero: bool) -> String {
    // The folding of a pattern makes no NaN: it adds or subtracts no two infinities.
    if value.is_infinite() {
        return if value < 0.0 { "-inf" } else { "inf" }.to_owned();
    }
    let sign = if value.is_sign_negative() { "-" } else { "" };
    // Rust writes the shortest digits that read back the same, as `1.2345e2`.
    let scientific = format!("{:e}", value.abs());
    let (mantissa, exponent) = scientific.split_once('e').expect("Rust writes an exponent");
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let exponent: i32 = exponent.parse().expect("an integer exponent");
    let point = exponent + 1;
    let length = i32::try_from(digits.len()).expect("17 digits at most");
    let mut out = String::from(sign);
    if !(-3..=16).contains(&point) {
        let (first, rest) = digits.split_at(1);
        out.push_str(first);
        if !rest.is_empty() {
            out.push('.');
            out.push_str(rest);
        }
        let exponent_sign = if exponent < 0 { '-' } else { '+' };
        write!(out, "e{exponent_sign}{:02}", exponent.abs()).expect("a string takes any text");
    } else if point <= 0 {
        out.push_str("0.");
        out.push_str(&"0".repeat(point.unsigned_abs() as usize));
        out.push_str(&digits);
    } else if point >= length {
        out.push_str(&digits);
        out.push_str(&"0".repeat(usize::try_from(point - length).expect("a count")));
        if add_dot_zero {
            out.push_str(".0");
        }
    } else {
        let (whole, fraction) = digits.split_at(usize::try_from(point).expect("a place"));
        out.push_str(whole);
        out.push('.');
        out.push_str(fraction);
    }
    out
}

/// Returns a `complex` as Python's `repr` writes it: its imaginary part alone when its
/// real part is a positive zero, else both in parentheses, each without a `.0`.
fn complex_repr(real: f64, imaginary: f64) -> String {
    let imaginary_part = float_repr(imaginary, false);
    if real == 0.0 && real.is_sign_positive() {
        return format!("{imaginary_part}j");
    }
    let sign = if imaginary_part.starts_with('-') {
        ""
    } else {
        "+"
    };
    format!("({}{sign}{imaginary_part}j)", float_repr(real, false))
}

/// Returns a `bytes` as Python's `repr` writes it: `b` and its quotes, chosen as for a
/// `str`, a backslash and the quote escaped, a tab, a newline and a carriage return as
/// `\t`, `\n` and `\r`, and any byte outside printable ASCII as `\xhh`.
fn bytes_repr(bytes: &[u8]) -> String {
    let quote = if bytes.contains(&b'\'') && !bytes.contains(&b'"') {
        b'"'
    } else {
        b'\''
    };
    let mut out = String::from("b");
    out.push(char::from(quote));
    for &byte in bytes {
        match byte {
            b'\\' => out.push_str("\\\\"),
            b'\t' => out.push_str("\\t"),
            b'\n' => out.push_str("\\n"),
            b'\r' => out.push_str("\\r"),
            _ if byte == quote => {
                out.push('\\');
                out.push(char::from(byte));
            }
            b' '..=b'~' => out.push(char::from(byte)),
            _ => write!(out, "\\x{byte:02x}").expect("a string takes any text"),
        }
    }
    out.push(char::from(quote));
    out
}

//! The operations an instruction or a terminator names, each with its name as TyIR's
//! text writes it: on `int` values, those that may raise with the types they take and
//! give, the comparisons, and the functions of the runtime an instruction calls.

use crate::types::Ty;

/// An operation on two `int` values that cannot raise, named as TyIR's text writes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IntBinaryOperation {
    /// `int.add`: the sum.
    Add,
    /// `int.sub`: the difference.
    Sub,
    /// `int.mul`: the product.
    Mul,
    /// `int.and`: the bitwise and.
    And,
    /// `int.or`: the bitwise or.
    Or,
    /// `int.xor`: the bitwise exclusive or.
    Xor,
    /// `int.min`: the smaller operand, the left when they are equal, as `min` gives it.
    Min,
    /// `int.max`: the larger operand, the left when they are equal, as `max` gives it.
    Max,
    /// `int.pow`: the left operand to the power of the right, which is zero or more; a
    /// negative exponent gives a `float`, which other operations make.
    Pow,
}

impl IntBinaryOperation {
    /// Returns the operation's name, such as `add`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Add => "add",
            Self::Sub => "sub",
            Self::Mul => "mul",
            Self::And => "and",
            Self::Or => "or",
            Self::Xor => "xor",
            Self::Min => "min",
            Self::Max => "max",
            Self::Pow => "pow",
        }
    }
}

/// An operation on one `int` value that cannot raise, named as TyIR's text writes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IntUnaryOperation {
    /// `int.neg`: the negation, `-x`.
    Neg,
    /// `int.invert`: the bitwise inversion, `~x`, which is `-x - 1`.
    Invert,
    /// `int.abs`: the absolute value, `abs(x)`.
    Abs,
}

impl IntUnaryOperation {
    /// Returns the operation's name, such as `neg`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Neg => "neg",
            Self::Invert => "invert",
            Self::Abs => "abs",
        }
    }
}

/// An operation on two `float` values that cannot raise, named as TyIR's text writes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FloatBinaryOperation {
    /// `float.add`: the sum, rounded to the nearest double.
    Add,
    /// `float.sub`: the difference, rounded to the nearest double.
    Sub,
    /// `float.mul`: the product, rounded to the nearest double.
    Mul,
}

impl FloatBinaryOperation {
    /// Returns the operation's name, such as `add`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Add => "add",
            Self::Sub => "sub",
            Self::Mul => "mul",
        }
    }
}

/// An operation on one `float` value, named as TyIR's text writes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FloatUnaryOperation {
    /// `float.neg`: the negation, `-x`, which turns the sign of zero too.
    Neg,
    /// `float.abs`: the absolute value, `abs(x)`, which clears the sign.
    Abs,
}

impl FloatUnaryOperation {
    /// Returns the operation's name, such as `neg`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Neg => "neg",
            Self::Abs => "abs",
        }
    }
}

/// An operation on two values that may raise, named as TyIR's text writes it, with the
/// types of its operands and of its result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RaisingOperation {
    /// `int.lshift`: `left << right`, which raises `ValueError` for a negative count.
    IntLshift,
    /// `int.rshift`: `left >> right`, which raises `ValueError` for a negative count.
    IntRshift,
    /// `int.floordiv`: `left // right`, which raises `ZeroDivisionError` for a divisor of
    /// zero.
    IntFloordiv,
    /// `int.mod`: `left % right`, of the divisor's sign, which raises
    /// `ZeroDivisionError` for a divisor of zero.
    IntMod,
    /// `str.repeat`: a `str` repeated an `int` of times, which raises `OverflowError`
    /// for a count or a result beyond a machine word and `MemoryError` for one beyond
    /// memory.
    StrRepeat,
    /// `str.getitem`: the code point of a `str` at an `int` index, a `str` of one, which
    /// raises `IndexError` for an index outside the text.
    StrGetitem,
    /// `str.ord`: the code point of a `str` of one, an `int`, which raises `TypeError` for
    /// a `str` of another length.
    StrOrd,
    /// `str.chr`: the `str` of one code point an `int` names, which raises `ValueError`
    /// for one outside 0 to 0x10FFFF.
    StrChr,
    /// `str.to_int`: the `int` a `str` writes in a base an `int` gives, 0 for the base its
    /// prefix names, which raises `ValueError` for another base, for a text that is not
    /// an `int` in the base, or for more than 4,300 digits in a base that is not a power
    /// of two.
    StrToInt,
    /// `str.from_int`: the `str` of an `int`, in decimal, as `str()` writes it, which
    /// raises `ValueError` for more than 4,300 digits.
    StrFromInt,
    /// `int.truediv`: `left / right` of two `int` values, the `float` nearest the exact
    /// quotient, which raises `ZeroDivisionError` for a divisor of zero and
    /// `OverflowError` past the largest double.
    IntTruediv,
    /// `float.from_int`: the `float` nearest an `int`, a tie to the even one, which raises
    /// `OverflowError` past the largest double.
    FloatFromInt,
    /// `float.truediv`: `left / right` of two `float` values, which raises
    /// `ZeroDivisionError` for a divisor of zero.
    FloatTruediv,
    /// `float.floordiv`: `left // right` of two `float` values, the whole number at or
    /// below the quotient, which raises `ZeroDivisionError` for a divisor of zero.
    FloatFloordiv,
    /// `float.mod`: `left % right` of two `float` values, with the sign of the divisor,
    /// which raises `ZeroDivisionError` for a divisor of zero.
    FloatMod,
    /// `float.pow`: `left ** right` of two `float` values, as CPython's `float_pow` gives
    /// it, which raises `ZeroDivisionError` for zero to a negative power and
    /// `OverflowError` past the largest double.
    FloatPow,
    /// `int.from_float`: `int()` of a `float`, its whole part, which raises
    /// `OverflowError` for an infinity and `ValueError` for a NaN.
    IntFromFloat,
    /// `str.to_float`: `float()` of a `str`, as CPython reads it, which raises
    /// `ValueError` for a text it does not read as a `float`.
    StrToFloat,
    /// `str.write`: a `str` written to standard output, which raises
    /// `UnicodeEncodeError` for one that holds a lone surrogate, as CPython's UTF-8 does;
    /// it gives no value.
    StrWrite,
}

impl RaisingOperation {
    /// Returns the operation's name, with its family, such as `int.lshift`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::IntLshift => "int.lshift",
            Self::IntRshift => "int.rshift",
            Self::IntFloordiv => "int.floordiv",
            Self::IntMod => "int.mod",
            Self::StrRepeat => "str.repeat",
            Self::StrGetitem => "str.getitem",
            Self::StrOrd => "str.ord",
            Self::StrChr => "str.chr",
            Self::StrToInt => "str.to_int",
            Self::StrFromInt => "str.from_int",
            Self::IntTruediv => "int.truediv",
            Self::FloatFromInt => "float.from_int",
            Self::FloatTruediv => "float.truediv",
            Self::FloatFloordiv => "float.floordiv",
            Self::FloatMod => "float.mod",
            Self::FloatPow => "float.pow",
            Self::StrToFloat => "str.to_float",
            Self::IntFromFloat => "int.from_float",
            Self::StrWrite => "str.write",
        }
    }

    /// Returns the types of the operation's operands, in order.
    #[must_use]
    pub const fn operands(self) -> &'static [Ty] {
        match self {
            Self::IntLshift
            | Self::IntRshift
            | Self::IntFloordiv
            | Self::IntMod
            | Self::IntTruediv => &[Ty::Int, Ty::Int],
            Self::StrRepeat | Self::StrGetitem | Self::StrToInt => &[Ty::Str, Ty::Int],
            Self::StrOrd | Self::StrWrite | Self::StrToFloat => &[Ty::Str],
            Self::IntFromFloat => &[Ty::Float],
            Self::StrChr | Self::StrFromInt | Self::FloatFromInt => &[Ty::Int],
            Self::FloatTruediv | Self::FloatFloordiv | Self::FloatMod | Self::FloatPow => {
                &[Ty::Float, Ty::Float]
            }
        }
    }

    /// Returns the type of the operation's result, `None` for one that gives no value.
    #[must_use]
    pub const fn result(self) -> Ty {
        match self {
            Self::IntLshift
            | Self::IntRshift
            | Self::IntFloordiv
            | Self::IntMod
            | Self::StrOrd
            | Self::StrToInt
            | Self::IntFromFloat => Ty::Int,
            Self::StrRepeat | Self::StrGetitem | Self::StrChr | Self::StrFromInt => Ty::Str,
            Self::IntTruediv
            | Self::FloatFromInt
            | Self::FloatTruediv
            | Self::FloatFloordiv
            | Self::FloatMod
            | Self::FloatPow
            | Self::StrToFloat => Ty::Float,
            Self::StrWrite => Ty::None,
        }
    }
}

/// The name `Comparison` had in 0.5.0-alpha.1, when only `int` values were compared.
#[deprecated(
    since = "0.5.0",
    note = "use `Comparison`, which compares `str` values too"
)]
pub type IntComparison = Comparison;

/// A comparison of two values, named as TyIR's text writes it, such as `lt`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Comparison {
    /// `eq`: `left == right`.
    Eq,
    /// `ne`: `left != right`.
    Ne,
    /// `lt`: `left < right`.
    Lt,
    /// `le`: `left <= right`.
    Le,
    /// `gt`: `left > right`.
    Gt,
    /// `ge`: `left >= right`.
    Ge,
}

impl Comparison {
    /// Returns the comparison's name, such as `lt`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Eq => "eq",
            Self::Ne => "ne",
            Self::Lt => "lt",
            Self::Le => "le",
            Self::Gt => "gt",
            Self::Ge => "ge",
        }
    }
}

/// A function of the runtime that generated code calls, by its C name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RuntimeFunction {
    /// `typy_write_stdout`: writes a `str` to standard output's buffer.
    WriteStdout,
}

impl RuntimeFunction {
    /// Returns the function's C name, such as `typy_write_stdout`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::WriteStdout => "typy_write_stdout",
        }
    }

    /// Returns the types of the function's parameters.
    #[must_use]
    pub const fn parameters(self) -> &'static [Ty] {
        match self {
            Self::WriteStdout => &[Ty::Str],
        }
    }
}

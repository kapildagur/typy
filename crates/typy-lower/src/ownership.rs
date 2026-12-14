//! The references a frame owns: a value an operation made is owned and released once it
//! is used, and a constant, which is never freed, is not.

use typy_ir::{FunctionBuilder, Ty, Value};

/// An expression lowered: its TyIR value, none for `None`, and whether the frame owns it
/// and must release it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Lowered {
    pub(crate) value: Option<Value>,
    pub(crate) owned: bool,
}

impl Lowered {
    /// The lowering of an expression of `None`, which holds no value.
    pub(crate) const NOTHING: Self = Self {
        value: None,
        owned: false,
    };

    /// Returns a value the frame does not own, such as a constant.
    pub(crate) const fn borrowed(value: Value) -> Self {
        Self {
            value: Some(value),
            owned: false,
        }
    }

    /// Returns a value the frame owns.
    pub(crate) const fn owned(value: Value) -> Self {
        Self {
            value: Some(value),
            owned: true,
        }
    }

    /// Returns the value `value` of type `ty`, which the frame owns when the type may hold
    /// a reference, an `int` or a `str`; a value of another type, such as a `bool`, holds
    /// none, so the frame has nothing to release.
    pub(crate) fn of(value: Value, ty: &Ty) -> Self {
        if holds_reference(ty) {
            Self::owned(value)
        } else {
            Self::borrowed(value)
        }
    }

    /// Releases the value when the frame owns it.
    pub(crate) fn release(self, builder: &mut FunctionBuilder) {
        if self.owned {
            builder.release(self.value.expect("an owned value exists"));
        }
    }
}

/// Returns whether a value of `ty` may hold a reference, which `retain` and `release`
/// count: an `int`, a `str`, or a union of an `int` and a `float`.
pub(crate) fn holds_reference(ty: &Ty) -> bool {
    ty.counted()
}

//! The references a frame owns: a value an operation made is owned and released once it
//! is used, and a constant, which is never freed, is not.

use typy_ir::{FunctionBuilder, Value};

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

    /// Releases the value when the frame owns it.
    pub(crate) fn release(self, builder: &mut FunctionBuilder) {
        if self.owned {
            builder.release(self.value.expect("an owned value exists"));
        }
    }
}

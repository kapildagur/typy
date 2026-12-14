//! The instructions on `float` values a `FunctionBuilder` adds, and `union.wrap`, which
//! makes a `float` place hold an `int` too (ADR-0015).

use super::FunctionBuilder;
use crate::instructions::Instruction;
use crate::operations::{Comparison, FloatBinaryOperation, FloatUnaryOperation};
use crate::types::{Ty, Value};

impl FunctionBuilder {
    /// Adds `union.wrap value into ty` and returns the union, of type `ty`, which holds
    /// `value`'s reference.
    pub fn union_wrap(&mut self, value: Value, ty: Ty) -> Value {
        let result = self.define(ty.clone());
        self.push(Instruction::UnionWrap { result, value, ty });
        result
    }

    /// Adds `const.float value` and returns the `float`.
    pub fn const_float(&mut self, value: f64) -> Value {
        let result = self.define(Ty::Float);
        let bits = value.to_bits();
        self.push(Instruction::ConstFloat { result, bits });
        result
    }

    /// Adds `float.OPERATION left, right` and returns its `float`.
    pub fn float_binary(
        &mut self,
        operation: FloatBinaryOperation,
        left: Value,
        right: Value,
    ) -> Value {
        let result = self.define(Ty::Float);
        self.push(Instruction::FloatBinary {
            operation,
            result,
            left,
            right,
        });
        result
    }

    /// Adds `float.COMPARISON left, right` and returns its `bool`.
    pub fn float_compare(&mut self, comparison: Comparison, left: Value, right: Value) -> Value {
        let result = self.define(Ty::Bool);
        self.push(Instruction::FloatCompare {
            comparison,
            result,
            left,
            right,
        });
        result
    }

    /// Adds `float.COMPARISON_int left, right` of a `float` and an `int`, and returns its
    /// `bool`.
    pub fn float_int_compare(
        &mut self,
        comparison: Comparison,
        left: Value,
        right: Value,
    ) -> Value {
        let result = self.define(Ty::Bool);
        self.push(Instruction::FloatIntCompare {
            comparison,
            result,
            left,
            right,
        });
        result
    }

    /// Adds `float.OPERATION operand` and returns its `float`.
    pub fn float_unary(&mut self, operation: FloatUnaryOperation, operand: Value) -> Value {
        let result = self.define(Ty::Float);
        self.push(Instruction::FloatUnary {
            operation,
            result,
            operand,
        });
        result
    }

    /// Adds `str.from_float value` and returns the `str`.
    pub fn str_from_float(&mut self, value: Value) -> Value {
        let result = self.define(Ty::Str);
        self.push(Instruction::StrFromFloat { result, value });
        result
    }
}

//! Operations on a union of an `int` and a `float` (ADR-0015): each union operand taken
//! apart by a `match`, the operation lowered in each arm on the member there, and the
//! arms' results joined, in one type when they agree and in a union when one arm gives
//! an `int` and another a `float`. In an arm, a method of `float` the checker chose acts
//! as CPython's does on the classes there: `int`'s for two `int` values, so `x + y` of
//! two places that hold an `int` stays an `int`, and `float`'s reflected for an `int`
//! and a `float`.

use typy_check::MethodRef;
use typy_ir::{BlockId, Comparison, Successor, Terminator, Ty};

use crate::lowerer::Lowerer;
use crate::ownership::Lowered;
use crate::places::number;

/// Each binary method with its reflected one, as an operator calls them.
const REFLECTIONS: [(&str, &str); 13] = [
    ("__add__", "__radd__"),
    ("__sub__", "__rsub__"),
    ("__mul__", "__rmul__"),
    ("__truediv__", "__rtruediv__"),
    ("__floordiv__", "__rfloordiv__"),
    ("__mod__", "__rmod__"),
    ("__pow__", "__rpow__"),
    ("__eq__", "__eq__"),
    ("__ne__", "__ne__"),
    ("__lt__", "__gt__"),
    ("__le__", "__ge__"),
    ("__gt__", "__lt__"),
    ("__ge__", "__le__"),
];

/// How an operation on members is lowered: given the lowering and the operands, each a
/// member where a union was, it returns the result.
pub(crate) type Operation<'scope> = &'scope mut dyn FnMut(&mut Lowerer<'_>, &[Lowered]) -> Lowered;

impl Lowerer<'_> {
    /// Returns whether `operand` holds a union.
    pub(crate) fn is_union(&self, operand: Lowered) -> bool {
        operand
            .value
            .is_some_and(|value| matches!(self.builder.ty(value), Ty::Union(_)))
    }

    /// Returns what `operation` gives of `operands` once each union among them is taken
    /// apart: `operation` itself when none is one, else its result in each arm of a
    /// `match`, joined. A member borrows the union's reference, which the caller still
    /// releases.
    pub(crate) fn each_member(
        &mut self,
        operands: &[Lowered],
        operation: Operation<'_>,
    ) -> Lowered {
        let Some(position) = operands.iter().position(|&operand| self.is_union(operand)) else {
            return operation(self, operands);
        };
        let union = operands[position].value.expect("a union has a value");
        let members = self.builder.ty(union).members().to_vec();
        let arms: Vec<(BlockId, Vec<typy_ir::Value>)> = members
            .iter()
            .map(|member| self.builder.add_block(std::slice::from_ref(member)))
            .collect();
        self.builder.terminate(Terminator::Match {
            value: union,
            arms: arms
                .iter()
                .map(|(block, _)| Successor::new(*block, Vec::new()))
                .collect(),
        });
        let mut ends = Vec::new();
        for (block, parameters) in arms {
            self.builder.switch_to(block);
            let mut taken = operands.to_vec();
            taken[position] = Lowered::borrowed(parameters[0]);
            let result = self.each_member(&taken, operation);
            let end = self
                .builder
                .current()
                .expect("an operation goes on where it gives its result");
            ends.push((end, result));
        }
        self.joined(&ends)
    }

    /// Returns the results of arms, each with the block it ends, joined: of their type
    /// when they agree, else a union of an `int` and a `float`, each made one in its arm.
    /// Each arm gives a value, as each operation on a number does.
    pub(crate) fn joined(&mut self, ends: &[(BlockId, Lowered)]) -> Lowered {
        let values: Vec<typy_ir::Value> = ends
            .iter()
            .map(|(_, result)| {
                result
                    .value
                    .expect("an operation on a number gives a value")
            })
            .collect();
        let first = self.builder.ty(values[0]).clone();
        let ty = if values.iter().all(|&value| *self.builder.ty(value) == first) {
            first
        } else {
            number()
        };
        let (join, parameters) = self.builder.add_block(std::slice::from_ref(&ty));
        for (&(end, result), &value) in ends.iter().zip(&values) {
            self.builder.switch_to(end);
            let made = if *self.builder.ty(value) == ty {
                result
            } else {
                Lowered {
                    value: Some(self.builder.union_wrap(value, ty.clone())),
                    owned: result.owned,
                }
            };
            let argument = self.given(made, &ty);
            self.builder
                .terminate(Terminator::Jump(Successor::new(join, vec![argument])));
        }
        self.builder.switch_to(join);
        Lowered::of(parameters[0], &ty)
    }

    /// Returns the method of `float`, `method`, reached reflected when `reflected`, as it
    /// acts on operands of the TyIR types `left` and `right`, each an `Int` or a `Float`,
    /// as written: `int`'s method of the operator for two `Int` values, `float`'s
    /// reflected one for an `Int` and a `Float`, and `float`'s own for a `Float` on the
    /// left; with whether it is reached reflected.
    pub(crate) fn arm_method(
        &self,
        (method, reflected): (&MethodRef, bool),
        (left, right): (&Ty, &Ty),
    ) -> (MethodRef, bool) {
        let operator = if reflected {
            REFLECTIONS
                .iter()
                .find(|(_, mirrored)| *mirrored == method.name)
                .map_or(method.name.as_str(), |(written, _)| written)
        } else {
            method.name.as_str()
        };
        let class = |name: &str| {
            self.types
                .class_named(name)
                .expect("the stubs declare int and float")
        };
        let made = |class, name: &str| MethodRef {
            class,
            name: name.to_owned(),
            overload: 0,
        };
        match (left, right) {
            (Ty::Int, Ty::Int) => (made(class("int"), operator), false),
            (Ty::Int, _) => {
                let (_, mirrored) = REFLECTIONS
                    .iter()
                    .find(|(written, _)| *written == operator)
                    .expect("each operator of float has its reflected method");
                (made(class("float"), mirrored), true)
            }
            _ => (made(class("float"), operator), false),
        }
    }

    /// Returns the method named as `method` of the class of `member`, an `int` or a
    /// `float`, as a method of one operand acts on a member of a union.
    pub(crate) fn member_method(&self, method: &MethodRef, member: Lowered) -> MethodRef {
        let value = member.value.expect("a member has a value");
        let class = match self.builder.ty(value) {
            Ty::Int => "int",
            _ => "float",
        };
        MethodRef {
            class: self
                .types
                .class_named(class)
                .expect("the stubs declare int and float"),
            name: method.name.clone(),
            overload: 0,
        }
    }

    /// Returns whether `operand` holds an `int` or a `float`.
    pub(crate) fn is_number(&self, operand: Lowered) -> bool {
        operand
            .value
            .is_some_and(|value| matches!(self.builder.ty(value), Ty::Int | Ty::Float))
    }

    /// Returns `comparison`, `<` or `>`, of two numbers, `left` and `right`, each an
    /// `int`, a `float` or a union of them, exactly, as Python compares an `int` with a
    /// `float`, which `min` and `max` choose by.
    pub(crate) fn compare_numbers(
        &mut self,
        comparison: Comparison,
        (left, right): (Lowered, Lowered),
    ) -> Lowered {
        self.each_member(&[left, right], &mut |lowerer, members| {
            let (a, b) = (
                members[0].value.expect("a number has a value"),
                members[1].value.expect("a number has a value"),
            );
            let builder = &mut lowerer.builder;
            let compared = match (builder.ty(a).clone(), builder.ty(b).clone()) {
                (Ty::Int, Ty::Int) => builder.int_compare(comparison, a, b),
                (Ty::Float, Ty::Int) => builder.float_int_compare(comparison, a, b),
                (Ty::Int, _) => builder.float_int_compare(mirrored(comparison), b, a),
                _ => builder.float_compare(comparison, a, b),
            };
            Lowered::borrowed(compared)
        })
    }
}

/// Returns the comparison that holds of its operands swapped when `comparison`, `<` or
/// `>`, which `min` and `max` compare by, holds of them: the other one.
fn mirrored(comparison: Comparison) -> Comparison {
    if comparison == Comparison::Lt {
        Comparison::Gt
    } else {
        Comparison::Lt
    }
}

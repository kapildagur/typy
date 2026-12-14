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
use crate::places::union_of;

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
    /// Returns `value`, of a member or of a union whose members `ty`'s include, as a
    /// value of the union `ty`: a member made one, owned as the value is, or each member
    /// of a narrower union made one, which the frame then owns, the value released.
    pub(crate) fn widened(&mut self, value: Lowered, ty: &Ty) -> Lowered {
        let held = value.value.expect("a value to widen exists");
        if self.builder.ty(held) == ty {
            return value;
        }
        if !self.is_union(value) {
            return Lowered {
                value: Some(self.builder.union_wrap(held, ty.clone())),
                owned: value.owned,
            };
        }
        let widened = self.each_member(&[value], &mut |lowerer, taken| {
            let member = taken[0].value.expect("a member has a value");
            Lowered::borrowed(lowerer.builder.union_wrap(member, ty.clone()))
        });
        value.release(&mut self.builder);
        widened
    }

    /// Returns whether `left` and `right` are one object, as `is` gives it (EXP-30), or
    /// not, for `is not` when `negated`, a `bool`: two `None` are one; two values of one
    /// type are when they are `identical`; two whose types share a member, such as an
    /// `int` and a union of an `int` and a `bool`, are compared as that union; any other
    /// two, of classes neither derived from the other, are never one. The operands stay
    /// the caller's.
    pub(crate) fn identity(&mut self, (left, right): (Lowered, Lowered), negated: bool) -> Lowered {
        let same = match (left.value, right.value) {
            (None, None) => self.builder.const_bool(true),
            (Some(a), Some(b)) => {
                let (first, second) = (self.builder.ty(a).clone(), self.builder.ty(b).clone());
                if first == second {
                    self.builder.identical(a, b)
                } else if first
                    .members()
                    .iter()
                    .any(|member| second.members().contains(member))
                {
                    let ty = union_of([&first, &second]);
                    let (a, b) = (
                        self.widened(Lowered::borrowed(a), &ty),
                        self.widened(Lowered::borrowed(b), &ty),
                    );
                    let same = self.builder.identical(
                        a.value.expect("a widened value exists"),
                        b.value.expect("a widened value exists"),
                    );
                    a.release(&mut self.builder);
                    b.release(&mut self.builder);
                    same
                } else {
                    self.builder.const_bool(false)
                }
            }
            _ => self.builder.const_bool(false),
        };
        let same = if negated {
            self.builder.bool_not(same)
        } else {
            same
        };
        Lowered::borrowed(same)
    }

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
        let types: Vec<Ty> = values
            .iter()
            .map(|&value| self.builder.ty(value).clone())
            .collect();
        let ty = union_of(&types);
        let (join, parameters) = self.builder.add_block(std::slice::from_ref(&ty));
        for &(end, result) in ends {
            self.builder.switch_to(end);
            let made = self.widened(result, &ty);
            let argument = self.given(made, &ty);
            self.builder
                .terminate(Terminator::Jump(Successor::new(join, vec![argument])));
        }
        self.builder.switch_to(join);
        Lowered::of(parameters[0], &ty)
    }

    /// Returns the method of a number, `method`, reached reflected when `reflected`, as
    /// it acts on operands of the TyIR types `left` and `right`, each an `Int`, a `Float`
    /// or a `Bool`, as written: `int`'s method of the operator for two `Int` or `Bool`
    /// values, `float`'s reflected one for one of them and a `Float`, and `float`'s own
    /// for a `Float` on the left; `bool`'s `&`, `|` and `^` of the overload of two `bool`
    /// values or not; with whether it is reached reflected.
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
        // A `bool` acts as the `int` it derives from, but `bool`'s own `&`, `|` and `^`
        // of two `bool` values give a `bool`, whichever class's method the checker chose.
        let bits = [
            "__and__", "__or__", "__xor__", "__rand__", "__ror__", "__rxor__",
        ];
        if bits.contains(&method.name.as_str()) {
            let both = *left == Ty::Bool && *right == Ty::Bool;
            // Each is commutative, so `int`'s forward one serves the reflected one too.
            let (class, name, reflected) = if both {
                ("bool", method.name.clone(), reflected)
            } else {
                ("int", method.name.replacen("__r", "__", 1), false)
            };
            let method = MethodRef {
                class: self
                    .types
                    .class_named(class)
                    .expect("the stubs declare int and bool"),
                name,
                overload: usize::from(!both),
            };
            return (method, reflected);
        }
        let whole = |ty: &Ty| matches!(ty, Ty::Int | Ty::Bool);
        match (left, right) {
            (left, right) if whole(left) && whole(right) => (made(class("int"), operator), false),
            (left, _) if whole(left) => {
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
            Ty::Float => "float",
            _ => "int",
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
            let (left, right) = (lowerer.as_int(members[0]), lowerer.as_int(members[1]));
            let (a, b) = (
                left.value.expect("a number has a value"),
                right.value.expect("a number has a value"),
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

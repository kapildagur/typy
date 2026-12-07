//! Binary operators, as Python calls them: the method of the left operand, or the
//! reflected method of the right, the first that takes the other operand giving the
//! result's type.

use typy_diagnostics::{Code, Diagnostic};
use typy_parser::ast::{self, Operator};
use typy_types::{ClassId, Signature, TypeId};

use crate::builtins::Planned;
use crate::planned;
use crate::program::Checker;
use crate::typed::{Expr, ExprKind, MethodRef};

/// Each operator with how Python writes it, its method and its reflected method.
const OPERATORS: [(Operator, &str, &str, &str); 13] = [
    (Operator::Add, "+", "__add__", "__radd__"),
    (Operator::Sub, "-", "__sub__", "__rsub__"),
    (Operator::Mult, "*", "__mul__", "__rmul__"),
    (Operator::MatMult, "@", "__matmul__", "__rmatmul__"),
    (Operator::Div, "/", "__truediv__", "__rtruediv__"),
    (Operator::Mod, "%", "__mod__", "__rmod__"),
    (Operator::Pow, "**", "__pow__", "__rpow__"),
    (Operator::LShift, "<<", "__lshift__", "__rlshift__"),
    (Operator::RShift, ">>", "__rshift__", "__rrshift__"),
    (Operator::BitOr, "|", "__or__", "__ror__"),
    (Operator::BitXor, "^", "__xor__", "__rxor__"),
    (Operator::BitAnd, "&", "__and__", "__rand__"),
    (Operator::FloorDiv, "//", "__floordiv__", "__rfloordiv__"),
];

/// A method to try, on an operand of `class`: the right operand when `reflected`.
pub(super) struct Attempt<'name> {
    pub(super) class: ClassId,
    pub(super) name: &'name str,
    pub(super) reflected: bool,
}

impl Checker<'_> {
    /// Returns the typed form of `left OP right`: both operands checked first, in order,
    /// then the method Python calls.
    pub(crate) fn binary(&mut self, operation: &ast::ExprBinOp) -> Option<Expr> {
        let left = self.expression(&operation.left);
        let right = self.expression(&operation.right);
        let (left, right) = (left?, right?);
        let &(_, symbol, method, reflected) = OPERATORS
            .iter()
            .find(|(operator, ..)| *operator == operation.op)
            .expect("each binary operator is in the table");
        let span = operation.span;
        // An operand of a type that is no one class, a union, finds no method yet.
        let classes = (self.types.class_of(left.ty), self.types.class_of(right.ty));
        let attempts = match classes {
            (Some(left_class), Some(right_class)) => {
                self.attempts(left_class, right_class, method, reflected)
            }
            _ => Vec::new(),
        };
        for attempt in &attempts {
            let other = if attempt.reflected { left.ty } else { right.ty };
            if let Some((method, ty)) = self.method_taking(attempt.class, attempt.name, other) {
                if self.bool_reaches(method.class, &[left.ty, right.ty]) {
                    return self.refuse(planned::planned(
                        "arithmetic on bool values is",
                        "0.5",
                        span,
                    ));
                }
                if let Some(refusal) = self.exponent(&method, &operation.right, span) {
                    return self.refuse(refusal);
                }
                return Some(Expr {
                    kind: ExprKind::BinaryOp {
                        method,
                        reflected: attempt.reflected,
                        left: Box::new(left),
                        right: Box::new(right),
                    },
                    ty,
                    span: span.start()..span.end(),
                });
            }
        }
        let refusal = self
            .planned_operator(&attempts, (left.ty, right.ty), symbol, span)
            .unwrap_or_else(|| {
                let (left, right) = (self.class_name(left.ty), self.class_name(right.ty));
                unsupported(symbol, &left, &right, span)
            });
        self.refuse(refusal)
    }

    /// Returns whether a `bool` among the types `operands` reaches a method that a class
    /// other than `bool` defines, `owner`, such as `int.__add__`. It would act on `1` where
    /// CPython keeps `True` until a value can be either, which a later step of this
    /// release adds, so the operator is refused as planned until then.
    pub(super) fn bool_reaches(&mut self, owner: ClassId, operands: &[TypeId]) -> bool {
        let boolean = self.boolean();
        let owner = self.types.instance(owner);
        boolean.is_some_and(|boolean| boolean != owner && operands.contains(&boolean))
    }

    /// Returns the refusal of the operator written `symbol`, at `span`, on operands of the
    /// types `operands`, which no method its `attempts` reach takes, when a method a later
    /// release plans does (ADR-0051), or `None`, when the operator is CPython's
    /// `TypeError`.
    pub(super) fn planned_operator(
        &self,
        attempts: &[Attempt<'_>],
        (left, right): (TypeId, TypeId),
        symbol: &str,
        span: typy_lexer::Span,
    ) -> Option<Diagnostic> {
        attempts.iter().find_map(|attempt| {
            let other = if attempt.reflected { left } else { right };
            let planned = self
                .planned_method(attempt.class, attempt.name)
                .iter()
                .find(|planned| self.takes(&planned.signature, other))?;
            let class = self.types.class(attempt.class).name();
            let feature = format!("the operator {symbol} on '{class}' values is");
            Some(planned::planned(&feature, &planned.release, span))
        })
    }

    /// Returns the planned overloads of the method `name` an instance of `class` finds,
    /// on `class` or the nearest class it derives from that declares the method, as
    /// `True // 3` finds `int.__floordiv__`; none when that class declares only overloads
    /// TyPy runs.
    fn planned_method(&self, class: ClassId, name: &str) -> &[Planned] {
        let mut current = Some(class);
        while let Some(id) = current {
            let planned = self.builtins.planned_method(id, name);
            let class = self.types.class(id);
            if !planned.is_empty() || class.own_method(name).is_some() {
                return planned;
            }
            current = class.base();
        }
        &[]
    }

    /// Returns the methods Python tries, in order: the right operand's reflected method
    /// first when its class derives from the left's and defines that method anew, then the
    /// left's method, then the right's reflected method, which operands of one class
    /// never try.
    fn attempts<'name>(
        &self,
        left: ClassId,
        right: ClassId,
        method: &'name str,
        reflected: &'name str,
    ) -> Vec<Attempt<'name>> {
        let forward = Attempt {
            class: left,
            name: method,
            reflected: false,
        };
        if left == right {
            return vec![forward];
        }
        let backward = Attempt {
            class: right,
            name: reflected,
            reflected: true,
        };
        let overrides = self.types.is_subclass(right, left)
            && self.types.method(right, reflected).map(|(owner, _)| owner)
                != self.types.method(left, reflected).map(|(owner, _)| owner);
        if overrides {
            vec![backward, forward]
        } else {
            vec![forward, backward]
        }
    }

    /// Returns the overload of the method `name` of `class` whose one argument a value of
    /// type `other` goes to, and the type it returns.
    pub(super) fn method_taking(
        &self,
        class: ClassId,
        name: &str,
        other: TypeId,
    ) -> Option<(MethodRef, TypeId)> {
        let (owner, overloads) = self.types.method(class, name)?;
        overloads
            .iter()
            .enumerate()
            .find_map(|(overload, signature)| {
                self.takes(signature, other).then(|| {
                    let method = MethodRef {
                        class: owner,
                        name: name.to_owned(),
                        overload,
                    };
                    (method, signature.returns())
                })
            })
    }

    /// Returns whether a method of `signature`, which takes its receiver and one argument,
    /// takes a value of type `other` as the argument.
    fn takes(&self, signature: &Signature, other: TypeId) -> bool {
        matches!(
            signature.parameters(),
            [_, parameter] if self.types.is_assignable(other, parameter.ty())
        )
    }
}

/// Returns CPython's error for operands no method takes (`TY2002`), which names `**` with
/// `pow()`, as both call `__pow__`.
fn unsupported(symbol: &str, left: &str, right: &str, span: typy_lexer::Span) -> Diagnostic {
    let symbol = if symbol == "**" {
        "** or pow()"
    } else {
        symbol
    };
    Diagnostic::error(
        Code::UNSUPPORTED_OPERATION,
        format!("unsupported operand type(s) for {symbol}: '{left}' and '{right}'"),
        span.start()..span.end(),
    )
}

//! The `str` of a value of each built-in class, as `str()` gives it and `print` writes it:
//! an `int` in decimal, a `bool` as `True` or `False`, `None` as its name, and a `str` as
//! the value itself; and its `repr()`, the same text but for a `str`, which it quotes.

use typy_check::Expr;
use typy_ir::{RaisingOperation, Ty};
use typy_types::TypeId;

use crate::lowerer::Lowerer;
use crate::ownership::Lowered;

/// How the `str` of a value of a class is made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Text {
    /// An `int` in decimal.
    Int,
    /// `True` or `False`.
    Bool,
    /// A `float`, in its shortest digits (ADR-0053).
    Float,
    /// The text `None`.
    None,
    /// A `str` itself.
    Str,
}

/// Each built-in class whose values have a `str`, with how it is made.
const TEXTS: [(&str, Text); 5] = [
    ("int", Text::Int),
    ("bool", Text::Bool),
    ("float", Text::Float),
    ("NoneType", Text::None),
    ("str", Text::Str),
];

/// Returns how the `str` of a value of the type `ty` is made.
pub(crate) fn how(lowerer: &Lowerer<'_>, ty: TypeId) -> Text {
    let types = lowerer.types;
    let class = types
        .class_of(ty)
        .expect("the checker gives each expression of 0.5 one class");
    let &(_, how) = TEXTS
        .iter()
        .find(|(name, _)| *name == types.class(class).name())
        .expect("each class the stubs declare has a str");
    how
}

/// Returns the `str` of `value`, made as `how` says, and releases `value`: `str.from_int`
/// of an `int`, which raises `ValueError` past 4,300 digits at the call written at the
/// byte `at`, so the caller holds `value` until it returns; a constant for a `bool` or
/// `None`; and the value itself, still owned as it was, for a `str`.
pub(crate) fn text(lowerer: &mut Lowerer<'_>, value: Lowered, how: Text, at: u32) -> Lowered {
    if lowerer.is_union(value) {
        // A `float` place an `int` reaches writes each member as its own class does.
        let text = lowerer.each_member(&[value], &mut |lowerer, members| {
            let member = members[0];
            let held = member.value.expect("a member has a value");
            let how = match lowerer.builder.ty(held) {
                Ty::Int => Text::Int,
                Ty::Bool => Text::Bool,
                _ => Text::Float,
            };
            text(lowerer, member, how, at)
        });
        value.release(&mut lowerer.builder);
        return text;
    }
    let text = match how {
        Text::Int => {
            let number = value.value.expect("an int has a value");
            lowerer.raising(RaisingOperation::StrFromInt, vec![number], at)
        }
        Text::Bool => {
            let truth = value.value.expect("a bool has a value");
            Lowered::borrowed(lowerer.builder.str_from_bool(truth))
        }
        Text::Float => {
            let number = value.value.expect("a float has a value");
            Lowered::owned(lowerer.builder.str_from_float(number))
        }
        Text::None => Lowered::borrowed(lowerer.builder.const_str("None")),
        Text::Str => return value,
    };
    value.release(&mut lowerer.builder);
    text
}

/// Returns `repr()` of `value`, made as `how` says, and releases `value`: `str.repr` of a
/// `str`, and the `str` of a value of another class, which is the same text, made at the
/// call written at the byte `at`.
pub(crate) fn repr(lowerer: &mut Lowerer<'_>, value: Lowered, how: Text, at: u32) -> Lowered {
    if how != Text::Str {
        return text(lowerer, value, how, at);
    }
    let unquoted = value.value.expect("a str has a value");
    let quoted = lowerer.builder.str_repr(unquoted);
    value.release(&mut lowerer.builder);
    Lowered::owned(quoted)
}

/// How the text of a value is made: `text` or `repr`.
type Making = fn(&mut Lowerer<'_>, Lowered, Text, u32) -> Lowered;

/// Returns what `make`, `text` or `repr`, gives of `argument` at the call written at the
/// byte `at`: the argument evaluated and held while its text is made, which may raise,
/// so that path releases it.
pub(crate) fn of(lowerer: &mut Lowerer<'_>, argument: &Expr, at: u32, make: Making) -> Lowered {
    let held = lowerer.held.len();
    let value = lowerer.expr(argument);
    lowerer.hold(value);
    let how = how(lowerer, argument.ty());
    let text = make(lowerer, value, how, at);
    lowerer.let_go(held);
    text
}

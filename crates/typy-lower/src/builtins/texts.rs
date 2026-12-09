//! The `str` of a value of each built-in class, as `str()` gives it and `print` writes it:
//! an `int` in decimal, a `bool` as `True` or `False`, `None` as its name, and a `str` as
//! the value itself.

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
    /// The text `None`.
    None,
    /// A `str` itself.
    Str,
}

/// Each built-in class whose values have a `str`, with how it is made.
const TEXTS: [(&str, Text); 4] = [
    ("int", Text::Int),
    ("bool", Text::Bool),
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

/// Returns the `str` of `value`, made as `how` says, and releases `value`: a new `str` for
/// an `int`, a constant for a `bool` or `None`, and the value itself, still owned as it
/// was, for a `str`.
pub(crate) fn text(lowerer: &mut Lowerer<'_>, value: Lowered, how: Text) -> Lowered {
    let text = match how {
        Text::Int => {
            let number = value.value.expect("an int has a value");
            Lowered::owned(lowerer.builder.str_from_int(number))
        }
        Text::Bool => {
            let truth = value.value.expect("a bool has a value");
            Lowered::borrowed(lowerer.builder.str_from_bool(truth))
        }
        Text::None => Lowered::borrowed(lowerer.builder.const_str("None")),
        Text::Str => return value,
    };
    value.release(&mut lowerer.builder);
    text
}

//! The syntax tree: the nodes of CPython's `ast` module, and the values they hold.

#[path = "generated/ast.rs"]
#[rustfmt::skip]
#[allow(missing_docs, reason = "the fields are those of CPython's ast module, documented there")]
mod nodes;
mod teardown;

#[cfg(test)]
mod tests;

pub use nodes::*;
pub use typy_lexer::Span;
use typy_lexer::{Number, Text};

/// A name, in NFKC, as CPython normalizes it (LR 2.3.4).
pub type Identifier = String;

/// The value of a `Constant`, or of a `MatchSingleton` pattern.
#[derive(Debug, Clone, PartialEq)]
pub enum ConstantValue {
    /// `None`.
    None,
    /// `True`.
    True,
    /// `False`.
    False,
    /// `...`.
    Ellipsis,
    /// A number: an integer, a float or an imaginary number.
    Number(Number),
    /// A `str`.
    Text(Text),
    /// A `bytes`.
    Bytes(Vec<u8>),
}

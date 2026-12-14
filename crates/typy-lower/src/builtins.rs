//! What each built-in method, function and class lowers to: an operation of TyIR, or,
//! for `print`, the `str` of each value written with the separator and the end.

mod classes;
mod functions;
mod methods;
mod texts;
mod truth;

pub(crate) use classes::construct;
pub(crate) use functions::{Call, call};
pub(crate) use methods::{Order, converts_int, exponent, method, power, raising, unary};
pub(crate) use truth::{truth, truth_value};

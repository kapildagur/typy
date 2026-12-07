//! What each built-in method and function lowers to: an operation of TyIR, or, for
//! `print`, the `str` of each value written with the separator and the end.

mod functions;
mod methods;

pub(crate) use functions::call;
pub(crate) use methods::{exponent, method, power, unary};

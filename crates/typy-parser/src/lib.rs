//! The parser of TyPy: tokens to the syntax tree of CPython's `ast` module.
//!
//! The tree's nodes are generated from CPython 3.15.2's `Python.asdl` (ADR-0027), with
//! the same nodes and fields as `ast`, each placed by the `Span` of its bytes.

pub mod ast;

#[cfg(test)]
mod tests;

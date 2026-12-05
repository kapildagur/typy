//! The codes of diagnostics: ``TY`` and four digits, one for each class of CPython's
//! errors and one for each rule of TyPy's, never given a second meaning (ADR-0040).

mod registry;
#[cfg(test)]
mod tests;

use std::fmt;

use registry::REGISTRY;

/// A stable code, written `TY` and four digits, such as `TY2003`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Code(u16);

/// What a code's first digit says of where a diagnostic comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Family {
    /// `TY0`: an error or a warning of CPython's, with CPython's class and message.
    CPython,
    /// `TY1`: a rule of TyPy's on files, names and modules.
    Names,
    /// `TY2`: a rule of TyPy's on types.
    Types,
    /// `TY7`: a feature a later release plans.
    Planned,
    /// `TY8`: a problem of TyPy's installation, such as a tool that is not installed.
    Installation,
    /// `TY9`: an internal error of the compiler.
    Internal,
}

impl Code {
    /// `TY0001`: CPython's `SyntaxError`.
    pub const SYNTAX_ERROR: Self = Self(1);
    /// `TY0002`: CPython's `IndentationError`.
    pub const INDENTATION_ERROR: Self = Self(2);
    /// `TY0003`: CPython's `TabError`.
    pub const TAB_ERROR: Self = Self(3);
    /// `TY0004`: CPython's `MemoryError` for a source nested deeper than its parser goes.
    pub const MEMORY_ERROR: Self = Self(4);
    /// `TY0005`: a `ValueError` CPython raises while compiling a source.
    pub const VALUE_ERROR: Self = Self(5);
    /// `TY0006`: a `UnicodeDecodeError` CPython raises while compiling a source.
    pub const UNICODE_DECODE_ERROR: Self = Self(6);
    /// `TY0007`: a `UnicodeEncodeError` CPython raises while compiling a source.
    pub const UNICODE_ENCODE_ERROR: Self = Self(7);
    /// `TY0008`: CPython's `RecursionError` for a source nested deeper than its compiler
    /// goes.
    pub const RECURSION_ERROR: Self = Self(8);
    /// `TY0101`: CPython's `SyntaxWarning`.
    pub const SYNTAX_WARNING: Self = Self(101);
    /// `TY1001`: a source whose name does not end with `.py`.
    pub const SOURCE_NAME: Self = Self(1001);
    /// `TY1002`: a source file that cannot be read.
    pub const SOURCE_UNREADABLE: Self = Self(1002);
    /// `TY1003`: an output file that cannot be written.
    pub const OUTPUT_UNWRITABLE: Self = Self(1003);
    /// `TY2001`: a value goes where its type is not assignable.
    pub const NOT_ASSIGNABLE: Self = Self(2001);
    /// `TY2002`: no method of either operand accepts the operation.
    pub const UNSUPPORTED_OPERATION: Self = Self(2002);
    /// `TY2003`: a parameter or a return without an annotation.
    pub const MISSING_ANNOTATION: Self = Self(2003);
    /// `TY2004`: a name with no binding in the module, which is no built-in.
    pub const UNDEFINED_NAME: Self = Self(2004);
    /// `TY2005`: a variable given a type other than the one its first binding fixed.
    pub const TYPE_CHANGED: Self = Self(2005);
    /// `TY2006`: a call whose arguments do not match the parameters.
    pub const ARGUMENTS_MISMATCH: Self = Self(2006);
    /// `TY2007`: a variable read where it may be unassigned.
    pub const POSSIBLY_UNASSIGNED: Self = Self(2007);
    /// `TY2008`: a function that must return a value can reach its end.
    pub const MISSING_RETURN: Self = Self(2008);
    /// `TY2009`: an annotation that names no type TyPy knows.
    pub const UNKNOWN_TYPE: Self = Self(2009);
    /// `TY7000`: a feature a later release plans.
    pub const PLANNED: Self = Self(7000);
    /// `TY8001`: a TyPy home that cannot be found or holds no runtime archive.
    pub const MISSING_RUNTIME: Self = Self(8001);
    /// `TY8002`: a linker driver that does not start.
    pub const MISSING_LINKER: Self = Self(8002);
    /// `TY9000`: an internal error of the compiler.
    pub const INTERNAL: Self = Self(9000);

    /// Returns every code of the registry, in order.
    pub fn all() -> impl Iterator<Item = Self> {
        REGISTRY.iter().map(|entry| entry.code)
    }

    /// Returns the code's four digits.
    #[must_use]
    pub const fn number(self) -> u16 {
        self.0
    }

    /// Returns the family the code's first digit names.
    #[must_use]
    pub const fn family(self) -> Family {
        match self.0 / 1000 {
            0 => Family::CPython,
            1 => Family::Names,
            2 => Family::Types,
            7 => Family::Planned,
            8 => Family::Installation,
            _ => Family::Internal,
        }
    }

    /// Returns the one line that says what the code stands for.
    #[must_use]
    pub fn summary(self) -> &'static str {
        registry::entry(self).summary
    }
}

/// Writes the code as `TY` and its four digits.
impl fmt::Display for Code {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "TY{:04}", self.0)
    }
}

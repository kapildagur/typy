//! Every code ever given, in order, with what it stands for. A code stays here once
//! given, so it is never given a second meaning (DIA-09).

use super::Code;

/// A code and the one line that says what it stands for.
pub(super) struct Entry {
    pub(super) code: Code,
    pub(super) summary: &'static str,
}

/// The registry, in the order of the codes.
pub(super) const REGISTRY: [Entry; 25] = [
    Entry {
        code: Code::SYNTAX_ERROR,
        summary: "CPython's SyntaxError",
    },
    Entry {
        code: Code::INDENTATION_ERROR,
        summary: "CPython's IndentationError",
    },
    Entry {
        code: Code::TAB_ERROR,
        summary: "CPython's TabError",
    },
    Entry {
        code: Code::MEMORY_ERROR,
        summary: "CPython's MemoryError for a source nested deeper than its parser goes",
    },
    Entry {
        code: Code::VALUE_ERROR,
        summary: "a ValueError CPython raises while compiling a source",
    },
    Entry {
        code: Code::UNICODE_DECODE_ERROR,
        summary: "a UnicodeDecodeError CPython raises while compiling a source",
    },
    Entry {
        code: Code::UNICODE_ENCODE_ERROR,
        summary: "a UnicodeEncodeError CPython raises while compiling a source",
    },
    Entry {
        code: Code::RECURSION_ERROR,
        summary: "CPython's RecursionError for a source nested deeper than its compiler goes",
    },
    Entry {
        code: Code::SYNTAX_WARNING,
        summary: "CPython's SyntaxWarning",
    },
    Entry {
        code: Code::SOURCE_NAME,
        summary: "a source whose name does not end with .py",
    },
    Entry {
        code: Code::SOURCE_UNREADABLE,
        summary: "a source file that cannot be read",
    },
    Entry {
        code: Code::OUTPUT_UNWRITABLE,
        summary: "an output file that cannot be written",
    },
    Entry {
        code: Code::NOT_ASSIGNABLE,
        summary: "a value goes where its type is not assignable",
    },
    Entry {
        code: Code::UNSUPPORTED_OPERATION,
        summary: "no method of either operand accepts the operation",
    },
    Entry {
        code: Code::MISSING_ANNOTATION,
        summary: "a parameter or a return without an annotation",
    },
    Entry {
        code: Code::UNDEFINED_NAME,
        summary: "a name with no binding in the module, which is no built-in",
    },
    Entry {
        code: Code::TYPE_CHANGED,
        summary: "a variable given a type other than the one its first binding fixed",
    },
    Entry {
        code: Code::ARGUMENTS_MISMATCH,
        summary: "a call whose arguments do not match the parameters",
    },
    Entry {
        code: Code::POSSIBLY_UNASSIGNED,
        summary: "a variable read where it may be unassigned",
    },
    Entry {
        code: Code::MISSING_RETURN,
        summary: "a function that must return a value can reach its end",
    },
    Entry {
        code: Code::UNKNOWN_TYPE,
        summary: "an annotation that names no type TyPy knows",
    },
    Entry {
        code: Code::PLANNED,
        summary: "a feature a later release plans",
    },
    Entry {
        code: Code::MISSING_RUNTIME,
        summary: "a TyPy home that cannot be found or holds no runtime archive",
    },
    Entry {
        code: Code::MISSING_LINKER,
        summary: "a linker driver that does not start",
    },
    Entry {
        code: Code::INTERNAL,
        summary: "an internal error of the compiler",
    },
];

/// Returns the entry of `code`, which every code has, as only the registry's constants
/// make one.
pub(super) fn entry(code: Code) -> &'static Entry {
    REGISTRY
        .iter()
        .find(|entry| entry.code == code)
        .expect("every code is in the registry")
}

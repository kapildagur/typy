//! The operator methods of Python's built-in classes that the built-ins' stub does not
//! declare yet, each with the release that plans it: `int.__truediv__` with EXP-02 in
//! 0.5, `str.__mod__` with LIB-10 in 0.7, and so on. A reflected method is here only
//! where it gives a result that the left operand's method does not, as `str.__rmul__`
//! gives `2 * 'a'`: `int.__radd__` gives one only for an `int` on the left, whose
//! `__add__` gives it first, and `str.__rmod__` gives none.

/// Each method, by its class and its name, with the release that plans it.
pub(super) const METHODS: [(&str, &str, &str); 16] = [
    ("int", "__truediv__", "0.5"),
    ("int", "__mod__", "0.5"),
    ("int", "__pow__", "0.5"),
    ("int", "__lshift__", "0.5"),
    ("int", "__rshift__", "0.5"),
    ("int", "__floordiv__", "0.5"),
    ("str", "__add__", "0.5"),
    ("str", "__mul__", "0.5"),
    ("str", "__rmul__", "0.5"),
    ("str", "__mod__", "0.7"),
    ("str", "__eq__", "0.5"),
    ("str", "__ne__", "0.5"),
    ("str", "__lt__", "0.5"),
    ("str", "__le__", "0.5"),
    ("str", "__gt__", "0.5"),
    ("str", "__ge__", "0.5"),
];

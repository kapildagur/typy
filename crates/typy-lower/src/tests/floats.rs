//! `float` values: constants, their negation and absolute value, their text, and the
//! variables that hold them, none of which counts a reference.

use super::lowered;

#[test]
fn a_float_is_a_constant_whose_negation_absolute_value_and_text_are_its_own() {
    let text = lowered("print(-1.5, abs(-0.5), +2.5)\n");
    for part in [
        "  %0 = const.float 1.5\n  %1 = float.neg %0\n  %2 = const.float 0.5\n  \
         %3 = float.neg %2\n  %4 = float.abs %3\n  %5 = const.float 2.5\n  \
         %6 = str.from_float %1\n",
        "  %10 = str.from_float %5\n  call.runtime @typy_write_stdout(%10)\n  release %10\n",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
}

#[test]
fn a_float_variable_is_a_global_and_an_unassigned_local_starts_at_zero() {
    let text = lowered(
        "def f(flag: bool) -> float:\n    if flag:\n        x = 1.5\n    return 0.5\n\
         total = f(True)\nprint(total)\n",
    );
    for part in [
        "global @total: Float\n",
        "b1:\n  %1 = const.float 1.5\n  jump b3(%1)\n\
         b2:\n  %3 = const.float 0.0\n  jump b3(%3)\n\
         b3(%2: Float):\n  %4 = const.float 0.5\n  return %4\n",
        "b1(%1: Float):\n  global.store @total, %1\n  %2 = global.load @total\n  \
         %3 = str.from_float %2\n",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
}

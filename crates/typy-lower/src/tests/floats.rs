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

#[test]
fn float_arithmetic_comparisons_truth_and_division_lower_to_float_operations() {
    let text = lowered("x = 1.5\nprint(x + x, x < 2.0, x / 0.5)\nif x:\n    pass\n");
    for part in [
        "  %3 = float.add %1, %2\n",
        "  %6 = float.lt %4, %5\n",
        "  float.truediv %7, %8 line 2, ok b1(), error b2()\nb1(%9: Float):\n",
        "  %17 = const.float 0.0\n  %18 = float.ne %16, %17\n  branch %18, b3(), b4()\n",
        "b2:\n  global.clear @x\n  propagate\n",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
}

#[test]
fn min_of_floats_joins_the_one_kept_and_counts_no_reference() {
    let text = lowered("print(min(1.5, 0.5))\n");
    assert!(
        text.contains(
            "  %2 = float.lt %1, %0\n  branch %2, b1(), b2()\nb1:\n  jump b3(%1)\n\
             b2:\n  jump b3(%0)\nb3(%3: Float):\n  %4 = str.from_float %3\n"
        ),
        "{text}"
    );
}

#[test]
fn an_int_operand_converts_for_arithmetic_and_compares_exactly() {
    let text = lowered("n = 3\nprint(1.5 + n, n / 2.5, n < 2.5)\n");
    for part in [
        "  float.from_int %2 line 2, ok b1(), error b2()\nb1(%3: Float):\n  \
         %4 = float.add %1, %3\n",
        "  float.from_int %5 line 2, ok b3(), error b4()\n",
        "b3(%7: Float):\n  float.truediv %7, %6 line 2, ok b5(), error b6()\n",
        "  %11 = float.gt_int %10, %9\n",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
}

#[test]
fn an_int_divided_by_an_int_is_int_truediv_which_may_raise() {
    let text = lowered("def ratio(a: int, b: int) -> float:\n    return a / b\n");
    assert!(
        text.contains("  int.truediv %0, %1 line 2, ok b1(), error b2()\nb1(%2: Float):\n"),
        "{text}"
    );
}

#[test]
fn floor_division_and_modulo_of_floats_may_raise_and_keep_the_written_order() {
    let text = lowered("def f(x: float, n: int) -> float:\n    return x // 2.5 + n % x\n");
    for part in [
        "  float.floordiv %0, %2 line 2, ok b1(), error b2()\n",
        "  float.from_int %1 line 2, ok b3(), error b4()\n",
        "b3(%4: Float):\n  float.mod %4, %0 line 2, ok b5(), error b6()\n",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
}

#[test]
fn a_float_power_may_raise_and_keeps_the_written_order() {
    let text = lowered("def f(x: float, n: int) -> float:\n    return x ** n + 2 ** x\n");
    for part in [
        "  float.from_int %1 line 2, ok b1(), error b2()\n",
        "b1(%2: Float):\n  float.pow %0, %2 line 2, ok b3(), error b4()\n",
        "b5(%5: Float):\n  float.pow %5, %0 line 2, ok b7(), error b8()\n",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
}

#[test]
fn float_of_an_int_and_of_a_str_may_raise_and_of_a_float_is_itself() {
    let text = lowered(
        "def f(n: int, s: str, x: float) -> float:\n    return float(n) + float(s) + float(x) + float()\n",
    );
    for part in [
        "  float.from_int %0 line 2, ok b1(), error b2()\n",
        "b1(%3: Float):\n  str.to_float %1 line 2, ok b3(), error b4()\n",
        "b3(%4: Float):\n  %5 = float.add %3, %4\n  %6 = float.add %5, %2\n",
        "const.float 0.0",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
}

#[test]
fn int_of_a_float_may_raise() {
    let text = lowered("def f(x: float) -> int:\n    return int(x)\n");
    assert!(
        text.contains("  int.from_float %0 line 2, ok b1(), error b2()\nb1(%1: Int):\n"),
        "{text}"
    );
}

#[test]
fn equality_of_values_no_method_takes_is_their_identity_once_both_are_evaluated() {
    let text = lowered(
        "def x() -> float:\n    return 1.5\n\
         print(x() == None, None != x(), None == None, 'ab' * 9 == None)\n",
    );
    for part in [
        "b1(%0: Float):\n  %1 = const.bool False\n  call @x() line 3",
        "b3(%2: Float):\n  %3 = const.bool True\n  %4 = const.bool True\n",
        "str.repeat",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
    // The str the repetition made is released once compared, and the answer is False.
    let repeated = &text[text.find("str.repeat").expect("a repetition")..];
    assert!(repeated.contains("release %"), "{text}");
    assert!(repeated.contains("const.bool False"), "{text}");
}

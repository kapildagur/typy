//! A `float` place an `int` reaches (ADR-0015): each such place a union of an `int` and
//! a `float`, found by lowering the module again until none is new, and each operation
//! on a union taken apart by a `match`, as CPython acts on the class there.

use super::lowered;

/// A function that gives back the `float` it takes, so its result is a union once an
/// `int` reaches its parameter.
const NUMBER: &str = "def number(value: float) -> float:\n    return value\n";

#[test]
fn each_place_an_int_reaches_holds_a_union() {
    let text = lowered(
        "def pick(flag: bool) -> float:\n    if flag:\n        return 3\n    return 0.5\n\
         x: float = 1\ny = pick(True)\nprint(x, y, 1 if x else 2.5, y or 7)\n",
    );
    for part in [
        "global @x: Union(Int, Float)\n",
        "global @y: Union(Int, Float)\n",
        "function @pick(%0: Bool) -> Union(Int, Float) {\n",
        "union.wrap %",
        "match %",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
}

#[test]
fn a_float_place_no_int_reaches_stays_a_double() {
    let text = lowered("x: float = 1.5\nprint(x + 1)\n");
    assert!(text.contains("global @x: Float\n"), "{text}");
    assert!(!text.contains("Union"), "{text}");
}

#[test]
fn arithmetic_on_unions_takes_each_class_s_method_in_each_arm() {
    let text = lowered(&format!(
        "{NUMBER}a = number(7)\nb = number(2)\nc = number(2.5)\nn = 2\n\
         print(a + b, a / b, a // b, a % b, a ** n, a ** 2, 2 ** b, a + c, c - a, a * 2.0)\n\
         print(a == 7, a < c, c < a, a <= 7 < 8.0, a == None, -a, +a)\n"
    ));
    for part in [
        "int.add %",
        "int.truediv %",
        "int.floordiv %",
        "int.mod %",
        "int.pow %",
        "float.pow %",
        "int.mul %",
        "float.add %",
        "float.from_int %",
        "float.lt_int %",
        "int.neg %",
        "float.neg %",
        "int.lt %",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
}

#[test]
fn text_truth_abs_and_conversions_of_a_union_act_on_each_member() {
    let text = lowered(&format!(
        "{NUMBER}a = number(3)\nprint(str(a), repr(a), abs(number(-3)), int(a), float(a))\n\
         if a:\n    print(not a, a and 0.5)\n"
    ));
    for part in [
        "str.from_int %",
        "str.from_float %",
        "int.abs %",
        "float.abs %",
        "int.from_float %",
        "float.from_int %",
        "int.truth %",
        "float.ne %",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
}

#[test]
fn min_and_max_of_ints_and_floats_compare_exactly_and_join_a_union() {
    let text = lowered(&format!(
        "{NUMBER}print(min(1, 2.5), max(number(3), 1.5), min(number(1), number(2)))\n"
    ));
    for part in [
        "float.gt_int %",
        "float.lt_int %",
        "int.lt %",
        "union.wrap %",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
}

#[test]
fn a_union_local_carries_through_a_loop_and_a_branch() {
    let text = lowered(
        "def total(count: int) -> float:\n    result: float = 0\n    for i in range(count):\n\
         \x20       result = result + i\n    return result\nprint(total(3))\n",
    );
    assert!(
        text.contains("function @total(%0: Int) -> Union(Int, Float) {\n"),
        "{text}"
    );
}

#[test]
fn a_return_without_a_value_in_a_function_with_a_union_place_gives_none() {
    let text = lowered(
        "def show(value: float) -> None:\n    print(value)\n    return\nshow(1)\nshow(0.5)\n",
    );
    assert!(
        text.contains("function @show(%0: Union(Int, Float)) -> None {\n"),
        "{text}"
    );
}

#[test]
fn a_bool_operand_is_the_int_0_or_1_and_bool_s_bits_give_a_bool() {
    let text = lowered(
        "def flag(value: bool) -> bool:\n    return value\nt = flag(True)\n\
         print(t + 1, -t, t ** 2, 1 < t, t * 2.5, 'ab'[t], t & t, t | 1, 2 ^ t)\n",
    );
    for part in [
        "int.from_bool %",
        "int.add %",
        "int.neg %",
        "int.mul %",
        "int.lt %",
        "float.from_int %",
        "str.getitem %",
        "int.and %",
        "int.truth %",
        "int.or %",
        "int.xor %",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
}

#[test]
fn a_bool_where_an_int_or_a_float_is_declared_keeps_its_class_in_a_union() {
    let text = lowered(&format!(
        "{NUMBER}x: int = True\nprint(x)\nif x:\n    print(x + 1)\nfor i in range(x):\n    pass\n\
         y: float = 1\ny = True\ny = number(2)\nprint(y)\n"
    ));
    for part in [
        "global @x: Union(Int, Bool)\n",
        "global @y: Union(Int, Float, Bool)\n",
        "str.from_bool %",
        "int.from_bool %",
        "union.wrap %",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
}

#[test]
fn a_union_place_that_gains_a_class_later_and_the_bits_of_two_bool_members() {
    let text = lowered(
        "def same(value: int) -> int:\n    return value\nz: float = 1\nz = same(True)\n\
         x: int = True\nw = same(True)\nprint(x & w, 1 & x, x | 2)\n",
    );
    for part in [
        "global @z: Union(Int, Float, Bool)\n",
        "int.and %",
        "int.truth %",
        "int.or %",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
}

#[test]
fn identity_compares_one_type_bit_for_bit_a_shared_member_as_a_union_and_others_never() {
    let text = lowered(
        "def nothing() -> None:\n    return None\n\
         def whole(value: int) -> int:\n    return value\n\
         x: int = True\nt = True\n\
         print(nothing() is None, t is x, whole(1) is x, 1.5 is not 'a', nothing() is t)\n",
    );
    for part in [
        "identical %",
        "union.wrap %",
        "const.bool True",
        "const.bool False",
        "bool.not %",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
}

#[test]
fn a_parameter_a_call_leaves_out_takes_its_default_constant() {
    let text = lowered(
        "def scale(value: float, factor: float = 2, *, name: str = 'x') -> float:\n    \
         return value * factor\nprint(scale(1.5), scale(1.5, 0.5, name='y'))\n",
    );
    assert!(text.contains("const.int 2"), "{text}");
    assert!(text.contains("const.str \"x\""), "{text}");
}

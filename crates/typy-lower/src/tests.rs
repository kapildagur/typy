//! The TyIR of each program the checker accepts, as text, and that the verifier accepts
//! it.

mod branches;
mod floats;
mod iteration;
mod loops;
mod raising;
mod unions;

use typy_check::{Builtins, check_module};
use typy_lexer::Source;
use typy_parser::{ParseOptions, parse_module};
use typy_resolve::resolve_module;

/// Returns the TyIR text of `text`, which the checker accepts, checking the verifier
/// accepts it.
fn lowered(text: &str) -> String {
    lowered_from("", text)
}

/// Returns the TyIR, as text, of the program `text`, whose source is at `path`, which
/// TyPy accepts and TyIR's verifier accepts once lowered.
fn lowered_from(path: &str, text: &str) -> String {
    let source = Source::new(text).expect("a source");
    let parsed = parse_module(&source, ParseOptions::default()).expect("valid Python");
    let builtins = Builtins::load().expect("the shipped stub");
    let table = resolve_module(parsed.module(), &source).expect("names CPython resolves");
    let typed = check_module(parsed.module(), &table, &builtins).expect("a program TyPy accepts");
    let module = crate::lower(&typed, path, text);
    assert_eq!(typy_ir::verify(&module), Vec::<String>::new());
    module.text()
}

#[test]
fn the_program_of_the_first_slice_lowers_to_its_tyir() {
    assert_eq!(
        lowered("print(1 + 2)\n"),
        "function @__main__() -> None {\n\
         b0:\n  \
         %0 = const.int 1\n  \
         %1 = const.int 2\n  \
         %2 = int.add %0, %1\n  \
         str.from_int %2 line 1, ok b1(), error b2()\n\
         b1(%3: Str):\n  \
         release %2\n  \
         call.runtime @typy_write_stdout(%3)\n  \
         release %3\n  \
         %4 = const.str \"\\n\"\n  \
         call.runtime @typy_write_stdout(%4)\n  \
         return\n\
         b2:\n  \
         release %2\n  \
         propagate\n\
         }\n"
    );
}

#[test]
fn each_int_operator_lowers_to_its_operation() {
    for (symbol, operation) in [
        ("+", "add"),
        ("-", "sub"),
        ("*", "mul"),
        ("&", "and"),
        ("|", "or"),
        ("^", "xor"),
    ] {
        let text = lowered(&format!("print(7 {symbol} 3)\n"));
        assert!(
            text.contains(&format!("  %2 = int.{operation} %0, %1\n")),
            "{text}"
        );
    }
}

#[test]
fn each_int_comparison_lowers_to_its_operation_whose_bool_needs_no_release() {
    for (symbol, comparison) in [
        ("==", "eq"),
        ("!=", "ne"),
        ("<", "lt"),
        ("<=", "le"),
        (">", "gt"),
        (">=", "ge"),
    ] {
        let text = lowered(&format!("print(7 {symbol} 3)\n"));
        assert!(
            text.contains(&format!(
                "  %2 = int.{comparison} %0, %1\n  %3 = str.from_bool %2\n"
            )),
            "{text}"
        );
    }
    let text = lowered("print(1 + 2 < 4)\n");
    assert!(
        text.contains(
            "  %2 = int.add %0, %1\n  %3 = const.int 4\n  %4 = int.lt %2, %3\n  \
             release %2\n  %5 = str.from_bool %4\n  call.runtime @typy_write_stdout(%5)\n  \
             %6 = const.str \"\\n\"\n"
        ),
        "{text}"
    );
}

#[test]
fn a_power_lowers_to_multiplications_by_squaring_from_the_highest_bit() {
    let text = lowered("print(7 ** 5)\n");
    assert!(
        text.contains(
            "  %0 = const.int 7\n  %1 = int.mul %0, %0\n  %2 = int.mul %1, %1\n  \
             release %1\n  %3 = int.mul %2, %0\n  release %2\n  str.from_int %3 line 1, ok b1(), error b2()\nb1(%4: Str):\n"
        ),
        "{text}"
    );
    let text = lowered("print(1 ** 18446744073709551616)\n");
    assert_eq!(text.matches("int.mul").count(), 64, "{text}");
}

#[test]
fn a_power_of_zero_is_one_and_of_one_is_the_base_once_the_base_is_evaluated() {
    let cases = [
        (
            "print(7 ** 0)\n",
            "  %0 = const.int 7\n  %1 = const.int 1\n  str.from_int %1 line 1, ok b1(), error b2()\nb1(%2: Str):\n",
        ),
        (
            "print(7 ** 1)\n",
            "  %0 = const.int 7\n  str.from_int %0 line 1, ok b1(), error b2()\nb1(%1: Str):\n",
        ),
        (
            "print((1 + 2) ** 0)\n",
            "  %2 = int.add %0, %1\n  release %2\n  %3 = const.int 1\n",
        ),
        (
            "print((1 + 2) ** 1)\n",
            "  %2 = int.add %0, %1\n  str.from_int %2 line 1, ok b1(), error b2()\nb1(%3: Str):\n",
        ),
        (
            "print((1 + 2) ** 2)\n",
            "  %2 = int.add %0, %1\n  %3 = int.mul %2, %2\n  release %2\n",
        ),
    ];
    for (source, expected) in cases {
        let text = lowered(source);
        assert!(text.contains(expected), "{source:?}: {text}");
    }
}

#[test]
fn abs_lowers_to_int_abs_of_its_argument_which_it_releases() {
    let text = lowered("print(abs(-7))\n");
    assert!(
        text.contains(
            "  %0 = const.int 7\n  %1 = int.neg %0\n  %2 = int.abs %1\n  release %1\n  \
             str.from_int %2 line 1, ok b1(), error b2()\nb1(%3: Str):\n"
        ),
        "{text}"
    );
}

#[test]
fn min_and_max_fold_their_values_in_order_and_release_each_partial_result() {
    let text = lowered("print(min(3, 1 + 1, 7, key=None))\n");
    assert!(
        text.contains(
            "  %0 = const.int 3\n  %1 = const.int 1\n  %2 = const.int 1\n  \
             %3 = int.add %1, %2\n  %4 = const.int 7\n  %5 = int.min %0, %3\n  \
             %6 = int.min %5, %4\n  release %5\n  release %3\n  str.from_int %6 line 1, ok b1(), error b2()\nb1(%7: Str):\n"
        ),
        "{text}"
    );
    let text = lowered("print(max(3, 4))\n");
    assert!(
        text.contains(
            "  %2 = int.max %0, %1\n  str.from_int %2 line 1, ok b1(), error b2()\nb1(%3: Str):\n"
        ),
        "{text}"
    );
}

#[test]
fn min_of_str_values_joins_the_one_kept_and_retains_it() {
    let text = lowered("print(min('b', 'a'))\n");
    assert!(
        text.contains(
            "  %2 = str.lt %1, %0\n  branch %2, b1(), b2()\nb1:\n  jump b3(%1)\nb2:\n  \
             jump b3(%0)\nb3(%3: Str):\n  retain %3\n"
        ),
        "{text}"
    );
    let text = lowered("print(max('b', 'a', 'c' * 20))\n");
    assert!(text.contains("  %7 = str.gt %4, %6\n"), "{text}");
    assert!(text.contains("  retain %8\n  release %4\n"), "{text}");
}

#[test]
fn int_of_nothing_is_zero_and_of_an_int_is_the_int_itself() {
    let cases = [
        (
            "print(int())\n",
            "  %0 = const.int 0\n  str.from_int %0 line 1, ok b1(), error b2()\nb1(%1: Str):\n",
        ),
        (
            "print(int(7))\n",
            "  %0 = const.int 7\n  str.from_int %0 line 1, ok b1(), error b2()\nb1(%1: Str):\n",
        ),
        (
            "print(int(1 + 2))\n",
            "  %2 = int.add %0, %1\n  str.from_int %2 line 1, ok b1(), error b2()\nb1(%3: Str):\n  release %2\n",
        ),
    ];
    for (source, expected) in cases {
        let text = lowered(source);
        assert!(text.contains(expected), "{source:?}: {text}");
    }
}

#[test]
fn str_of_a_value_is_its_text_and_of_a_str_the_str_itself() {
    let cases = [
        (
            "print(len(str()))\n",
            "  %0 = const.str \"\"\n  %1 = str.len %0\n",
        ),
        (
            "print(len(str(1 + 2)))\n",
            "  %2 = int.add %0, %1\n  str.from_int %2 line 1, ok b1(), error b2()\nb1(%3: Str):\n  release %2\n  %4 = str.len %3\n  \
             release %3\n",
        ),
        (
            "print(len(str(True)))\n",
            "  %0 = const.bool True\n  %1 = str.from_bool %0\n  %2 = str.len %1\n",
        ),
        (
            "print(len(str(None)))\n",
            "  %0 = const.str \"None\"\n  %1 = str.len %0\n",
        ),
        (
            "print(len(str(object='ab' + 'cd')))\n",
            "  %2 = str.concat %0, %1\n  %3 = str.len %2\n  release %2\n",
        ),
    ];
    for (source, expected) in cases {
        let text = lowered(source);
        assert!(text.contains(expected), "{source:?}: {text}");
    }
    let text = lowered("print(str(1 + 2), repr(3 + 4))\n");
    for part in [
        "  str.from_int %2 line 1, ok b1(), error b2()\n",
        "b2:\n  release %2\n  propagate\n",
        "  str.from_int %6 line 1, ok b3(), error b4()\n",
        "b4:\n  release %6\n  release %3\n  propagate\n",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
}

#[test]
fn repr_of_a_str_quotes_it_and_of_another_value_is_its_str() {
    let cases = [
        (
            "print(len(repr('ab' + 'c')))\n",
            "  %2 = str.concat %0, %1\n  %3 = str.repr %2\n  release %2\n  %4 = str.len %3\n  \
             release %3\n",
        ),
        (
            "print(len(repr(7)))\n",
            "  %0 = const.int 7\n  str.from_int %0 line 1, ok b1(), error b2()\nb1(%1: Str):\n  %2 = str.len %1\n  release %1\n",
        ),
        (
            "print(len(repr(None)))\n",
            "  %0 = const.str \"None\"\n  %1 = str.len %0\n",
        ),
    ];
    for (source, expected) in cases {
        let text = lowered(source);
        assert!(text.contains(expected), "{source:?}: {text}");
    }
}

#[test]
fn int_of_a_str_is_str_to_int_in_base_10_or_the_base_given() {
    let text = lowered("print(int('12'))\n");
    assert!(
        text.contains(
            "  %0 = const.str \"12\"\n  %1 = const.int 10\n  \
             str.to_int %0, %1 line 1, ok b1(), error b2()\nb1(%2: Int):\n"
        ),
        "{text}"
    );
    let text = lowered("print(int('f' * 20, base=2 ** 70))\n");
    assert!(
        text.contains("  str.to_int %2, %11 line 1, ok b3(), error b4()\n"),
        "{text}"
    );
    assert!(
        text.contains("b4:\n  release %11\n  release %2\n  propagate\n"),
        "{text}"
    );
}

#[test]
fn bool_of_nothing_is_false_and_of_a_value_is_its_truth() {
    let cases = [
        (
            "print(bool())\n",
            "  %0 = const.bool False\n  %1 = str.from_bool %0\n",
        ),
        (
            "print(bool(7))\n",
            "  %0 = const.int 7\n  %1 = int.truth %0\n  %2 = str.from_bool %1\n",
        ),
        (
            "print(bool('ab' + 'c'))\n",
            "  %2 = str.concat %0, %1\n  %3 = str.len %2\n  %4 = int.truth %3\n  release %2\n",
        ),
    ];
    for (source, expected) in cases {
        let text = lowered(source);
        assert!(text.contains(expected), "{source:?}: {text}");
    }
}

#[test]
fn a_unary_operator_lowers_to_its_operation_and_plus_to_its_operand() {
    assert!(lowered("print(-7)\n").contains("  %0 = const.int 7\n  %1 = int.neg %0\n"));
    assert!(lowered("print(~7)\n").contains("  %0 = const.int 7\n  %1 = int.invert %0\n"));
    let text = lowered("big = 18446744073709551616\nprint(+big)\n");
    assert!(
        text.contains(
            "  %1 = global.load @big\n  str.from_int %1 line 2, ok b1(), error b2()\nb1(%2: Str):\n"
        ),
        "{text}"
    );
    let text = lowered("print(+(0 - 18446744073709551616))\n");
    assert!(
        text.contains("  %2 = int.sub %0, %1\n  str.from_int %2 line 1, ok b1(), error b2()\nb1(%3: Str):\n  release %2\n"),
        "{text}"
    );
}

#[test]
fn print_writes_a_separator_between_values_and_none_as_its_text() {
    assert_eq!(
        lowered("print(7, print(), sep=print())\n"),
        "function @__main__() -> None {\n\
         b0:\n  \
         %0 = const.int 7\n  \
         %1 = const.str \"\\n\"\n  \
         call.runtime @typy_write_stdout(%1)\n  \
         %2 = const.str \"\\n\"\n  \
         call.runtime @typy_write_stdout(%2)\n  \
         str.from_int %0 line 1, ok b1(), error b2()\nb1(%3: Str):\n  \
         call.runtime @typy_write_stdout(%3)\n  \
         release %3\n  \
         %4 = const.str \" \"\n  \
         call.runtime @typy_write_stdout(%4)\n  \
         %5 = const.str \"None\"\n  \
         call.runtime @typy_write_stdout(%5)\n  \
         %6 = const.str \"\\n\"\n  \
         call.runtime @typy_write_stdout(%6)\n  \
         return\n\
         b2:\n  \
         propagate\n\
         }\n"
    );
}

#[test]
fn a_value_a_statement_makes_and_does_not_keep_is_released() {
    let text = lowered("1 + 2 + 3\n");
    assert!(text.contains("  %2 = int.add %0, %1\n  %3 = const.int 3\n  %4 = int.add %2, %3\n  release %2\n  release %4\n"), "{text}");
    assert_eq!(
        lowered(""),
        "function @__main__() -> None {\nb0:\n  return\n}\n"
    );
}

#[test]
fn a_module_variable_is_a_global_stored_read_and_cleared_last_bound_first() {
    assert_eq!(
        lowered("total = 1 + 2\ncount = total\nnothing = print()\nprint(count, nothing)\n"),
        "global @total: Int\n\
         global @count: Int\n\
         \n\
         function @__main__() -> None {\n\
         b0:\n  \
         %0 = const.int 1\n  \
         %1 = const.int 2\n  \
         %2 = int.add %0, %1\n  \
         global.store @total, %2\n  \
         %3 = global.load @total\n  \
         retain %3\n  \
         global.store @count, %3\n  \
         %4 = const.str \"\\n\"\n  \
         call.runtime @typy_write_stdout(%4)\n  \
         %5 = global.load @count\n  \
         str.from_int %5 line 4, ok b1(), error b2()\nb1(%6: Str):\n  \
         call.runtime @typy_write_stdout(%6)\n  \
         release %6\n  \
         %7 = const.str \" \"\n  \
         call.runtime @typy_write_stdout(%7)\n  \
         %8 = const.str \"None\"\n  \
         call.runtime @typy_write_stdout(%8)\n  \
         %9 = const.str \"\\n\"\n  \
         call.runtime @typy_write_stdout(%9)\n  \
         global.clear @count\n  \
         global.clear @total\n  \
         return\n\
         b2:\n  \
         global.clear @count\n  \
         global.clear @total\n  \
         propagate\n\
         }\n"
    );
}

#[test]
fn a_value_bound_to_several_targets_gives_each_a_reference_and_the_last_its_own() {
    let text = lowered("a = b = 1 + 2\nc = d = 5\n");
    assert!(
        text.contains(
            "  %2 = int.add %0, %1\n  \
             retain %2\n  \
             global.store @a, %2\n  \
             global.store @b, %2\n  \
             %3 = const.int 5\n  \
             retain %3\n  \
             global.store @c, %3\n  \
             retain %3\n  \
             global.store @d, %3\n"
        ),
        "{text}"
    );
}

#[test]
fn a_function_takes_its_parameters_and_returns_a_result_its_caller_owns_or_raises() {
    assert_eq!(
        lowered(
            "def add(left: int, right: int) -> int:\n    return left + right\nprint(add(1, 2))\n"
        ),
        "function @add(%0: Int, %1: Int) -> Int {\n\
         b0:\n  \
         %2 = int.add %0, %1\n  \
         return %2\n\
         }\n\
         \n\
         function @__main__() -> None {\n\
         b0:\n  \
         %0 = const.int 1\n  \
         %1 = const.int 2\n  \
         call @add(%0, %1) line 3, ok b1(), error b2()\n\
         b1(%2: Int):\n  \
         str.from_int %2 line 3, ok b3(), error b4()\n\
         b2:\n  \
         propagate\n\
         b3(%3: Str):\n  \
         release %2\n  \
         call.runtime @typy_write_stdout(%3)\n  \
         release %3\n  \
         %4 = const.str \"\\n\"\n  \
         call.runtime @typy_write_stdout(%4)\n  \
         return\n\
         b4:\n  \
         release %2\n  \
         propagate\n\
         }\n"
    );
}

#[test]
fn each_local_owns_its_value_and_the_function_releases_them_when_it_returns() {
    let text = lowered(
        "def keep(value: int) -> int:\n    \
         first = value\n    \
         second = first\n    \
         first = 1\n    \
         return second\n\
         print(keep(2))\n",
    );
    assert!(
        text.starts_with(
            "function @keep(%0: Int) -> Int {\n\
             b0:\n  \
             retain %0\n  \
             retain %0\n  \
             %1 = const.int 1\n  \
             retain %1\n  \
             release %0\n  \
             retain %0\n  \
             release %1\n  \
             release %0\n  \
             return %0\n\
             }\n"
        ),
        "{text}"
    );
}

#[test]
fn a_function_of_none_ends_at_its_return_or_its_end_and_skips_what_follows() {
    let text = lowered(
        "def show(value: None, count: int) -> None:\n    \
         total = count\n    \
         print(value)\n    \
         return print()\n    \
         print(total)\n\
         def quiet() -> None:\n    \
         total = 1\n\
         show(print(), 3)\n\
         quiet()\n",
    );
    assert!(
        text.contains("function @show(%0: Int) -> None {\n"),
        "{text}"
    );
    assert!(!text.contains("str.from_int"), "{text}");
    assert!(
        text.contains(
            "function @quiet() -> None {\n\
             b0:\n  \
             %0 = const.int 1\n  \
             retain %0\n  \
             release %0\n  \
             return\n\
             }\n"
        ),
        "{text}"
    );
    assert!(text.contains("  call @show(%"), "{text}");
}

#[test]
fn a_function_reads_a_module_variable_it_borrows() {
    let text = lowered("base = 5\ndef get() -> int:\n    return base\nprint(get())\n");
    assert!(
        text.contains(
            "function @get() -> Int {\n\
             b0:\n  \
             %0 = global.load @base\n  \
             retain %0\n  \
             return %0\n\
             }\n"
        ),
        "{text}"
    );
}

#[test]
fn a_bool_is_a_constant_written_as_true_or_false_and_none_holds_nothing() {
    assert_eq!(
        lowered("flag = True\nprint(flag, False, None)\n"),
        "global @flag: Bool\n\
         \n\
         function @__main__() -> None {\n\
         b0:\n  \
         %0 = const.bool True\n  \
         global.store @flag, %0\n  \
         %1 = global.load @flag\n  \
         %2 = const.bool False\n  \
         %3 = str.from_bool %1\n  \
         call.runtime @typy_write_stdout(%3)\n  \
         %4 = const.str \" \"\n  \
         call.runtime @typy_write_stdout(%4)\n  \
         %5 = str.from_bool %2\n  \
         call.runtime @typy_write_stdout(%5)\n  \
         %6 = const.str \" \"\n  \
         call.runtime @typy_write_stdout(%6)\n  \
         %7 = const.str \"None\"\n  \
         call.runtime @typy_write_stdout(%7)\n  \
         %8 = const.str \"\\n\"\n  \
         call.runtime @typy_write_stdout(%8)\n  \
         global.clear @flag\n  \
         return\n\
         }\n"
    );
}

#[test]
fn print_writes_a_str_by_a_write_that_may_raise_and_releases_what_it_holds() {
    let text =
        lowered("def name() -> str:\n    return 'a much longer name'\nprint('caf\\xe9', name())\n");
    for part in [
        "  %0 = const.str \"caf\u{e9}\"\n",
        "b1(%1: Str):\n  str.write %0 line 3, ok b3(), error b4()\n",
        "b4:\n  release %1\n  propagate\n",
        "  str.write %1 line 3, ok b5(), error b6()\n",
        "b5:\n  release %1\n",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
}

#[test]
fn print_writes_a_separator_and_an_end_given_as_str_and_releases_them_at_its_end() {
    let text = lowered(
        "def end() -> str:\n    return 'the end of the line'\nprint(1, 2, sep='-', end=end())\n",
    );
    for part in [
        "  %2 = const.str \"-\"\n",
        "  str.from_int %0 line 3, ok b3(), error b4()\n",
        "  str.write %2 line 3, ok b5(), error b6()\n",
        "b4:\n  release %3\n  propagate\n",
        "  str.write %3 line 3, ok b9(), error b10()\n",
        "b9:\n  release %3\n  return\n",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
}

#[test]
fn str_values_join_and_compare_and_equal_another_class_never() {
    let text = lowered(
        "def name() -> str:\n    return 'b'\n\
         word = 'a' + name()\n\
         print(word < 'c', word == name(), 1 == word, word != None, 'a' <= word <= 'z')\n",
    );
    for part in [
        "  %0 = const.str \"a\"\n  call @name() line 3, ok b1(), error b2()\n\
         b1(%1: Str):\n  %2 = str.concat %0, %1\n  release %1\n",
        "  %5 = str.lt %3, %4\n",
        "  %8 = str.eq %6, %7\n  release %7\n",
        "  %9 = const.int 1\n  %10 = global.load @word\n  %11 = const.bool False\n",
        "  %12 = global.load @word\n  %13 = const.bool True\n",
        "  %17 = str.le %15, %16\n",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
}

#[test]
fn len_and_the_truth_of_a_str_count_its_code_points() {
    let text = lowered("word = 'caf\\xe9'\nif word:\n    print(len(word))\n");
    for part in [
        "  %1 = global.load @word\n  %2 = str.len %1\n  %3 = int.truth %2\n",
        "  %4 = global.load @word\n  %5 = str.len %4\n  str.from_int %5 line 3, ok b3(), error b4()\n",
    ] {
        assert!(text.contains(part), "{part}{text}");
    }
}

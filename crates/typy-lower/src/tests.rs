//! The TyIR of each program the checker accepts, as text, and that the verifier accepts
//! it.

use typy_check::{Builtins, check_module};
use typy_lexer::Source;
use typy_parser::{ParseOptions, parse_module};
use typy_resolve::resolve_module;

/// Returns the TyIR text of `text`, which the checker accepts, checking the verifier
/// accepts it.
fn lowered(text: &str) -> String {
    let source = Source::new(text).expect("a source");
    let parsed = parse_module(&source, ParseOptions::default()).expect("valid Python");
    let builtins = Builtins::load().expect("the shipped stub");
    let table = resolve_module(parsed.module(), &source).expect("names CPython resolves");
    let typed = check_module(parsed.module(), &table, &builtins).expect("a program TyPy accepts");
    let module = crate::lower(&typed);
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
         %3 = str.from_int %2\n  \
         release %2\n  \
         call.runtime @typy_write_stdout(%3)\n  \
         release %3\n  \
         %4 = const.str \"\\n\"\n  \
         call.runtime @typy_write_stdout(%4)\n  \
         return\n\
         }\n"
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
         %3 = str.from_int %0\n  \
         call.runtime @typy_write_stdout(%3)\n  \
         release %3\n  \
         %4 = const.str \" \"\n  \
         call.runtime @typy_write_stdout(%4)\n  \
         %5 = const.str \"None\"\n  \
         call.runtime @typy_write_stdout(%5)\n  \
         %6 = const.str \"\\n\"\n  \
         call.runtime @typy_write_stdout(%6)\n  \
         return\n\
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
         %6 = str.from_int %5\n  \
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

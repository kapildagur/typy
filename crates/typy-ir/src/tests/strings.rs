//! `str` values: constants, the operations that cannot raise, and those that may.

use super::raising;
use crate::builder::FunctionBuilder;
use crate::instructions::{Successor, Terminator};
use crate::module::Module;
use crate::operations::{Comparison, RaisingOperation};
use crate::types::Ty;
use crate::verify::verify;

#[test]
fn a_str_constant_with_a_lone_surrogate_is_written_with_it_escaped() {
    let typy_lexer::StringValue::Text(text) =
        typy_lexer::decode_string(r#""a\ud800""#, 0).value().clone()
    else {
        panic!("a str literal")
    };
    let mut builder = FunctionBuilder::new("f", Ty::Str);
    let value = builder.const_str(text);
    let mut module = Module::new();
    module.add_function(builder.finish(Terminator::Return(Some(value))));
    assert!(
        module.text().contains("  %0 = const.str \"a\\u{d800}\"\n"),
        "{}",
        module.text()
    );
}

#[test]
fn str_values_join_and_compare_and_take_only_str_operands() {
    let mut builder = FunctionBuilder::new("f", Ty::Bool);
    let left = builder.const_str("ab");
    let right = builder.const_str("c");
    let joined = builder.str_concat(left, right);
    let less = builder.str_compare(Comparison::Lt, joined, right);
    let number = builder.const_int(1.into());
    builder.str_concat(number, right);
    builder.str_compare(Comparison::Eq, left, number);
    builder.str_len(joined);
    builder.str_len(number);
    builder.str_repr(joined);
    builder.str_repr(number);
    let mut module = Module::new();
    module.add_function(builder.finish(Terminator::Return(Some(less))));
    assert!(
        module.text().contains(
            "  %2 = str.concat %0, %1\n  %3 = str.lt %2, %1\n  %4 = const.int 1\n  \
             %5 = str.concat %4, %1\n  %6 = str.eq %0, %4\n  %7 = str.len %2\n  \
             %8 = str.len %4\n  %9 = str.repr %2\n"
        ),
        "{}",
        module.text()
    );
    assert_eq!(
        verify(&module),
        [
            "function @f, block b0, instruction 5: str.concat takes Str for %4, and %4 is Int",
            "function @f, block b0, instruction 6: str.eq takes Str for %4, and %4 is Int",
            "function @f, block b0, instruction 8: str.len takes Str for %4, and %4 is Int",
            "function @f, block b0, instruction 10: str.repr takes Str for %4, and %4 is Int",
        ]
    );
}

#[test]
fn str_operations_of_a_str_and_an_int_give_their_ok_block_their_result() {
    for (operation, name, result) in [
        (RaisingOperation::StrRepeat, "str.repeat", Ty::Str),
        (RaisingOperation::StrGetitem, "str.getitem", Ty::Str),
        (RaisingOperation::StrToInt, "str.to_int", Ty::Int),
    ] {
        let mut builder = FunctionBuilder::new("f", result.clone());
        let text = builder.const_str("ab");
        let count = builder.const_int(3.into());
        let (done, results) = builder.add_block(std::slice::from_ref(&result));
        let (raised, _) = builder.add_block(&[]);
        builder.terminate(raising(operation, (text, count), done, raised));
        builder.switch_to(raised);
        builder.terminate(Terminator::Propagate);
        builder.switch_to(done);
        let mut module = Module::new();
        module.add_function(builder.finish(Terminator::Return(Some(results[0]))));
        assert_eq!(verify(&module), Vec::<String>::new());
        assert!(
            module.text().contains(&format!(
                "  {name} %0, %1 line 2, ok b1(), error b2()\nb1(%2: {result:?}):\n"
            )),
            "{}",
            module.text()
        );
    }
}

#[test]
fn ord_chr_and_write_take_one_operand_and_write_gives_its_ok_block_nothing() {
    let mut builder = FunctionBuilder::new("f", Ty::None);
    let text = builder.const_str("a");
    let (counted, code) = builder.add_block(&[Ty::Int]);
    let (raised, _) = builder.add_block(&[]);
    let one = |operation, operand, ok| Terminator::Raising {
        operation,
        operands: vec![operand],
        line: 1,
        ok: Successor::new(ok, Vec::new()),
        error: Successor::new(raised, Vec::new()),
    };
    builder.terminate(one(RaisingOperation::StrOrd, text, counted));
    builder.switch_to(counted);
    let (named, character) = builder.add_block(&[Ty::Str]);
    builder.terminate(one(RaisingOperation::StrChr, code[0], named));
    builder.switch_to(named);
    let (written, _) = builder.add_block(&[]);
    builder.terminate(one(RaisingOperation::StrWrite, character[0], written));
    builder.switch_to(raised);
    builder.terminate(Terminator::Propagate);
    builder.switch_to(written);
    let mut module = Module::new();
    module.add_function(builder.finish(Terminator::Return(None)));
    assert_eq!(verify(&module), Vec::<String>::new());
    for part in [
        "  str.ord %0 line 1, ok b1(), error b2()\nb1(%1: Int):\n",
        "  str.chr %1 line 1, ok b3(), error b2()\n",
        "  str.write %2 line 1, ok b4(), error b2()\n",
    ] {
        assert!(module.text().contains(part), "{part}{}", module.text());
    }
}

#[test]
fn str_from_int_takes_an_int_and_gives_its_ok_block_a_str() {
    let mut builder = FunctionBuilder::new("f", Ty::Str);
    let number = builder.const_int(7.into());
    let (written, text) = builder.add_block(&[Ty::Str]);
    let (raised, _) = builder.add_block(&[]);
    builder.terminate(Terminator::Raising {
        operation: RaisingOperation::StrFromInt,
        operands: vec![number],
        line: 3,
        ok: Successor::new(written, Vec::new()),
        error: Successor::new(raised, Vec::new()),
    });
    builder.switch_to(raised);
    builder.terminate(Terminator::Propagate);
    builder.switch_to(written);
    let mut module = Module::new();
    module.add_function(builder.finish(Terminator::Return(Some(text[0]))));
    assert_eq!(verify(&module), Vec::<String>::new());
    assert!(
        module
            .text()
            .contains("  str.from_int %0 line 3, ok b1(), error b2()\nb1(%1: Str):\n"),
        "{}",
        module.text()
    );
}

#[test]
#[allow(
    deprecated,
    reason = "the deprecated instruction keeps working until 0.6"
)]
fn the_deprecated_str_from_int_instruction_keeps_its_text_and_takes_only_an_int() {
    let mut builder = FunctionBuilder::new("f", Ty::None);
    let number = builder.const_int(1.into());
    let text = builder.str_from_int(number);
    builder.str_from_int(text);
    let mut module = Module::new();
    module.add_function(builder.finish(Terminator::Return(None)));
    assert!(module.text().contains("  %1 = str.from_int %0\n"));
    assert_eq!(
        verify(&module),
        ["function @f, block b0, instruction 2: str.from_int takes Int for %1, and %1 is Str"]
    );
}

#[test]
fn str_to_float_takes_a_str_and_gives_a_float() {
    let operation = RaisingOperation::StrToFloat;
    assert_eq!(operation.name(), "str.to_float");
    assert_eq!(operation.operands(), [Ty::Str]);
    assert_eq!(operation.result(), Ty::Float);
}

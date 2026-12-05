use inkwell::context::Context;
use typy_ir::{FunctionBuilder, Ty};

use super::ownership;
use crate::generator::Generator;
use crate::options::Mode;
use crate::target;

#[test]
fn release_of_a_value_of_no_storage_generates_nothing() {
    let context = Context::create();
    let machine = target::machine(Mode::Debug);
    let mut generator = Generator::new(&context, &machine, Mode::Debug);
    let ty = generator.types.void.fn_type(&[], false);
    let function = generator.add_function("f", ty, None);
    generator.start(function);
    let value = FunctionBuilder::new("f", Ty::None).const_int(0_u64.into());
    generator.define(value, generator.types.word.const_zero().into());
    for change in [ownership::Change::Retain, ownership::Change::Release] {
        let llvm = generator.value(value);
        ownership::counted(&generator, llvm, &Ty::None, change);
    }
    let entry = function.get_first_basic_block().expect("an entry");
    assert_eq!(function.count_basic_blocks(), 1);
    assert!(entry.get_first_instruction().is_none());
}

//! The code of each operation on `bool` values.

use typy_ir::{FunctionBuilder, Terminator, Ty};

use super::{definition, ir, module};
use crate::Mode;

#[test]
fn not_is_the_bit_s_xor_with_true() {
    let mut function = FunctionBuilder::new("not", Ty::Bool);
    let flag = function.parameter(Ty::Bool);
    let turned = function.bool_not(flag);
    let functions = module(vec![function.finish(Terminator::Return(Some(turned)))]);
    let ir = ir(&functions, Mode::Debug);
    let body = definition(&ir, "typy.not");
    assert!(
        body.contains("  %1 = xor i1 %0, true\n  ret i1 %1\n"),
        "{body}"
    );
}

//! `main`, which C's start-up calls: it starts the runtime, runs the module, and returns
//! the status the runtime finishes with (the back end's design, section 4.3).

use inkwell::values::FunctionValue;

use crate::generator::{BUILT, Generator};
use crate::runtime::{FINISH, START};

/// Generates `main`, which runs `program`, the module's `typy.__main__`.
pub(crate) fn define(generator: &mut Generator<'_>, program: FunctionValue<'_>) {
    let ty = generator.types.half.fn_type(&[], false);
    let main = generator.add_function("main", ty, None);
    generator.start(main);
    generator.call(&START, &[]);
    generator.builder.build_call(program, &[], "").expect(BUILT);
    let status = generator
        .call(&FINISH, &[])
        .expect("typy_finish returns a status");
    generator.builder.build_return(Some(&status)).expect(BUILT);
}

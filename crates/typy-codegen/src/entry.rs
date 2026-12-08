//! `main`, which C's start-up calls: it starts the runtime, runs the module, reports the
//! exception the module raised, if it raised one, and returns the status the runtime
//! finishes with (the back end's design, section 4.3).

use inkwell::values::FunctionValue;

use crate::generator::{BUILT, Generator};
use crate::runtime::{FINISH, REPORT_UNCAUGHT, START};

/// Generates `main`, which runs `program`, the module's `typy.__main__`.
pub(crate) fn define(generator: &mut Generator<'_>, program: FunctionValue<'_>) {
    let ty = generator.types.half.fn_type(&[], false);
    let main = generator.add_function("main", ty, None);
    generator.start(main);
    generator.call(&START, &[]);
    let raised = generator
        .builder
        .build_call(program, &[], "")
        .expect(BUILT)
        .try_as_basic_value()
        .expect_basic("__main__ returns whether it raised")
        .into_int_value();
    let report = generator.block("report");
    let finish = generator.block("finish");
    generator
        .builder
        .build_conditional_branch(raised, report, finish)
        .expect(BUILT);
    generator.builder.position_at_end(report);
    generator.call(&REPORT_UNCAUGHT, &[]);
    generator
        .builder
        .build_unconditional_branch(finish)
        .expect(BUILT);
    generator.builder.position_at_end(finish);
    let status = generator
        .call(&FINISH, &[])
        .expect("typy_finish returns a status");
    generator.builder.build_return(Some(&status)).expect(BUILT);
}

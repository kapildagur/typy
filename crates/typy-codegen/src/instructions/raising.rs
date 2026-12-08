//! The terminators that end a function or may raise (ADR-0041): `return` and
//! `propagate`, which give the caller the function's result with a bit that tells whether
//! it raised, and `call`, which tests that bit of the function it calls and, when it is
//! set, adds the call's place to the traceback before it goes to its error block
//! (EXC-24).

use inkwell::values::{BasicMetadataValueEnum, BasicValueEnum, PointerValue};
use typy_ir::{Function, Successor, Value};

use crate::generator::{BUILT, Generator};
use crate::instructions::flow::Flow;
use crate::runtime;

/// The parts of a `call` terminator.
pub(super) struct Call<'ir> {
    pub(super) function: &'ir str,
    pub(super) arguments: &'ir [Value],
    pub(super) line: u32,
    pub(super) ok: &'ir Successor,
    pub(super) error: &'ir Successor,
}

/// Generates the end of `function`, which returns its result `value`, none for a
/// function that returns `None` or one that raised, with the bit `raised`.
pub(super) fn finish<'ctx>(
    generator: &Generator<'ctx>,
    function: &Function,
    value: Option<BasicValueEnum<'ctx>>,
    raised: bool,
) {
    let types = &generator.types;
    let builder = &generator.builder;
    let bit = types.bit.const_int(raised.into(), false);
    let outcome: BasicValueEnum<'ctx> = match types.value(function.returns()) {
        None => bit.into(),
        Some(ty) => {
            // A function that raised gives no result, so its caller never reads one.
            let value = value.unwrap_or_else(|| ty.const_zero());
            let aggregate = types.outcome(function.returns()).into_struct_type();
            let with_value = builder
                .build_insert_value(aggregate.get_poison(), value, 0, "")
                .expect(BUILT);
            builder
                .build_insert_value(with_value, bit, 1, "")
                .expect(BUILT)
                .into_struct_value()
                .into()
        }
    };
    builder.build_return(Some(&outcome)).expect(BUILT);
}

/// Generates `call`, a terminator of `caller`: the call, then a branch on the bit it
/// returns, to the `ok` block with its result, or to a block that adds the call's site
/// to the traceback and goes on to the `error` block.
pub(super) fn call<'ctx>(
    generator: &mut Generator<'ctx>,
    flow: &Flow<'ctx>,
    caller: &Function,
    call: &Call<'_>,
) {
    let function = generator
        .module
        .get_function(&format!("typy.{}", call.function))
        .expect("TyIR's verifier checks the module has the function");
    let arguments: Vec<BasicMetadataValueEnum<'ctx>> = call
        .arguments
        .iter()
        .map(|&argument| generator.value(argument).into())
        .collect();
    let builder = &generator.builder;
    let outcome = builder
        .build_call(function, &arguments, "")
        .expect(BUILT)
        .try_as_basic_value()
        .expect_basic("a function of the program returns whether it raised");
    let (raised, given) = match outcome {
        BasicValueEnum::StructValue(aggregate) => {
            let result = builder.build_extract_value(aggregate, 0, "").expect(BUILT);
            let raised = builder.build_extract_value(aggregate, 1, "").expect(BUILT);
            (raised.into_int_value(), vec![result])
        }
        bit => (bit.into_int_value(), Vec::new()),
    };
    let returned = flow.enter_given(generator, call.ok, &given);
    let raising = generator.block("raised");
    generator
        .builder
        .build_conditional_branch(raised, raising, returned)
        .expect(BUILT);
    generator.builder.position_at_end(raising);
    let site = site(generator, caller, call.line);
    let add = runtime::traceback_add(&generator.module, &generator.types);
    generator
        .builder
        .build_call(add, &[site.into()], "")
        .expect(BUILT);
    let error = flow.enter(generator, call.error);
    generator
        .builder
        .build_unconditional_branch(error)
        .expect(BUILT);
}

/// Returns the address of the `Site` of a frame of `function` at `line`, a constant of
/// the program: the module's source, the function's name, `<module>` for `__main__`, as
/// CPython names the module's code, and the line.
fn site<'ctx>(
    generator: &mut Generator<'ctx>,
    function: &Function,
    line: u32,
) -> PointerValue<'ctx> {
    let name = match function.name() {
        "__main__" => "<module>",
        name => name,
    };
    let source = generator.source.clone();
    let (path, path_length) = generator.text(source.as_bytes());
    let (name, name_length) = generator.text(name.as_bytes());
    let types = &generator.types;
    let fields = [
        path.into(),
        types.word.const_int(path_length, false).into(),
        name.into(),
        types.word.const_int(name_length, false).into(),
        types.half.const_int(line.into(), false).into(),
    ];
    let site = types.site.const_named_struct(&fields);
    generator.constant("site", site.into())
}

//! The terminators that end a function or may raise (ADR-0041): `return` and
//! `propagate`, which give the caller the function's result with a bit that tells whether
//! it raised; `call`, which tests that bit of the function it calls; and the `int`
//! operations that may raise, which call the runtime. When the bit is set, the frame adds
//! the site to the traceback before it goes to its error block (EXC-24).

use inkwell::values::{BasicMetadataValueEnum, BasicValueEnum, IntValue, PointerValue};
use typy_ir::{Function, IntRaisingOperation, Successor, Value};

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

/// Where a terminator that may raise goes: the line of its site, the block it gives its
/// result to, and the one it goes to when it raised.
pub(super) struct Ends<'ir> {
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
    let ends = Ends {
        line: call.line,
        ok: call.ok,
        error: call.error,
    };
    branch(generator, flow, caller, raised, &given, &ends);
}

/// Generates `int.OPERATION left, right`, a terminator of `caller` that may raise: a call
/// of the runtime's function, which writes the result to a slot of the frame and returns
/// whether it raised, then the branch on it.
pub(super) fn int<'ctx>(
    generator: &mut Generator<'ctx>,
    flow: &Flow<'ctx>,
    caller: &Function,
    (operation, left, right): (IntRaisingOperation, Value, Value),
    ends: &Ends<'_>,
) {
    let word = generator.types.word;
    let slot = generator.slot(word.into());
    let function = runtime::int_raising(&generator.module, &generator.types, operation);
    let arguments = [
        generator.value(left).into(),
        generator.value(right).into(),
        slot.into(),
    ];
    let builder = &generator.builder;
    let raised = builder
        .build_call(function, &arguments, "")
        .expect(BUILT)
        .try_as_basic_value()
        .expect_basic("the runtime returns whether it raised")
        .into_int_value();
    let result = builder.build_load(word, slot, "").expect(BUILT);
    branch(generator, flow, caller, raised, &[result], ends);
}

/// Generates `raise`, a terminator of `caller`: the runtime's `typy_raise` of the class's
/// name and the message, each a constant of the program, then the site at `line` added
/// to the traceback, and a jump to the `error` block.
pub(super) fn raise<'ctx>(
    generator: &mut Generator<'ctx>,
    flow: &Flow<'ctx>,
    caller: &Function,
    (class, message): (&str, &str),
    (line, error): (u32, &Successor),
) {
    let (class, class_length) = generator.text(class.as_bytes());
    let (message, message_length) = generator.text(message.as_bytes());
    let word = generator.types.word;
    let arguments = [
        class.into(),
        word.const_int(class_length, false).into(),
        message.into(),
        word.const_int(message_length, false).into(),
    ];
    let function = runtime::raise(&generator.module, &generator.types);
    generator
        .builder
        .build_call(function, &arguments, "")
        .expect(BUILT);
    traced(generator, flow, caller, line, error);
}

/// Ends the block being generated, of `caller`, with a branch on `raised`: to the `ok`
/// block, which takes `given` first, or, when it is set, to a block that adds the site
/// at `line` to the traceback and goes on to the `error` block.
fn branch<'ctx>(
    generator: &mut Generator<'ctx>,
    flow: &Flow<'ctx>,
    caller: &Function,
    raised: IntValue<'ctx>,
    given: &[BasicValueEnum<'ctx>],
    ends: &Ends<'_>,
) {
    let returned = flow.enter_given(generator, ends.ok, given);
    let raising = generator.block("raised");
    generator
        .builder
        .build_conditional_branch(raised, raising, returned)
        .expect(BUILT);
    generator.builder.position_at_end(raising);
    traced(generator, flow, caller, ends.line, ends.error);
}

/// Ends the block being generated, of `caller`, where an exception is raised: the site
/// at `line` added to the traceback, then a jump to the `error` block.
fn traced<'ctx>(
    generator: &mut Generator<'ctx>,
    flow: &Flow<'ctx>,
    caller: &Function,
    line: u32,
    error: &Successor,
) {
    let site = site(generator, caller, line);
    let add = runtime::traceback_add(&generator.module, &generator.types);
    generator
        .builder
        .build_call(add, &[site.into()], "")
        .expect(BUILT);
    let error = flow.enter(generator, error);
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

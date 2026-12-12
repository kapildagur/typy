//! The terminators that end a function or may raise (ADR-0041): `return` and
//! `propagate`, which give the caller the function's result with a bit that tells whether
//! it raised; `call`, which tests that bit of the function it calls; and the operations
//! that may raise, which call the runtime, `int.floordiv` and `int.mod` after an inline
//! path for two inline words. When the bit is set, the frame adds the site to the
//! traceback before it goes to its error block (EXC-24).

use inkwell::IntPredicate;
use inkwell::intrinsics::Intrinsic;
use inkwell::module::Linkage;
use inkwell::values::{BasicMetadataValueEnum, BasicValueEnum, IntValue, PointerValue};
use typy_ir::{Function, RaisingOperation, Successor, Value};

use crate::generator::{BUILT, Generator};
use crate::instructions::flow::Flow;
use crate::instructions::{division, floats};
use crate::runtime::{self, RAISE_RECURSION};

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

/// Generates `FAMILY.OPERATION operands`, a terminator of `caller` that may raise: for
/// `int.floordiv` and `int.mod`, the inline path of two inline words first, and for
/// `float.truediv` that of a divisor not zero; then a call
/// of the runtime's function, with each operand, an aggregate as its fields, and the
/// address of a slot of the frame it writes the result to, which returns whether it
/// raised; then the branch on it.
pub(super) fn operation<'ctx>(
    generator: &mut Generator<'ctx>,
    flow: &Flow<'ctx>,
    caller: &Function,
    (operation, operands): (RaisingOperation, &[Value]),
    ends: &Ends<'_>,
) {
    match operation {
        RaisingOperation::IntFloordiv | RaisingOperation::IntMod => {
            let left = generator.value(operands[0]).into_int_value();
            let right = generator.value(operands[1]).into_int_value();
            division::inline_path(generator, flow, operation, (left, right), ends.ok);
        }
        RaisingOperation::IntTruediv => {
            let left = generator.value(operands[0]).into_int_value();
            let right = generator.value(operands[1]).into_int_value();
            floats::inline_int_division(generator, flow, (left, right), ends.ok);
        }
        RaisingOperation::FloatFromInt => {
            let word = generator.value(operands[0]).into_int_value();
            floats::inline_conversion(generator, flow, word, ends.ok);
        }
        RaisingOperation::FloatTruediv => {
            let left = generator.value(operands[0]).into_float_value();
            let right = generator.value(operands[1]).into_float_value();
            floats::inline_division(generator, flow, (left, right), ends.ok);
        }
        _ => {}
    }
    let result_type = generator.types.value(&operation.result());
    let slot = result_type.map(|ty| generator.slot(ty));
    let function = runtime::raising(&generator.module, &generator.types, operation);
    let mut arguments: Vec<BasicMetadataValueEnum<'ctx>> = Vec::new();
    for &operand in operands {
        match generator.value(operand) {
            BasicValueEnum::StructValue(aggregate) => arguments.extend(
                generator
                    .fields(aggregate)
                    .into_iter()
                    .map(BasicMetadataValueEnum::from),
            ),
            value => arguments.push(value.into()),
        }
    }
    arguments.extend(slot.map(BasicMetadataValueEnum::from));
    let builder = &generator.builder;
    let raised = builder
        .build_call(function, &arguments, "")
        .expect(BUILT)
        .try_as_basic_value()
        .expect_basic("the runtime returns whether it raised")
        .into_int_value();
    let result: Vec<BasicValueEnum<'ctx>> = result_type
        .zip(slot)
        .map(|(ty, slot)| builder.build_load(ty, slot, "").expect(BUILT))
        .into_iter()
        .collect();
    branch(generator, flow, caller, raised, &result, ends);
}

/// Generates the guard at the entry of `function`: when its frame starts below the
/// runtime's `typy_stack_limit`, it raises `RecursionError: maximum recursion depth
/// exceeded` and returns with the bit set, before its body runs (FUN-02); the builder is
/// left in the block where the body starts.
pub(crate) fn guard(generator: &mut Generator<'_>, function: &Function) {
    let types = &generator.types;
    let (word, pointer) = (types.word, types.pointer);
    let frame = Intrinsic::find("llvm.frameaddress")
        .and_then(|intrinsic| intrinsic.get_declaration(&generator.module, &[pointer.into()]))
        .expect("LLVM has llvm.frameaddress");
    let limit = generator
        .module
        .get_global("typy_stack_limit")
        .unwrap_or_else(|| {
            let limit = generator.module.add_global(word, None, "typy_stack_limit");
            limit.set_linkage(Linkage::External);
            limit
        });
    let builder = &generator.builder;
    let address = builder
        .build_call(frame, &[types.half.const_zero().into()], "frame")
        .expect(BUILT)
        .try_as_basic_value()
        .expect_basic("llvm.frameaddress returns the frame's address")
        .into_pointer_value();
    let address = builder
        .build_ptr_to_int(address, word, "address")
        .expect(BUILT);
    let limit = builder
        .build_load(word, limit.as_pointer_value(), "limit")
        .expect(BUILT)
        .into_int_value();
    let deep = builder
        .build_int_compare(IntPredicate::ULT, address, limit, "deep")
        .expect(BUILT);
    let overflow = generator.block("overflow");
    let body = generator.block("body");
    generator
        .builder
        .build_conditional_branch(deep, overflow, body)
        .expect(BUILT);
    generator.builder.position_at_end(overflow);
    generator.call(&RAISE_RECURSION, &[]);
    finish(generator, function, None, true);
    generator.builder.position_at_end(body);
}

/// Generates the runtime's `typy_raise` of the class named `class` and `message`, each a
/// constant of the program.
fn raised(generator: &mut Generator<'_>, class: &str, message: &str) {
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
    raised(generator, class, message);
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

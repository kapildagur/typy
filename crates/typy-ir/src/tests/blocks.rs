//! Blocks, their parameters, and the jumps and branches between them.

use crate::builder::FunctionBuilder;
use crate::instructions::{Successor, Terminator};
use crate::module::{Function, Module};
use crate::operations::{Comparison, IntBinaryOperation};
use crate::types::{BlockId, Ty, Value};
use crate::verify::verify;

/// Returns a module of `function` alone.
fn module(function: Function) -> Module {
    let mut module = Module::new();
    module.add_function(function);
    module
}

/// Returns a jump to `block` with `arguments`.
fn jump(block: BlockId, arguments: Vec<Value>) -> Terminator {
    Terminator::Jump(Successor::new(block, arguments))
}

/// Returns a branch on `condition` to `then` or to `otherwise`, neither with arguments.
fn branch(condition: Value, then: BlockId, otherwise: BlockId) -> Terminator {
    Terminator::Branch {
        condition,
        then: Successor::new(then, Vec::new()),
        otherwise: Successor::new(otherwise, Vec::new()),
    }
}

/// Returns `pick`: 1 or 2, as a constant `True` chooses, joined in a block's parameter;
/// the join returns `returned`, given the join's parameter and the 2.
fn pick(returned: fn(Value, Value) -> Value) -> Function {
    let mut builder = FunctionBuilder::new("pick", Ty::Int);
    let flag = builder.const_bool(true);
    let one = builder.const_int(1.into());
    let (then, _) = builder.add_block(&[]);
    let (otherwise, _) = builder.add_block(&[]);
    let (join, joined) = builder.add_block(&[Ty::Int]);
    assert_eq!(builder.current(), Some(BlockId(0)));
    builder.terminate(branch(flag, then, otherwise));
    assert_eq!(builder.current(), None);
    builder.switch_to(then);
    assert_eq!(builder.current(), Some(then));
    builder.terminate(jump(join, vec![one]));
    builder.switch_to(otherwise);
    let two = builder.const_int(2.into());
    builder.terminate(jump(join, vec![two]));
    builder.switch_to(join);
    builder.finish(Terminator::Return(Some(returned(joined[0], two))))
}

#[test]
fn a_value_that_differs_by_path_enters_the_join_as_its_parameter() {
    let module = module(pick(|joined, _| joined));
    assert_eq!(verify(&module), Vec::<String>::new());
    assert_eq!(
        module.text(),
        "function @pick() -> Int {\n\
         b0:\n  \
         %0 = const.bool True\n  \
         %1 = const.int 1\n  \
         branch %0, b1(), b2()\n\
         b1:\n  \
         jump b3(%1)\n\
         b2:\n  \
         %3 = const.int 2\n  \
         jump b3(%3)\n\
         b3(%2: Int):\n  \
         return %2\n\
         }\n"
    );
    let join = &module.functions()[0].blocks()[3];
    assert_eq!(join.parameters(), [Value(2)]);
    let Terminator::Jump(successor) = module.functions()[0].blocks()[1].terminator() else {
        panic!("b1 jumps");
    };
    assert_eq!(
        (successor.block(), successor.arguments()),
        (BlockId(3), &[Value(1)][..])
    );
    assert_eq!(successor.block().index(), 3);
}

#[test]
fn a_value_of_a_block_that_does_not_dominate_the_use_is_used_before_it_is_defined() {
    assert_eq!(
        verify(&module(pick(|_, two| two))),
        ["function @pick, block b3, terminator: %3 is used before it is defined"]
    );
}

#[test]
fn a_loop_uses_its_header_s_parameter_in_its_body_and_after_it() {
    let mut builder = FunctionBuilder::new("count", Ty::Int);
    let zero = builder.const_int(0.into());
    let one = builder.const_int(1.into());
    let ten = builder.const_int(10.into());
    let (header, counter) = builder.add_block(&[Ty::Int]);
    let (body, _) = builder.add_block(&[]);
    let (after, _) = builder.add_block(&[]);
    builder.terminate(jump(header, vec![zero]));
    builder.switch_to(header);
    let more = builder.int_compare(Comparison::Lt, counter[0], ten);
    builder.terminate(branch(more, body, after));
    builder.switch_to(body);
    let next = builder.int_binary(IntBinaryOperation::Add, counter[0], one);
    builder.terminate(jump(header, vec![next]));
    builder.switch_to(after);
    let function = builder.finish(Terminator::Return(Some(counter[0])));
    assert_eq!(verify(&module(function)), Vec::<String>::new());
}

#[test]
fn a_block_no_path_reaches_may_use_any_value() {
    let mut builder = FunctionBuilder::new("f", Ty::Int);
    let (dead, _) = builder.add_block(&[]);
    let (other, _) = builder.add_block(&[]);
    let zero = builder.const_int(0.into());
    builder.terminate(Terminator::Return(Some(zero)));
    builder.switch_to(other);
    let seven = builder.const_int(7.into());
    builder.terminate(Terminator::Return(Some(seven)));
    // `b2` defines the 7, and does not dominate `b1`, which no path reaches.
    builder.switch_to(dead);
    let function = builder.finish(Terminator::Return(Some(seven)));
    assert_eq!(verify(&module(function)), Vec::<String>::new());
}

#[test]
#[should_panic(expected = "an instruction goes into a block no terminator has ended")]
fn a_block_a_terminator_has_ended_takes_no_more_instructions() {
    let mut builder = FunctionBuilder::new("f", Ty::None);
    builder.terminate(Terminator::Return(None));
    builder.switch_to(BlockId(0));
    builder.const_int(1.into());
}

#[test]
fn a_jump_or_a_branch_that_breaks_a_rule_is_reported_with_its_place() {
    let mut builder = FunctionBuilder::new("f", Ty::None);
    let number = builder.const_int(1.into());
    let (takes_int, _) = builder.add_block(&[Ty::Int]);
    let (takes_none, _) = builder.add_block(&[Ty::None]);
    builder.terminate(Terminator::Branch {
        condition: number,
        then: Successor::new(takes_int, Vec::new()),
        otherwise: Successor::new(takes_int, vec![number, number]),
    });
    builder.switch_to(takes_int);
    let flag = builder.const_bool(false);
    builder.terminate(Terminator::Branch {
        condition: flag,
        then: Successor::new(BlockId(9), Vec::new()),
        otherwise: Successor::new(BlockId(0), Vec::new()),
    });
    builder.switch_to(takes_none);
    let function = builder.finish(jump(takes_int, vec![flag]));
    assert_eq!(
        verify(&module(function)),
        [
            "function @f, block b0, terminator: branch takes Bool for %0, and %0 is Int",
            "function @f, block b0, terminator: branch goes to b1 both ways",
            "function @f, block b0, terminator: branch gives b1 0 arguments, and it takes 1",
            "function @f, block b0, terminator: branch gives b1 2 arguments, and it takes 1",
            "function @f, block b1, terminator: branch goes to b9, which the function lacks",
            "function @f, block b1, terminator: branch goes to b0, the entry, which no block \
             goes to",
            "function @f, block b2: parameter %2 is None, which takes no storage",
            "function @f, block b2, terminator: jump takes Int for %3, and %3 is Bool",
        ]
    );
}

#[test]
fn a_function_whose_every_path_returns_is_built_with_no_block_left_open() {
    let mut builder = FunctionBuilder::new("sign", Ty::Bool);
    let number = builder.parameter(Ty::Int);
    let truth = builder.int_truth(number);
    let (yes, _) = builder.add_block(&[]);
    let (no, _) = builder.add_block(&[]);
    builder.terminate(branch(truth, yes, no));
    builder.switch_to(yes);
    builder.terminate(Terminator::Return(Some(truth)));
    builder.switch_to(no);
    let text = builder.const_int(0.into());
    builder.int_truth(text);
    builder.terminate(Terminator::Return(Some(truth)));
    let module = module(builder.build());
    assert!(
        module.text().contains("  %1 = int.truth %0\n"),
        "{}",
        module.text()
    );
    assert_eq!(verify(&module), Vec::<String>::new());
}

#[test]
fn the_truth_of_an_int_takes_an_int() {
    let mut builder = FunctionBuilder::new("f", Ty::Bool);
    let flag = builder.const_bool(true);
    let truth = builder.int_truth(flag);
    let function = builder.finish(Terminator::Return(Some(truth)));
    assert_eq!(
        verify(&module(function)),
        ["function @f, block b0, instruction 1: int.truth takes Int for %0, and %0 is Bool"]
    );
}

#[test]
fn not_turns_a_bool_and_takes_only_a_bool() {
    let mut builder = FunctionBuilder::new("f", Ty::Bool);
    let flag = builder.const_bool(true);
    let turned = builder.bool_not(flag);
    let number = builder.const_int(1.into());
    builder.bool_not(number);
    let module = module(builder.finish(Terminator::Return(Some(turned))));
    assert!(
        module.text().contains("  %1 = bool.not %0\n"),
        "{}",
        module.text()
    );
    assert_eq!(
        verify(&module),
        ["function @f, block b0, instruction 3: bool.not takes Bool for %2, and %2 is Int"]
    );
}

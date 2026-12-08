//! The blocks of a function: a phi for each block parameter, given its value from the
//! LLVM block each jump ends.

use typy_ir::{
    BlockId, FunctionBuilder, IntBinaryOperation, IntComparison, Successor, Terminator, Ty, Value,
};

use super::{definition, ir, module};
use crate::Mode;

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

#[test]
fn a_branch_chooses_a_block_and_the_join_takes_each_path_s_value_in_a_phi() {
    let mut function = FunctionBuilder::new("pick", Ty::Int);
    let flag = function.parameter(Ty::Bool);
    let (then, _) = function.add_block(&[]);
    let (otherwise, _) = function.add_block(&[]);
    let (join, joined) = function.add_block(&[Ty::Int]);
    function.terminate(branch(flag, then, otherwise));
    function.switch_to(then);
    let one = function.const_int(1_u64.into());
    function.terminate(jump(join, vec![one]));
    function.switch_to(otherwise);
    let two = function.const_int(2_u64.into());
    function.terminate(jump(join, vec![two]));
    function.switch_to(join);
    let functions = module(vec![function.finish(Terminator::Return(Some(joined[0])))]);
    let ir = ir(&functions, Mode::Debug);
    let body = definition(&ir, "typy.pick");
    assert!(
        body.contains(
            "entry:\n  \
             br i1 %0, label %b1, label %b2\n\
             \n\
             b1:                                               ; preds = %entry\n  \
             br label %b3\n\
             \n\
             b2:                                               ; preds = %entry\n  \
             br label %b3\n\
             \n\
             b3:                                               ; preds = %b2, %b1\n  \
             %1 = phi i64 [ 2, %b1 ], [ 4, %b2 ]\n  \
             %2 = insertvalue { i64, i1 } poison, i64 %1, 0\n  \
             %3 = insertvalue { i64, i1 } %2, i1 false, 1\n  \
             ret { i64, i1 } %3\n"
        ),
        "{body}"
    );
}

#[test]
fn a_loop_s_phi_takes_its_value_from_the_block_an_int_operation_ends_in() {
    let mut function = FunctionBuilder::new("count", Ty::Int);
    let limit = function.parameter(Ty::Int);
    let zero = function.const_int(0_u64.into());
    let (header, counter) = function.add_block(&[Ty::Int]);
    let (body, _) = function.add_block(&[]);
    let (after, _) = function.add_block(&[]);
    function.terminate(jump(header, vec![zero]));
    function.switch_to(header);
    let more = function.int_compare(IntComparison::Lt, counter[0], limit);
    function.terminate(branch(more, body, after));
    function.switch_to(body);
    let one = function.const_int(1_u64.into());
    let next = function.int_binary(IntBinaryOperation::Add, counter[0], one);
    function.terminate(jump(header, vec![next]));
    function.switch_to(after);
    let functions = module(vec![function.finish(Terminator::Return(Some(counter[0])))]);
    let ir = ir(&functions, Mode::Debug);
    let body = definition(&ir, "typy.count");
    for line in [
        "b1:                                               ; preds = %int.add.done, %entry\n",
        "%1 = phi i64 [ 0, %entry ], [ %18, %int.add.done ]\n",
        "br i1 %13, label %b2, label %b3\n",
    ] {
        assert!(body.contains(line), "{line}{body}");
    }
}

#[test]
fn a_str_parameter_of_a_block_is_a_phi_of_its_two_words() {
    let mut function = FunctionBuilder::new("choose", Ty::Str);
    let flag = function.parameter(Ty::Bool);
    let (then, _) = function.add_block(&[]);
    let (join, joined) = function.add_block(&[Ty::Str]);
    let yes = function.const_str("yes");
    function.terminate(Terminator::Branch {
        condition: flag,
        then: Successor::new(then, Vec::new()),
        otherwise: Successor::new(join, vec![yes]),
    });
    function.switch_to(then);
    let no = function.const_str("no");
    function.terminate(jump(join, vec![no]));
    function.switch_to(join);
    let functions = module(vec![function.finish(Terminator::Return(Some(joined[0])))]);
    let ir = ir(&functions, Mode::Debug);
    let body = definition(&ir, "typy.choose");
    assert!(body.contains("= phi { i64, i64 } ["), "{body}");
}

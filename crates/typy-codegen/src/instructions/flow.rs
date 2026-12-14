//! The blocks of a function: an LLVM block for each TyIR block, a phi for each of its
//! parameters, and the terminators that go from one to another. A jump gives each phi
//! of its target the value of its argument, from the LLVM block the jump ends, which an
//! `int` operation's paths may have made after the TyIR block's own.

use inkwell::basic_block::BasicBlock;
use inkwell::values::{BasicValueEnum, PhiValue};
use typy_ir::{Function, Successor, Terminator};

use crate::generator::{BUILT, Generator};
use crate::instructions::raising;

/// The LLVM blocks of a function and the phis of their parameters, by the index of the
/// TyIR block.
pub(crate) struct Flow<'ctx> {
    blocks: Vec<BasicBlock<'ctx>>,
    phis: Vec<Vec<PhiValue<'ctx>>>,
}

impl<'ctx> Flow<'ctx> {
    /// Returns the blocks of `function`, whose entry is the block being generated: a new
    /// LLVM block for each other, and a phi for each parameter, which is the parameter's
    /// value.
    pub(crate) fn new(generator: &mut Generator<'ctx>, function: &Function) -> Self {
        let entry = generator.builder.get_insert_block().expect(BUILT);
        let blocks: Vec<BasicBlock<'ctx>> = (0..function.blocks().len())
            .map(|index| match index {
                0 => entry,
                _ => generator.block(&format!("b{index}")),
            })
            .collect();
        let mut phis = Vec::new();
        for (block, &llvm) in function.blocks().iter().zip(&blocks) {
            generator.builder.position_at_end(llvm);
            let mut parameters = Vec::new();
            for &parameter in block.parameters() {
                let ty = generator
                    .types
                    .value(function.ty(parameter))
                    .expect("the verifier gives each block parameter a type that takes storage");
                let phi = generator.builder.build_phi(ty, "").expect(BUILT);
                generator.define(parameter, phi.as_basic_value());
                parameters.push(phi);
            }
            phis.push(parameters);
        }
        generator.builder.position_at_end(entry);
        Self { blocks, phis }
    }

    /// Returns the LLVM block of the TyIR block of `index`.
    pub(crate) fn block(&self, index: usize) -> BasicBlock<'ctx> {
        self.blocks[index]
    }

    /// Returns the LLVM block of `successor`, once each of its phis takes the value of
    /// the argument from the block being generated.
    pub(super) fn enter(
        &self,
        generator: &Generator<'ctx>,
        successor: &Successor,
    ) -> BasicBlock<'ctx> {
        self.enter_given(generator, successor, &[])
    }

    /// Returns the LLVM block of `successor`, once its first phis take the values
    /// `given`, which a call gives, and each other the value of its argument, all from
    /// the block being generated.
    pub(super) fn enter_given(
        &self,
        generator: &Generator<'ctx>,
        successor: &Successor,
        given: &[BasicValueEnum<'ctx>],
    ) -> BasicBlock<'ctx> {
        let from = generator.builder.get_insert_block().expect(BUILT);
        let target = successor.block().index();
        let arguments = successor
            .arguments()
            .iter()
            .map(|&argument| generator.value(argument));
        let values: Vec<BasicValueEnum<'ctx>> = given.iter().copied().chain(arguments).collect();
        for (phi, value) in self.phis[target].iter().zip(&values) {
            phi.add_incoming(&[(value, from)]);
        }
        self.blocks[target]
    }
}

/// Generates `terminator`, which ends a block of `flow`, of `function`.
pub(crate) fn terminator<'ctx>(
    generator: &mut Generator<'ctx>,
    flow: &Flow<'ctx>,
    function: &Function,
    terminator: &Terminator,
) {
    match terminator {
        Terminator::Return(value) => {
            let value = value.map(|value| generator.value(value));
            raising::finish(generator, function, value, false);
        }
        Terminator::Propagate => raising::finish(generator, function, None, true),
        Terminator::Raise {
            class,
            message,
            line,
            error,
        } => raising::raise(generator, flow, function, (class, message), (*line, error)),
        Terminator::Raising {
            operation,
            operands,
            line,
            ok,
            error,
        } => {
            let ends = raising::Ends {
                line: *line,
                ok,
                error,
            };
            raising::operation(generator, flow, function, (*operation, operands), &ends);
        }
        Terminator::Call {
            function: called,
            arguments,
            line,
            ok,
            error,
        } => {
            let call = raising::Call {
                function: called,
                arguments,
                line: *line,
                ok,
                error,
            };
            raising::call(generator, flow, function, &call);
        }
        Terminator::Jump(successor) => {
            let target = flow.enter(generator, successor);
            generator
                .builder
                .build_unconditional_branch(target)
                .expect(BUILT);
        }
        Terminator::Match { value, arms } => {
            super::unions::r#match(generator, flow, function, *value, arms);
        }
        Terminator::Branch {
            condition,
            then,
            otherwise,
        } => {
            let condition = generator.value(*condition).into_int_value();
            let then = flow.enter(generator, then);
            let otherwise = flow.enter(generator, otherwise);
            generator
                .builder
                .build_conditional_branch(condition, then, otherwise)
                .expect(BUILT);
        }
    }
}

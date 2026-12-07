//! The blocks of a function: an LLVM block for each TyIR block, a phi for each of its
//! parameters, and the terminators that go from one to another. A jump gives each phi
//! of its target the value of its argument, from the LLVM block the jump ends, which an
//! `int` operation's paths may have made after the TyIR block's own.

use inkwell::basic_block::BasicBlock;
use inkwell::values::PhiValue;
use typy_ir::{Function, Successor, Terminator};

use crate::generator::{BUILT, Generator};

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
    fn enter(&self, generator: &Generator<'ctx>, successor: &Successor) -> BasicBlock<'ctx> {
        let from = generator.builder.get_insert_block().expect(BUILT);
        let target = successor.block().index();
        for (phi, &argument) in self.phis[target].iter().zip(successor.arguments()) {
            phi.add_incoming(&[(&generator.value(argument), from)]);
        }
        self.blocks[target]
    }
}

/// Generates `terminator`, which ends a block of `flow`.
pub(crate) fn terminator<'ctx>(
    generator: &Generator<'ctx>,
    flow: &Flow<'ctx>,
    terminator: &Terminator,
) {
    let builder = &generator.builder;
    match terminator {
        Terminator::Return(Some(value)) => {
            builder
                .build_return(Some(&generator.value(*value)))
                .expect(BUILT);
        }
        Terminator::Return(None) => {
            builder.build_return(None).expect(BUILT);
        }
        Terminator::Jump(successor) => {
            let target = flow.enter(generator, successor);
            builder.build_unconditional_branch(target).expect(BUILT);
        }
        Terminator::Branch {
            condition,
            then,
            otherwise,
        } => {
            let condition = generator.value(*condition).into_int_value();
            let then = flow.enter(generator, then);
            let otherwise = flow.enter(generator, otherwise);
            builder
                .build_conditional_branch(condition, then, otherwise)
                .expect(BUILT);
        }
    }
}

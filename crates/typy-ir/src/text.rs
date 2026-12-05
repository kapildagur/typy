//! The text form of TyIR, which `--emit=tyir` writes: one function a block of lines,
//! values `%0` upward and blocks `b0` upward in the order the builder added them, so the
//! text is the same on every run (NFR-11).

use std::fmt::Write as _;

use crate::instructions::{Instruction, Terminator};
use crate::module::{Function, Module};

impl Module {
    /// Returns the module as text, its functions in order, a blank line between two.
    #[must_use]
    pub fn text(&self) -> String {
        let functions: Vec<String> = self.functions.iter().map(function).collect();
        functions.join("\n")
    }
}

/// Returns `function` as text.
fn function(function: &Function) -> String {
    let mut out = format!("function @{}() -> {} {{\n", function.name, function.returns);
    for (index, block) in function.blocks.iter().enumerate() {
        let _ = writeln!(out, "b{index}:");
        for instruction in &block.instructions {
            let _ = writeln!(out, "  {}", text(instruction));
        }
        match &block.terminator {
            Terminator::Return(Some(value)) => {
                let _ = writeln!(out, "  return {value}");
            }
            Terminator::Return(None) => out.push_str("  return\n"),
        }
    }
    out.push_str("}\n");
    out
}

/// Returns `instruction` as text.
fn text(instruction: &Instruction) -> String {
    match instruction {
        Instruction::ConstInt { result, value } => format!("{result} = const.int {value}"),
        Instruction::ConstStr { result, text } => format!("{result} = const.str {text:?}"),
        Instruction::IntAdd {
            result,
            left,
            right,
        } => format!("{result} = int.add {left}, {right}"),
        Instruction::StrFromInt { result, value } => format!("{result} = str.from_int {value}"),
        Instruction::CallRuntime {
            function,
            arguments,
        } => {
            let arguments: Vec<String> = arguments.iter().map(ToString::to_string).collect();
            format!(
                "call.runtime @{}({})",
                function.name(),
                arguments.join(", ")
            )
        }
        Instruction::Release { value } => format!("release {value}"),
    }
}

//! The text form of TyIR, which `--emit=tyir` writes: one function a block of lines,
//! values `%0` upward and blocks `b0` upward in the order the builder added them, so the
//! text is the same on every run (NFR-11).

use std::fmt::Write as _;

use crate::instructions::{Instruction, Terminator};
use crate::module::{Function, Module};

impl Module {
    /// Returns the module as text: a line for each global, then its functions in order,
    /// a blank line between two parts.
    #[must_use]
    pub fn text(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if !self.globals.is_empty() {
            let globals: Vec<String> = self
                .globals
                .iter()
                .map(|global| format!("global @{}: {}\n", global.name, global.ty))
                .collect();
            parts.push(globals.concat());
        }
        parts.extend(self.functions.iter().map(function));
        parts.join("\n")
    }
}

/// Returns `function` as text.
fn function(function: &Function) -> String {
    let parameters: Vec<String> = function
        .parameters
        .iter()
        .map(|&parameter| format!("{parameter}: {}", function.ty(parameter)))
        .collect();
    let mut out = format!(
        "function @{}({}) -> {} {{\n",
        function.name,
        parameters.join(", "),
        function.returns
    );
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
        Instruction::ConstBool { result, value } => {
            let value = if *value { "True" } else { "False" };
            format!("{result} = const.bool {value}")
        }
        Instruction::StrFromBool { result, value } => format!("{result} = str.from_bool {value}"),
        Instruction::IntBinary {
            operation,
            result,
            left,
            right,
        } => format!("{result} = int.{} {left}, {right}", operation.name()),
        Instruction::IntUnary {
            operation,
            result,
            operand,
        } => format!("{result} = int.{} {operand}", operation.name()),
        Instruction::IntCompare {
            comparison,
            result,
            left,
            right,
        } => format!("{result} = int.{} {left}, {right}", comparison.name()),
        Instruction::StrFromInt { result, value } => format!("{result} = str.from_int {value}"),
        Instruction::Call {
            result,
            function,
            arguments,
        } => {
            let arguments: Vec<String> = arguments.iter().map(ToString::to_string).collect();
            let call = format!("call @{function}({})", arguments.join(", "));
            match result {
                Some(result) => format!("{result} = {call}"),
                None => call,
            }
        }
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
        Instruction::Retain { value } => format!("retain {value}"),
        Instruction::Release { value } => format!("release {value}"),
        Instruction::GlobalLoad { result, global } => format!("{result} = global.load @{global}"),
        Instruction::GlobalStore { global, value } => format!("global.store @{global}, {value}"),
        Instruction::GlobalClear { global } => format!("global.clear @{global}"),
    }
}

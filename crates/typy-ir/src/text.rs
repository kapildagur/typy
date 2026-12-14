//! The text form of TyIR, which `--emit=tyir` writes: one function a block of lines,
//! values `%0` upward and blocks `b0` upward in the order the builder added them, so the
//! text is the same on every run (NFR-11).

use std::fmt::Write as _;

use typy_lexer::Text;

use crate::instructions::{Instruction, Successor, Terminator};
use crate::module::{Function, Module};

impl Module {
    /// Returns the module as text: the path of its source, when it has one, and a line
    /// for each global, then its functions in order, a blank line between two parts.
    #[must_use]
    pub fn text(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if !self.source.is_empty() {
            parts.push(format!("source {:?}\n", self.source));
        }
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
        let parameters: Vec<String> = block
            .parameters
            .iter()
            .map(|&parameter| format!("{parameter}: {}", function.ty(parameter)))
            .collect();
        match parameters.as_slice() {
            [] => {
                let _ = writeln!(out, "b{index}:");
            }
            _ => {
                let _ = writeln!(out, "b{index}({}):", parameters.join(", "));
            }
        }
        for instruction in &block.instructions {
            let _ = writeln!(out, "  {}", text(instruction));
        }
        let _ = writeln!(out, "  {}", terminator(&block.terminator));
    }
    out.push_str("}\n");
    out
}

/// Returns `terminator` as text.
fn terminator(terminator: &Terminator) -> String {
    match terminator {
        Terminator::Return(Some(value)) => format!("return {value}"),
        Terminator::Return(None) => "return".to_owned(),
        Terminator::Jump(target) => format!("jump {}", successor(target)),
        Terminator::Match { value, arms } => {
            let arms: Vec<String> = arms.iter().map(successor).collect();
            format!("match {value}, {}", arms.join(", "))
        }
        Terminator::Branch {
            condition,
            then,
            otherwise,
        } => format!(
            "branch {condition}, {}, {}",
            successor(then),
            successor(otherwise)
        ),
        Terminator::Call {
            function,
            arguments,
            line,
            ok,
            error,
        } => {
            let arguments: Vec<String> = arguments.iter().map(ToString::to_string).collect();
            format!(
                "call @{function}({}) line {line}, ok {}, error {}",
                arguments.join(", "),
                successor(ok),
                successor(error)
            )
        }
        Terminator::Raising {
            operation,
            operands,
            line,
            ok,
            error,
        } => {
            let operands: Vec<String> = operands.iter().map(ToString::to_string).collect();
            format!(
                "{} {} line {line}, ok {}, error {}",
                operation.name(),
                operands.join(", "),
                successor(ok),
                successor(error)
            )
        }
        Terminator::Raise {
            class,
            message,
            line,
            error,
        } => format!(
            "raise {class} {message:?} line {line}, error {}",
            successor(error)
        ),
        Terminator::Propagate => "propagate".to_owned(),
    }
}

/// Returns `successor` as text: its block, and its arguments in brackets.
fn successor(successor: &Successor) -> String {
    let arguments: Vec<String> = successor
        .arguments
        .iter()
        .map(ToString::to_string)
        .collect();
    format!("{}({})", successor.block, arguments.join(", "))
}

/// Returns `instruction` as text.
#[allow(
    clippy::too_many_lines,
    reason = "one arm for each instruction of TyIR, which grows with the instructions"
)]
fn text(instruction: &Instruction) -> String {
    match instruction {
        Instruction::ConstInt { result, value } => format!("{result} = const.int {value}"),
        Instruction::ConstFloat { result, bits } => {
            format!("{result} = const.float {:?}", f64::from_bits(*bits))
        }
        Instruction::FloatBinary {
            operation,
            result,
            left,
            right,
        } => format!("{result} = float.{} {left}, {right}", operation.name()),
        Instruction::FloatCompare {
            comparison,
            result,
            left,
            right,
        } => format!("{result} = float.{} {left}, {right}", comparison.name()),
        Instruction::FloatIntCompare {
            comparison,
            result,
            left,
            right,
        } => format!("{result} = float.{}_int {left}, {right}", comparison.name()),
        Instruction::FloatUnary {
            operation,
            result,
            operand,
        } => format!("{result} = float.{} {operand}", operation.name()),
        Instruction::StrFromFloat { result, value } => {
            format!("{result} = str.from_float {value}")
        }
        Instruction::ConstStr { result, text } => {
            format!("{result} = const.str {}", quoted(text))
        }
        Instruction::ConstBool { result, value } => {
            let value = if *value { "True" } else { "False" };
            format!("{result} = const.bool {value}")
        }
        Instruction::StrFromBool { result, value } => format!("{result} = str.from_bool {value}"),
        Instruction::StrLen { result, operand } => format!("{result} = str.len {operand}"),
        Instruction::StrRepr { result, operand } => format!("{result} = str.repr {operand}"),
        Instruction::StrConcat {
            result,
            left,
            right,
        } => format!("{result} = str.concat {left}, {right}"),
        Instruction::StrCompare {
            comparison,
            result,
            left,
            right,
        } => format!("{result} = str.{} {left}, {right}", comparison.name()),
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
        Instruction::IntTruth { result, operand } => format!("{result} = int.truth {operand}"),
        Instruction::Identical {
            result,
            left,
            right,
        } => format!("{result} = identical {left}, {right}"),
        Instruction::IntFromBool { result, operand } => {
            format!("{result} = int.from_bool {operand}")
        }
        Instruction::BoolNot { result, operand } => format!("{result} = bool.not {operand}"),
        #[allow(
            deprecated,
            reason = "the deprecated instruction keeps working until 0.6"
        )]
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
        Instruction::Retain { value } => format!("retain {value}"),
        Instruction::Release { value } => format!("release {value}"),
        Instruction::GlobalLoad { result, global } => format!("{result} = global.load @{global}"),
        Instruction::UnionWrap { result, value, ty } => {
            format!("{result} = union.wrap {value} into {ty}")
        }
        Instruction::GlobalStore { global, value } => format!("global.store @{global}, {value}"),
        Instruction::GlobalClear { global } => format!("global.clear @{global}"),
    }
}

/// Returns `text` in double quotes, each code point as Rust's `escape_debug` writes it,
/// and a lone surrogate as `\u{d800}`.
fn quoted(text: &Text) -> String {
    let inside: String = text
        .code_points()
        .map(|code_point| match char::from_u32(code_point) {
            Some(character) => character.escape_debug().to_string(),
            None => format!("\\u{{{code_point:x}}}"),
        })
        .collect();
    format!("\"{inside}\"")
}

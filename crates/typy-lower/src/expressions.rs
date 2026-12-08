//! The lowering of each node of the typed tree, in the order the tree evaluates it
//! (EXP-01), into the function the builder makes.

use typy_check::{Callee, Constant, Expr, ExprKind, Fill, Stmt, Target};

use crate::builtins;
use crate::lowerer::Lowerer;
use crate::ownership::Lowered;

impl Lowerer<'_> {
    /// Lowers `statement`, releasing what it made and does not keep.
    pub(crate) fn statement(&mut self, statement: &Stmt) {
        // The statements after a `return` are never reached.
        if self.builder.current().is_none() {
            return;
        }
        match statement {
            Stmt::Expr(expression) => {
                let lowered = self.expr(expression);
                lowered.release(&mut self.builder);
            }
            Stmt::Assign { targets, value } => {
                let value = self.expr(value);
                self.assign(targets, value);
            }
            Stmt::Return(value) => {
                let value = value.as_ref().map(|value| self.expr(value));
                self.ret(value);
            }
            Stmt::If { test, body, orelse } => self.branch(test, body, orelse),
            Stmt::While { test, body, orelse } => self.repeat(test, body, orelse),
            Stmt::ForRange {
                target,
                start,
                stop,
                step,
                descending,
                body,
                orelse,
            } => {
                let range = (start.as_deref(), &**stop, step.as_deref(), *descending);
                self.iterate(*target, range, body, orelse);
            }
            Stmt::Break => self.leave(),
            Stmt::Continue => self.skip(),
        }
    }

    /// Lowers `expression` and returns its value.
    pub(crate) fn expr(&mut self, expression: &Expr) -> Lowered {
        match expression.kind() {
            ExprKind::Constant(Constant::Int(value)) => {
                Lowered::borrowed(self.builder.const_int(value.clone()))
            }
            ExprKind::Constant(Constant::Bool(value)) => {
                Lowered::borrowed(self.builder.const_bool(*value))
            }
            ExprKind::Constant(Constant::None) => Lowered::NOTHING,
            ExprKind::Global(index) => self.read(Target::Global(*index)),
            ExprKind::Local(index) => self.read(Target::Local(*index)),
            ExprKind::BinaryOp {
                method,
                reflected,
                left,
                right,
            } => {
                let left = self.expr(left);
                if let Some(exponent) = builtins::exponent(self.types, method, right) {
                    return builtins::power(&mut self.builder, left, exponent);
                }
                let right = self.expr(right);
                let operands = (
                    left.value.expect("an operand has a value"),
                    right.value.expect("an operand has a value"),
                );
                let result =
                    builtins::method(self.types, &mut self.builder, method, *reflected, operands);
                left.release(&mut self.builder);
                right.release(&mut self.builder);
                result
            }
            ExprKind::Chain { operands, links } => {
                let ty = self.representation(expression.ty());
                self.chain(operands, links, &ty)
            }
            ExprKind::UnaryOp { method, operand } => {
                let operand = self.expr(operand);
                builtins::unary(self.types, &mut self.builder, method, operand)
            }
            ExprKind::BoolOp { and, values, truth } => {
                let ty = self.representation(expression.ty());
                self.either(*and, values, truth.as_ref(), ty)
            }
            ExprKind::IfExp { test, body, orelse } => {
                let ty = self.representation(expression.ty());
                self.choose(test, body, orelse, ty)
            }
            ExprKind::Not(operand) => {
                let operand = self.expr(operand);
                let value = operand.value.expect("a bool has a value");
                let turned = self.builder.bool_not(value);
                operand.release(&mut self.builder);
                // A `bool` holds no reference, so the frame has nothing to release.
                Lowered::borrowed(turned)
            }
            ExprKind::Truth { method, operand } => {
                let operand = self.expr(operand);
                builtins::truth(self.types, &mut self.builder, method, operand)
            }
            ExprKind::Call {
                callee: Callee::Builtin { name, .. },
                arguments,
                fills,
            } => builtins::call(self, name, arguments, fills),
            ExprKind::Call {
                callee: Callee::Function(index),
                arguments,
                fills,
            } => self.call(*index, arguments, fills),
            ExprKind::Call {
                callee: Callee::New(method),
                arguments,
                fills,
            } => builtins::construct(self, method, arguments, fills),
        }
    }

    /// Lowers a call of the module function `index`: its arguments evaluated in order,
    /// then passed in the order of its parameters, each that holds a value, which the
    /// callee borrows; then the arguments the frame owns released.
    fn call(&mut self, index: usize, arguments: &[Expr], fills: &[Fill]) -> Lowered {
        let lowered: Vec<Lowered> = arguments
            .iter()
            .map(|argument| self.expr(argument))
            .collect();
        let values = fills
            .iter()
            .filter_map(|fill| lowered[fill.indexes()[0]].value)
            .collect();
        let function = &self.functions[index];
        let returns = self.representation(function.returns());
        let result = self.builder.call(function.name(), values, returns);
        for argument in lowered {
            argument.release(&mut self.builder);
        }
        result.map_or(Lowered::NOTHING, Lowered::owned)
    }
}

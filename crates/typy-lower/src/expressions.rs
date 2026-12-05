//! The lowering of each node of the typed tree, in the order the tree evaluates it
//! (EXP-01), into the function the builder makes.

use typy_check::{Callee, Constant, Expr, ExprKind, Stmt};

use crate::builtins;
use crate::lowerer::Lowerer;
use crate::ownership::Lowered;

impl Lowerer<'_> {
    /// Lowers `statement`, releasing what it made and does not keep.
    pub(crate) fn statement(&mut self, statement: &Stmt) {
        match statement {
            Stmt::Expr(expression) => {
                let lowered = self.expr(expression);
                lowered.release(&mut self.builder);
            }
            Stmt::Assign { targets, value } => {
                let value = self.expr(value);
                self.assign(targets, value);
            }
        }
    }

    /// Lowers `expression` and returns its value.
    pub(crate) fn expr(&mut self, expression: &Expr) -> Lowered {
        match expression.kind() {
            ExprKind::Constant(Constant::Int(value)) => {
                Lowered::borrowed(self.builder.const_int(value.clone()))
            }
            ExprKind::Global(index) => self.read(*index),
            ExprKind::BinaryOp {
                method,
                reflected,
                left,
                right,
            } => {
                let left = self.expr(left);
                let right = self.expr(right);
                let operands = (
                    left.value.expect("an operand has a value"),
                    right.value.expect("an operand has a value"),
                );
                let result =
                    builtins::method(self.types, &mut self.builder, method, *reflected, operands);
                left.release(&mut self.builder);
                right.release(&mut self.builder);
                Lowered::owned(result)
            }
            ExprKind::Call {
                callee: Callee::Builtin { name, .. },
                arguments,
                fills,
            } => builtins::call(self, name, arguments, fills),
        }
    }
}

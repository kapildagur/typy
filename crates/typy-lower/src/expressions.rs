//! The lowering of each node of the typed tree, in the order the tree evaluates it
//! (EXP-01), into the function the builder makes.

use typy_check::{Callee, Constant, Expr, ExprKind, MethodRef, Stmt, Target};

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
                call,
                body,
                orelse,
            } => {
                let range = (start.as_deref(), &**stop, step.as_deref(), call.start);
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
            ExprKind::Constant(Constant::Float(value)) => {
                Lowered::borrowed(self.builder.const_float(*value))
            }
            ExprKind::Constant(Constant::Bool(value)) => {
                Lowered::borrowed(self.builder.const_bool(*value))
            }
            ExprKind::Constant(Constant::Str(text)) => {
                Lowered::borrowed(self.builder.const_str(text.clone()))
            }
            ExprKind::Constant(Constant::None) => Lowered::NOTHING,
            ExprKind::Global(index) => self.read(Target::Global(*index)),
            ExprKind::Local(index) => self.read(Target::Local(*index)),
            ExprKind::BinaryOp {
                method,
                reflected,
                left,
                right,
            } => self.method_call(expression, (method, *reflected), left, right),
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
            } => {
                let call = builtins::Call {
                    arguments,
                    fills,
                    at: expression.span().start,
                };
                builtins::call(self, name, call)
            }
            ExprKind::Call {
                callee: Callee::Function(index),
                arguments,
                fills,
            } => self.call(*index, (arguments, fills), expression.span().start),
            ExprKind::Call {
                callee: Callee::New(method),
                arguments,
                fills,
            } => {
                let call = builtins::Call {
                    arguments,
                    fills,
                    at: expression.span().start,
                };
                builtins::construct(self, method, call)
            }
        }
    }

    /// Lowers `expression`, a call of the built-in method `method` reached reflected when
    /// `reflected`, of the operands `left_operand` and `right_operand` in the order they
    /// are written: `**` with a literal exponent as multiplications, an operation that
    /// may raise with both operands held until it gives its result, or the method's
    /// operation; each operand released after.
    fn method_call(
        &mut self,
        expression: &Expr,
        (method, reflected): (&MethodRef, bool),
        left_operand: &Expr,
        right_operand: &Expr,
    ) -> Lowered {
        let left = self.expr(left_operand);
        if let Some(exponent) = builtins::exponent(self.types, method, right_operand) {
            return builtins::power(&mut self.builder, left, exponent);
        }
        let held = self.held.len();
        self.hold(left);
        let right = self.expr(right_operand);
        self.hold(right);
        let result = match builtins::raising(self.types, method, reflected) {
            Some(operation) => {
                let (left, right) = (
                    left.value.expect("an operand has a value"),
                    right.value.expect("an operand has a value"),
                );
                // A method reached reflected has the right operand as its receiver.
                let operands = if reflected {
                    vec![right, left]
                } else {
                    vec![left, right]
                };
                self.raising(operation, operands, expression.span().start)
            }
            None => builtins::method(
                self.types,
                &mut self.builder,
                (method, reflected),
                [(left, left_operand.ty()), (right, right_operand.ty())],
            ),
        };
        self.let_go(held);
        left.release(&mut self.builder);
        right.release(&mut self.builder);
        result
    }
}

//! The lowering of each node of the typed tree, in the order the tree evaluates it
//! (EXP-01), into the function the builder makes.

use typy_check::{Callee, Constant, Expr, ExprKind, MethodRef, Stmt, Target};
use typy_ir::{Comparison, IntBinaryOperation, RaisingOperation, Successor, Terminator, Ty};

use crate::builtins;
use crate::lowerer::Lowerer;
use crate::ownership::Lowered;
use crate::places::Place;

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
                let operand = self.as_int(operand);
                if !self.is_union(operand) {
                    return builtins::unary(self.types, &mut self.builder, method, operand);
                }
                let result = self.each_member(&[operand], &mut |lowerer, members| {
                    let member = lowerer.as_int(members[0]);
                    let method = lowerer.member_method(method, member);
                    builtins::unary(lowerer.types, &mut lowerer.builder, &method, member)
                });
                operand.release(&mut self.builder);
                result
            }
            ExprKind::BoolOp { and, values, truth } => {
                let place = join(expression);
                let ty = self.place_ty(place, expression.ty());
                self.either(*and, values, truth.as_ref(), (place, ty))
            }
            ExprKind::IfExp { test, body, orelse } => {
                let place = join(expression);
                let ty = self.place_ty(place, expression.ty());
                self.choose((test, body, orelse), (place, ty))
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
                if !self.is_union(operand) {
                    return builtins::truth(self.types, &mut self.builder, method, operand);
                }
                let truth = builtins::truth_value(self, method, operand);
                operand.release(&mut self.builder);
                truth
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
    /// are written: `**` with a literal exponent as multiplications, else both operands
    /// evaluated and held, then the method applied, in each arm of a union operand of a
    /// method of `float` as it acts on the members there; each operand released after.
    fn method_call(
        &mut self,
        expression: &Expr,
        (method, reflected): (&MethodRef, bool),
        left_operand: &Expr,
        right_operand: &Expr,
    ) -> Lowered {
        let left = self.expr(left_operand);
        if let Some(exponent) = builtins::exponent(self.types, method, right_operand) {
            let base = self.as_int(left);
            return builtins::power(&mut self.builder, base, exponent);
        }
        let held = self.held.len();
        self.hold(left);
        let right = self.expr(right_operand);
        self.hold(right);
        let at = expression.span().start;
        let operands = (left_operand, right_operand);
        let result = self.operate(at, (method, reflected), (left, right), operands);
        self.let_go(held);
        left.release(&mut self.builder);
        right.release(&mut self.builder);
        result
    }

    /// Returns the method `method`, reached reflected when `reflected`, written at the
    /// byte `at`, applied to `left` and `right`, the values of the operands `operands`,
    /// which the caller releases: in each arm of a union operand of a method of `float`
    /// as it acts on the members there, else as `applied` gives it.
    pub(crate) fn operate(
        &mut self,
        at: u32,
        (method, reflected): (&MethodRef, bool),
        (left, right): (Lowered, Lowered),
        operands: (&Expr, &Expr),
    ) -> Lowered {
        if !(self.is_union(left) || self.is_union(right)) {
            return self.applied(at, (method, reflected), (left, right), operands);
        }
        let number = matches!(
            self.types.class(method.class).name(),
            "int" | "float" | "bool"
        );
        self.each_member(&[left, right], &mut |lowerer, members| {
            let pair = (members[0], members[1]);
            // A method of `str` or `object` takes each member as it takes the union.
            if !number {
                return lowerer.applied(at, (method, reflected), pair, operands);
            }
            let ty = |member: Lowered| {
                let value = member.value.expect("a number has a value");
                lowerer.builder.ty(value).clone()
            };
            let types = (ty(members[0]), ty(members[1]));
            let arm = lowerer.arm_method((method, reflected), (&types.0, &types.1));
            lowerer.applied(at, (&arm.0, arm.1), pair, operands)
        })
    }

    /// Returns the method `method`, reached reflected when `reflected`, applied to `left`
    /// and `right`, the values of `left_operand` and `right_operand`, written at the byte
    /// `at`, which the caller releases: an `int`'s power by multiplications for a literal
    /// exponent, or as `int_power` gives it; an operation that may raise; or the
    /// method's operation.
    fn applied(
        &mut self,
        at: u32,
        (method, reflected): (&MethodRef, bool),
        (left, right): (Lowered, Lowered),
        (left_operand, right_operand): (&Expr, &Expr),
    ) -> Lowered {
        // A `bool` operand of a method of `int`, `float` or `str` is the `int` 0 or 1.
        let (left, right) = (self.as_int(left), self.as_int(right));
        let class = self.types.class(method.class).name();
        if class == "bool" {
            return self.bits(method, (left, right));
        }
        if (class, method.name.as_str()) == ("int", "__pow__") {
            return match builtins::exponent(self.types, method, right_operand) {
                Some(exponent) => builtins::power(&mut self.builder, left, exponent),
                None => self.int_power((left, right), at),
            };
        }
        let (mut taken_left, mut taken_right) = (left, right);
        if builtins::converts_int(self.types, method) {
            taken_left = self.as_float(left, at);
            taken_right = self.as_float(right, at);
        }
        match builtins::raising(self.types, method, reflected) {
            Some((operation, order)) => {
                let (left, right) = (
                    taken_left.value.expect("an operand has a value"),
                    taken_right.value.expect("an operand has a value"),
                );
                let operands = match order {
                    builtins::Order::Receiver => vec![right, left],
                    builtins::Order::Written => vec![left, right],
                };
                self.raising(operation, operands, at)
            }
            None => builtins::method(
                self.types,
                &mut self.builder,
                (method, reflected),
                [
                    (taken_left, left_operand.ty()),
                    (taken_right, right_operand.ty()),
                ],
            ),
        }
    }

    /// Returns `base ** exponent` of two `int` values, the exponent no literal, written at
    /// the byte `at`, as CPython's `long_pow` gives it: `int.pow` for an exponent of zero
    /// or more, and for a negative one the `float` power of both made floats, which may
    /// raise; the two joined in a union.
    fn int_power(&mut self, (base, exponent): (Lowered, Lowered), at: u32) -> Lowered {
        let (base, exponent) = (
            base.value.expect("an int has a value"),
            exponent.value.expect("an int has a value"),
        );
        let zero = self.builder.const_int(0_u64.into());
        let negative = self.builder.int_compare(Comparison::Lt, exponent, zero);
        let (fraction, _) = self.builder.add_block(&[]);
        let (whole, _) = self.builder.add_block(&[]);
        self.builder.terminate(Terminator::Branch {
            condition: negative,
            then: Successor::new(fraction, Vec::new()),
            otherwise: Successor::new(whole, Vec::new()),
        });
        self.builder.switch_to(fraction);
        let held = self.held.len();
        let float_base = self.raising(RaisingOperation::FloatFromInt, vec![base], at);
        let float_exponent = self.raising(RaisingOperation::FloatFromInt, vec![exponent], at);
        let operands = vec![
            float_base.value.expect("a float has a value"),
            float_exponent.value.expect("a float has a value"),
        ];
        let power = self.raising(RaisingOperation::FloatPow, operands, at);
        self.let_go(held);
        let fraction_end = self.builder.current().expect("the power goes on");
        self.builder.switch_to(whole);
        let int_power = Lowered::owned(self.builder.int_binary(
            IntBinaryOperation::Pow,
            base,
            exponent,
        ));
        self.joined(&[(fraction_end, power), (whole, int_power)])
    }

    /// Returns `operand` as an `int`: a `bool` as the `int` 0 or 1, by `int.from_bool`,
    /// which holds no reference, and a value of another type as it is.
    pub(crate) fn as_int(&mut self, operand: Lowered) -> Lowered {
        match operand.value {
            Some(value) if *self.builder.ty(value) == Ty::Bool => {
                Lowered::borrowed(self.builder.int_from_bool(value))
            }
            _ => operand,
        }
    }

    /// Returns `method`, `&`, `|` or `^` of `bool`, of `left` and `right`, already the
    /// `int` 0 or 1 or an `int`: `int.and`, `int.or` or `int.xor`, then, for the overload
    /// of a `bool` with a `bool`, its truth, so `True & False` is `False`, as CPython's
    /// `bool.__and__` gives it.
    fn bits(&mut self, method: &MethodRef, (left, right): (Lowered, Lowered)) -> Lowered {
        let operation = match method.name.as_str() {
            "__and__" | "__rand__" => IntBinaryOperation::And,
            "__or__" | "__ror__" => IntBinaryOperation::Or,
            _ => IntBinaryOperation::Xor,
        };
        let (left, right) = (
            left.value.expect("an int has a value"),
            right.value.expect("an int has a value"),
        );
        let result = Lowered::owned(self.builder.int_binary(operation, left, right));
        if method.overload != 0 {
            return result;
        }
        let truth = self
            .builder
            .int_truth(result.value.expect("an int has a value"));
        result.release(&mut self.builder);
        Lowered::borrowed(truth)
    }

    /// Returns `operand` as a `float`: an `int` converted by `float.from_int`, written at
    /// the byte `at`, which may raise `OverflowError`, and a value of another type as it
    /// is.
    fn as_float(&mut self, operand: Lowered, at: u32) -> Lowered {
        let value = operand.value.expect("a number has a value");
        if *self.builder.ty(value) != Ty::Int {
            return operand;
        }
        self.raising(RaisingOperation::FloatFromInt, vec![value], at)
    }
}

/// Returns the place of the join of `expression`, which the typed module keeps at one
/// address while it is lowered.
fn join(expression: &Expr) -> Place {
    Place::Join(std::ptr::from_ref(expression) as usize)
}

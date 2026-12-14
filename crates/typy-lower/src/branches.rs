//! `if`, `elif` and `else`: a branch on the test to a block for each branch, each lowered
//! from the locals the statement started with, and a block that joins the branches that
//! reach their end. A local whose value differs between them enters the join as one of
//! its parameters, owned by the frame, so it is released once whichever path ran.

use typy_check::{Expr, MethodRef, Stmt};
use typy_ir::{BlockId, Successor, Terminator, Ty, Value};

use crate::builtins;
use crate::lowerer::Lowerer;
use crate::ownership::{Lowered, holds_reference};
use crate::places::Place;

impl Lowerer<'_> {
    /// Lowers `if test: body else: orelse`.
    pub(crate) fn branch(&mut self, test: &Expr, body: &[Stmt], orelse: &[Stmt]) {
        let condition = self
            .expr(test)
            .value
            .expect("a test is a bool, which has a value");
        let (then, _) = self.builder.add_block(&[]);
        let (otherwise, _) = self.builder.add_block(&[]);
        self.builder.terminate(Terminator::Branch {
            condition,
            then: Successor::new(then, Vec::new()),
            otherwise: Successor::new(otherwise, Vec::new()),
        });
        let before = self.locals.clone();
        let mut ends = Vec::new();
        for (block, statements) in [(then, body), (otherwise, orelse)] {
            self.locals.clone_from(&before);
            self.builder.switch_to(block);
            for statement in statements {
                self.statement(statement);
            }
            if let Some(end) = self.builder.current() {
                ends.push((end, self.locals.clone()));
            }
        }
        self.join(&ends);
    }

    /// Lowers `body if test else orelse`, whose value is of type `ty`: a branch on the
    /// test to a block for each value, each of which gives its value to a block that joins
    /// them and owns the one it takes.
    pub(crate) fn choose(
        &mut self,
        (test, body, orelse): (&Expr, &Expr, &Expr),
        (place, ty): (Place, Ty),
    ) -> Lowered {
        let condition = self
            .expr(test)
            .value
            .expect("a test is a bool, which has a value");
        let (then, _) = self.builder.add_block(&[]);
        let (otherwise, _) = self.builder.add_block(&[]);
        let held = (ty != Ty::None).then_some(ty.clone());
        let (join, parameters) = self.builder.add_block(held.as_slice());
        self.builder.terminate(Terminator::Branch {
            condition,
            then: Successor::new(then, Vec::new()),
            otherwise: Successor::new(otherwise, Vec::new()),
        });
        for (block, value) in [(then, body), (otherwise, orelse)] {
            self.builder.switch_to(block);
            let lowered = self.expr(value);
            let lowered = self.kept(place, &ty, lowered);
            self.give(join, lowered, held.as_ref());
        }
        self.builder.switch_to(join);
        held.as_ref()
            .zip(parameters.first())
            .map_or(Lowered::NOTHING, |(ty, &parameter)| {
                Lowered::of(parameter, ty)
            })
    }

    /// Lowers `a and b` or, when `and` is false, `a or b`, of `values` of type `ty`, each
    /// tested by `truth`, none for `bool` values: each value in turn, which goes to a block
    /// that joins the result when its truth decides, false for `and` and true for `or`,
    /// and is released when it does not; the last value goes there when none decides.
    pub(crate) fn either(
        &mut self,
        and: bool,
        values: &[Expr],
        truth: Option<&MethodRef>,
        (place, ty): (Place, Ty),
    ) -> Lowered {
        let joined = ty.clone();
        let held = (ty != Ty::None).then_some(ty);
        let (join, parameters) = self.builder.add_block(held.as_slice());
        let (last, rest) = values
            .split_last()
            .expect("and and or take two values or more");
        for value in rest {
            let lowered = self.expr(value);
            let test = match truth {
                Some(method) => builtins::truth_value(self, method, lowered)
                    .value
                    .expect("a truth is a bool"),
                None => lowered.value.expect("a bool has a value"),
            };
            let (decided, _) = self.builder.add_block(&[]);
            let (undecided, _) = self.builder.add_block(&[]);
            let (then, otherwise) = if and {
                (undecided, decided)
            } else {
                (decided, undecided)
            };
            self.builder.terminate(Terminator::Branch {
                condition: test,
                then: Successor::new(then, Vec::new()),
                otherwise: Successor::new(otherwise, Vec::new()),
            });
            self.builder.switch_to(decided);
            let kept = self.kept(place, &joined, lowered);
            self.give(join, kept, held.as_ref());
            self.builder.switch_to(undecided);
            lowered.release(&mut self.builder);
        }
        let lowered = self.expr(last);
        let lowered = self.kept(place, &joined, lowered);
        self.give(join, lowered, held.as_ref());
        self.builder.switch_to(join);
        held.as_ref()
            .zip(parameters.first())
            .map_or(Lowered::NOTHING, |(ty, &parameter)| {
                Lowered::of(parameter, ty)
            })
    }

    /// Lowers a chain of comparisons, `a < b < c`, of `operands` and the method of each
    /// pair of neighbours, `links`, whose result is of type `ty`: each comparison in turn,
    /// once its right operand is evaluated, with its left one released after it; a false
    /// comparison goes to a block that joins the result, with its right operand released,
    /// and the last comparison goes there whatever it gives.
    pub(crate) fn chain(
        &mut self,
        operands: &[Expr],
        links: &[(MethodRef, bool)],
        ty: &Ty,
    ) -> Lowered {
        let (join, parameters) = self.builder.add_block(std::slice::from_ref(ty));
        let mut left = self.expr(&operands[0]);
        for (index, (method, reflected)) in links.iter().enumerate() {
            let held = self.held.len();
            self.hold(left);
            let right = self.expr(&operands[index + 1]);
            self.let_go(held);
            let pair = [
                (left, operands[index].ty()),
                (right, operands[index + 1].ty()),
            ];
            let [(left_value, _), (right_value, _)] = pair;
            let at = operands[index].span().start;
            let written = (&operands[index], &operands[index + 1]);
            let result = self.operate(at, (method, *reflected), (left_value, right_value), written);
            left.release(&mut self.builder);
            if index + 1 == links.len() {
                right.release(&mut self.builder);
                self.give(join, result, Some(ty));
                break;
            }
            let (more, _) = self.builder.add_block(&[]);
            let (stop, _) = self.builder.add_block(&[]);
            self.builder.terminate(Terminator::Branch {
                condition: result.value.expect("a comparison gives a bool"),
                then: Successor::new(more, Vec::new()),
                otherwise: Successor::new(stop, Vec::new()),
            });
            self.builder.switch_to(stop);
            right.release(&mut self.builder);
            self.give(join, result, Some(ty));
            self.builder.switch_to(more);
            left = right;
        }
        self.builder.switch_to(join);
        Lowered::of(parameters[0], ty)
    }

    /// Ends the block being built with a jump to `join`, giving it `value`, which the join
    /// owns, when the value is of a type that is held, `held`.
    fn give(&mut self, join: BlockId, value: Lowered, held: Option<&Ty>) {
        let arguments = held.iter().map(|ty| self.given(value, ty)).collect();
        self.builder
            .terminate(Terminator::Jump(Successor::new(join, arguments)));
    }

    /// Joins the paths that reach their end, each the block it ends in and its locals
    /// there, in a new block, whose parameters take each local the paths do not share.
    /// When no path reaches its end, as each returned, no block is being built after it.
    pub(crate) fn join(&mut self, ends: &[(BlockId, Vec<Lowered>)]) {
        let Some((_, first)) = ends.first() else {
            return;
        };
        let differing: Vec<usize> = (0..first.len())
            .filter(|&index| ends.iter().any(|(_, locals)| locals[index] != first[index]))
            .collect();
        let types: Vec<Ty> = differing
            .iter()
            .map(|&index| self.local_types[index].clone())
            .collect();
        let (join, parameters) = self.builder.add_block(&types);
        for (block, locals) in ends {
            self.builder.switch_to(*block);
            let arguments = differing
                .iter()
                .zip(&types)
                .map(|(&index, ty)| self.given(locals[index], ty))
                .collect();
            self.builder
                .terminate(Terminator::Jump(Successor::new(join, arguments)));
        }
        self.builder.switch_to(join);
        self.locals.clone_from(first);
        for (&index, &parameter) in differing.iter().zip(&parameters) {
            self.locals[index] = self.owning(parameter);
        }
    }

    /// Returns what a path gives the join for a local of type `ty` that holds `local`:
    /// its value, retained when the frame borrows it, as a parameter's is, so the join
    /// owns each; or, for a local the path never assigned, a value of the type that holds
    /// nothing to release, which no statement reads (TYP-14).
    pub(crate) fn given(&mut self, local: Lowered, ty: &Ty) -> Value {
        if let Some(value) = local.value {
            if !local.owned && holds_reference(ty) {
                self.builder.retain(value);
            }
            return value;
        }
        match ty {
            Ty::Int => self.builder.const_int(0_u64.into()),
            Ty::Bool => self.builder.const_bool(false),
            Ty::Float => self.builder.const_float(0.0),
            // A local of `None` holds nothing on any path, so it never differs.
            _ => self.builder.const_str(""),
        }
    }
}

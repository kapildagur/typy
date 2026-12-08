//! `while` and `for` over `range`, with their `else`, `break` and `continue`: a header
//! block that tests, whose parameters take each local the body assigns, a block for the
//! body, which goes back to the header, and one for the `else`, which runs as the test
//! turns false. The paths that leave the loop, through the `else` and at each `break`,
//! join after it, as the branches of an `if` do.
//!
//! A `for` holds the range's counter, stop and step in slots of its own after the locals,
//! each owning its value, so the body may assign its target, or the variable its stop was
//! read from, without changing the values the loop takes. The counter goes into the
//! header with the locals, and grows by the step before each jump back. Every path that
//! leaves the loop releases the slots: the end of the range before the `else`, a `break`
//! before it jumps, and a `return` with the locals.

use std::collections::BTreeSet;

use typy_check::{Expr, Stmt, Target};
use typy_ir::{BlockId, IntBinaryOperation, IntComparison, Successor, Terminator, Ty, Value};

use crate::lowerer::{Loop, Lowerer};
use crate::ownership::Lowered;

/// The arguments of the `range` a `for` takes: its start, none for 0; its stop; its step,
/// none for 1; and whether the step is negative.
pub(crate) type RangeArguments<'tree> =
    (Option<&'tree Expr>, &'tree Expr, Option<&'tree Expr>, bool);

impl Lowerer<'_> {
    /// Lowers `while test: body else: orelse`.
    pub(crate) fn repeat(&mut self, test: &Expr, body: &[Stmt], orelse: &[Stmt]) {
        let current = self.enter(body, None, None);
        let condition = self
            .expr(test)
            .value
            .expect("a test is a bool, which has a value");
        self.run(condition, current, None, (body, orelse));
    }

    /// Lowers `for target in range(start, stop, step): body else: orelse`: the range's
    /// arguments, each evaluated once, in order, then a loop while the counter is below
    /// the stop, or above it for a negative step.
    pub(crate) fn iterate(
        &mut self,
        target: Target,
        (start, bound, step, descending): RangeArguments<'_>,
        body: &[Stmt],
        orelse: &[Stmt],
    ) {
        let held = self.held.len();
        let start = self.argument(start, 0);
        self.hold(start);
        let bound = self.expr(bound);
        self.hold(bound);
        let step = self.argument(step, 1);
        self.let_go(held);
        let counter = self.locals.len();
        for value in [start, bound, step] {
            let owned = self.given(value, &Ty::Int);
            self.locals.push(Lowered::owned(owned));
            self.local_types.push(Ty::Int);
        }
        let current = self.enter(body, Some(target), Some(counter));
        let comparison = if descending {
            IntComparison::Gt
        } else {
            IntComparison::Lt
        };
        let condition =
            self.builder
                .int_compare(comparison, self.slot(counter), self.slot(counter + 1));
        self.run(condition, current, Some(target), (body, orelse));
    }

    /// Lowers `break`: the range's slots of the loop released, then a jump to a block of
    /// its own, which goes to the block after the loop once every path that leaves the
    /// loop is known.
    pub(crate) fn leave(&mut self) {
        let kept = self
            .loops
            .last()
            .expect("the checker takes break only in a loop")
            .kept;
        self.release_slots(kept);
        let (exit, _) = self.builder.add_block(&[]);
        self.builder
            .terminate(Terminator::Jump(Successor::new(exit, Vec::new())));
        let locals = self.locals[..kept].to_vec();
        self.loops
            .last_mut()
            .expect("the checker takes break only in a loop")
            .breaks
            .push((exit, locals));
    }

    /// Lowers `continue`: the counter of a `for` advanced, then a jump back to the
    /// loop's test.
    pub(crate) fn skip(&mut self) {
        let innermost = self
            .loops
            .last()
            .expect("the checker takes continue only in a loop");
        let (header, carried, counter) = (
            innermost.header,
            innermost.carried.clone(),
            innermost.counter,
        );
        self.again(header, &carried, counter);
    }

    /// Returns the value of the optional `argument` of `range`, or the constant `default`
    /// when it is absent.
    fn argument(&mut self, argument: Option<&Expr>, default: u64) -> Lowered {
        match argument {
            Some(argument) => self.expr(argument),
            None => Lowered::borrowed(self.builder.const_int(default.into())),
        }
    }

    /// Returns the value the slot or local `index` holds, which a loop always holds.
    fn slot(&self, index: usize) -> Value {
        self.locals[index].value.expect("a slot holds a value")
    }

    /// Starts a loop: the header block, whose parameters take each local `body` assigns,
    /// the `target` of a `for` and its `counter` slot included, entered by a jump from the
    /// block being built. Returns the loop, the header being built.
    fn enter(&mut self, body: &[Stmt], target: Option<Target>, counter: Option<usize>) -> Loop {
        let mut assigned = BTreeSet::new();
        assigns(body, &mut assigned);
        if let Some(Target::Local(index)) = target {
            assigned.insert(index);
        }
        assigned.extend(counter);
        let carried: Vec<usize> = assigned.into_iter().collect();
        let types: Vec<Ty> = carried
            .iter()
            .map(|&index| self.local_types[index].clone())
            .collect();
        let (header, parameters) = self.builder.add_block(&types);
        self.again(header, &carried, None);
        self.builder.switch_to(header);
        for (&index, &parameter) in carried.iter().zip(&parameters) {
            self.locals[index] = Lowered::owned(parameter);
        }
        Loop {
            header,
            carried,
            breaks: Vec::new(),
            kept: counter.unwrap_or(self.locals.len()),
            counter,
        }
    }

    /// Lowers the rest of the loop `current`, whose header ends in a branch on
    /// `condition`: the body, with the `target` of a `for` bound to its counter first,
    /// then the `else`, after the range's slots are released; and the join of the paths
    /// that leave the loop.
    fn run(
        &mut self,
        condition: Value,
        current: Loop,
        target: Option<Target>,
        (body, orelse): (&[Stmt], &[Stmt]),
    ) {
        let (run, _) = self.builder.add_block(&[]);
        let (otherwise, _) = self.builder.add_block(&[]);
        self.builder.terminate(Terminator::Branch {
            condition,
            then: Successor::new(run, Vec::new()),
            otherwise: Successor::new(otherwise, Vec::new()),
        });
        let at_test = self.locals.clone();
        let (header, carried, counter, kept) = (
            current.header,
            current.carried.clone(),
            current.counter,
            current.kept,
        );
        self.loops.push(current);
        self.builder.switch_to(run);
        if let Some((target, counter)) = target.zip(counter) {
            let value = Lowered::borrowed(self.slot(counter));
            self.assign(&[target], value);
        }
        for statement in body {
            self.statement(statement);
        }
        if self.builder.current().is_some() {
            self.again(header, &carried, counter);
        }
        let mut ends = self.loops.pop().expect("the loop pushed itself").breaks;
        self.locals = at_test;
        self.builder.switch_to(otherwise);
        self.release_slots(kept);
        self.locals.truncate(kept);
        self.local_types.truncate(kept);
        for statement in orelse {
            self.statement(statement);
        }
        if let Some(end) = self.builder.current() {
            ends.push((end, self.locals.clone()));
        }
        self.join(&ends);
    }

    /// Releases the range's slots of a loop, those from `kept` on, where a path leaves it.
    fn release_slots(&mut self, kept: usize) {
        for slot in &self.locals[kept..] {
            slot.release(&mut self.builder);
        }
    }

    /// Ends the block being built with a jump to the loop's `header`, which takes the
    /// locals `carried`: each local's value, which the header owns. The `counter` of a
    /// `for` grows by its step first: the slot after the stop's.
    fn again(&mut self, header: BlockId, carried: &[usize], counter: Option<usize>) {
        if let Some(counter) = counter {
            let current = self.locals[counter];
            let step = self.slot(counter + 2);
            let next = self
                .builder
                .int_binary(IntBinaryOperation::Add, self.slot(counter), step);
            current.release(&mut self.builder);
            self.locals[counter] = Lowered::owned(next);
        }
        let arguments = carried
            .iter()
            .map(|&index| {
                let ty = self.local_types[index].clone();
                self.given(self.locals[index], &ty)
            })
            .collect();
        self.builder
            .terminate(Terminator::Jump(Successor::new(header, arguments)));
    }
}

/// Adds to `assigned` each local the statements `body` assign, those of a branch or a
/// loop in them included, and the target of a `for`.
fn assigns(body: &[Stmt], assigned: &mut BTreeSet<usize>) {
    for statement in body {
        match statement {
            Stmt::Assign { targets, .. } => {
                assigned.extend(targets.iter().filter_map(|target| local(*target)));
            }
            Stmt::ForRange {
                target,
                body,
                orelse,
                ..
            } => {
                assigned.extend(local(*target));
                assigns(body, assigned);
                assigns(orelse, assigned);
            }
            Stmt::If { body, orelse, .. } | Stmt::While { body, orelse, .. } => {
                assigns(body, assigned);
                assigns(orelse, assigned);
            }
            Stmt::Expr(_) | Stmt::Return(_) | Stmt::Break | Stmt::Continue => {}
        }
    }
}

/// Returns the index of the local `target` names, or none for a module variable.
const fn local(target: Target) -> Option<usize> {
    match target {
        Target::Local(index) => Some(index),
        Target::Global(_) => None,
    }
}

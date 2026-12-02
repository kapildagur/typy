//! Comprehensions and generator expressions, as CPython's `codegen_comprehension` compiles
//! them: one the second pass inlined in the code unit around it, after its first iterable;
//! another in a unit of its own, before its first iterable.

use typy_parser::SyntaxError;

use super::frames::Frame;
use super::{Checker, Unit, UnitKind};
use crate::table::Comprehension;
use crate::tree::Comprehended;

impl<'tree> Checker<'tree> {
    /// Walks a comprehension or a generator expression: inlined, its first iterable then
    /// its clauses and element; otherwise its clauses and element in a unit of its own,
    /// then its first iterable, which the code around it evaluates.
    pub(super) fn visit_comprehension(
        &mut self,
        comprehended: &Comprehended<'tree>,
    ) -> Result<(), SyntaxError> {
        // The grammar gives a comprehension one `for` at least.
        let first = &comprehended.generators[0];
        let block = self.blocks.of_node(comprehended.key);
        if block.inlined {
            self.visit_expr(&first.iter)?;
            return self.visit_clauses(comprehended, 0);
        }
        let unit = Unit {
            generator: block.generator,
            coroutine: block.coroutine,
            ..Unit::new(UnitKind::Comprehension)
        };
        self.in_unit(unit, |checker| checker.visit_clauses(comprehended, 0))?;
        self.visit_expr(&first.iter)
    }

    /// Walks the `for` clause `index` of a comprehension and those after it, as CPython's
    /// `codegen_comprehension_generator` does: its iterable but for the first one's, its
    /// target, its conditions, the next clause, and after the last clause the element. An
    /// asynchronous clause opens a block of its own, placed at the comprehension.
    fn visit_clauses(
        &mut self,
        comprehended: &Comprehended<'tree>,
        index: usize,
    ) -> Result<(), SyntaxError> {
        let Some(clause) = comprehended.generators.get(index) else {
            return self.visit_element(comprehended);
        };
        if index > 0 {
            self.visit_expr(&clause.iter)?;
        }
        let walk = |checker: &mut Self| {
            checker.visit_expr(&clause.target)?;
            checker.visit_exprs(&clause.ifs)?;
            checker.visit_clauses(comprehended, index + 1)
        };
        if clause.is_async != 0 {
            return self.in_frame(
                Frame::AsyncComprehensionGenerator,
                Some(comprehended.span),
                walk,
            );
        }
        walk(self)
    }

    /// Walks the element of a comprehension, a starred one by its value, or the key then
    /// the value of a dict comprehension.
    fn visit_element(&mut self, comprehended: &Comprehended<'tree>) -> Result<(), SyntaxError> {
        if comprehended.kind != Comprehension::Dict {
            return self.visit_starred_value(comprehended.element);
        }
        self.visit_expr(comprehended.element)?;
        self.visit_optional(comprehended.value)
    }
}

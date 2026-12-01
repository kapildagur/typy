//! The patterns of `match` statements, as CPython's `symtable_visit_pattern` walks them:
//! the values they compare and the names they bind.

use typy_lexer::Span;
use typy_parser::SyntaxError;
use typy_parser::ast::{self, ExprContext};

use super::{Visitor, check_name};
use crate::table::Flags;

impl Visitor {
    /// Walks a pattern: its values and classes as expressions, and its captures, star
    /// names and `**rest` as bindings.
    pub(crate) fn visit_pattern(&mut self, pattern: &ast::Pattern) -> Result<(), SyntaxError> {
        let span = pattern.span();
        match pattern {
            ast::Pattern::MatchValue(value) => self.visit_expr(&value.value)?,
            ast::Pattern::MatchSingleton(_) => {}
            ast::Pattern::MatchSequence(sequence) => self.visit_patterns(&sequence.patterns)?,
            ast::Pattern::MatchStar(star) => self.bind(star.name.as_deref(), span)?,
            ast::Pattern::MatchMapping(mapping) => {
                self.visit_exprs(&mapping.keys)?;
                self.visit_patterns(&mapping.patterns)?;
                self.bind(mapping.rest.as_deref(), span)?;
            }
            ast::Pattern::MatchClass(class) => {
                self.visit_expr(&class.cls)?;
                self.visit_patterns(&class.patterns)?;
                for (attribute, keyword) in class.kwd_attrs.iter().zip(&class.kwd_patterns) {
                    check_name(attribute, keyword.span(), ExprContext::Store)?;
                }
                self.visit_patterns(&class.kwd_patterns)?;
            }
            ast::Pattern::MatchAs(capture) => {
                if let Some(inner) = &capture.pattern {
                    self.visit_pattern(inner)?;
                }
                self.bind(capture.name.as_deref(), span)?;
            }
            ast::Pattern::MatchOr(alternatives) => self.visit_patterns(&alternatives.patterns)?,
        }
        Ok(())
    }

    fn visit_patterns(&mut self, patterns: &[ast::Pattern]) -> Result<(), SyntaxError> {
        patterns
            .iter()
            .try_for_each(|pattern| self.visit_pattern(pattern))
    }

    /// Records a name a pattern binds, if it binds one.
    fn bind(&mut self, name: Option<&str>, span: Span) -> Result<(), SyntaxError> {
        name.map_or(Ok(()), |name| self.add_def(name, Flags::DEF_LOCAL, span))
    }
}

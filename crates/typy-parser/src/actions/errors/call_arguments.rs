//! The errors of a call's arguments that CPython's action helpers raise:
//! `_PyPegen_arguments_parsing_error` and `_PyPegen_nonparen_genexp_in_call`.

use crate::actions::get_last_comprehension_item;
use crate::ast;
use crate::engine::Parser;

impl<Memo> Parser<'_, Memo> {
    /// Raises CPython's error for a positional argument after keyword arguments.
    pub(crate) fn arguments_parsing_error<T>(&mut self, call: &ast::Expr) -> Option<T> {
        let unpacking = matches!(
            call,
            ast::Expr::Call(call) if call.keywords.iter().any(|keyword| keyword.arg.is_none())
        );
        if unpacking {
            return self
                .raise_syntax_error("positional argument follows keyword argument unpacking");
        }
        self.raise_syntax_error("positional argument follows keyword argument")
    }

    /// Raises CPython's error for a generator expression that is one of several arguments
    /// without its own parentheses; with one argument, the alternative fails.
    pub(crate) fn nonparen_genexp_in_call<T>(
        &mut self,
        call: &ast::Expr,
        comprehensions: &[ast::Comprehension],
    ) -> Option<T> {
        let ast::Expr::Call(call) = call else {
            return None;
        };
        if call.args.len() <= 1 {
            return None;
        }
        let last = comprehensions.last()?;
        self.raise_known_range(
            call.args.last()?,
            get_last_comprehension_item(last),
            "Generator expression must be parenthesized",
        )
    }
}

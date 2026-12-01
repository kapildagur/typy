//! Names, numbers, imports and definitions: what CPython's actions build from them.

use std::sync::Arc;

use typy_lexer::{
    Operator, Severity, SoftKeyword, Span, Token, TokenKind, decode_number, normalize_name,
};

use super::Located;
use crate::ast;
use crate::engine::{Parser, terminals};

impl<Memo> Parser<'_, Memo> {
    /// Reads a name as CPython's `NAME` gives it: a `Name` expression to load, whose
    /// identifier is in NFKC.
    pub(crate) fn name_token(&mut self) -> Option<ast::Expr> {
        let token = self.kind(terminals::name)?;
        Some(self.name_from_token(token))
    }

    /// Returns the `Name` expression of a name token.
    pub(crate) fn name_from_token(&self, token: Token) -> ast::Expr {
        ast::Expr::Name(Arc::new(ast::ExprName {
            id: normalize_name(self.text(token)).into_owned(),
            ctx: ast::ExprContext::Load,
            span: token.span(),
        }))
    }

    /// Reads a soft keyword, such as `match`, as CPython's `SOFT_KEYWORD` does.
    pub(crate) fn soft_keyword_token(&mut self) -> Option<Token> {
        self.next_if(|kind, text| kind == TokenKind::Name && SoftKeyword::from_name(text).is_some())
    }

    /// Reads a number as CPython's `NUMBER` gives it: a `Constant` with its value. A value
    /// CPython refuses, such as a decimal integer of more than 4300 digits, raises its
    /// error (DIA-14).
    pub(crate) fn number_token(&mut self) -> Option<ast::Expr> {
        let token = self.kind(terminals::number)?;
        let (value, diagnostics) =
            decode_number(self.text(token), token.span().start()).into_parts();
        if let Some(error) = diagnostics
            .iter()
            .find(|diagnostic| diagnostic.severity() == Severity::Error)
        {
            return self.raise_diagnostic(error);
        }
        Some(ast::Expr::Constant(Arc::new(ast::ExprConstant {
            value: ast::ConstantValue::Number(value),
            kind: None,
            span: token.span(),
        })))
    }

    /// Returns the type comment of a `TYPE_COMMENT` token, whose text is the comment's
    /// after `type:`.
    pub(crate) fn new_type_comment(&self, token: Option<Token>) -> Option<String> {
        Some(self.text(token?).to_owned())
    }

    /// Returns the parameter with the type comment of `token`, if it has one.
    pub(crate) fn add_type_comment_to_arg(
        &self,
        mut arg: ast::Arg,
        token: Option<Token>,
    ) -> ast::Arg {
        if token.is_some() {
            arg.type_comment = self.new_type_comment(token);
        }
        arg
    }

    /// Returns the parameter and default of one parameter, with its type comment.
    pub(crate) fn name_default_pair(
        &self,
        arg: ast::Arg,
        value: Option<ast::Expr>,
        token: Option<Token>,
    ) -> super::NameDefaultPair {
        super::NameDefaultPair {
            arg: self.add_type_comment_to_arg(arg, token),
            value,
        }
    }

    /// Returns the `from` import, as CPython checks it: `lazy from __future__` is refused,
    /// and `from __future__ import barry_as_FLUFL` makes `<>` the inequality operator.
    pub(crate) fn checked_from_import(
        &mut self,
        dots: &[Token],
        module: ast::Expr,
        names: Vec<ast::Alias>,
        lazy: Option<Token>,
        span: Span,
    ) -> Option<ast::Stmt> {
        let module = identifier(module);
        let level = seq_count_dots(dots);
        if level == 0 && module == "__future__" {
            if let Some(lazy) = lazy {
                return self
                    .raise_known_location(&lazy, "lazy from __future__ import is not allowed");
            }
            if names.iter().any(|alias| alias.name == "barry_as_FLUFL") {
                self.barry_as_bdfl = true;
            }
        }
        Some(ast::Stmt::ImportFrom(Arc::new(ast::StmtImportFrom {
            module: Some(module),
            names,
            level: Some(level),
            is_lazy: Some(i32::from(lazy.is_some())),
            span,
        })))
    }

    /// Returns whether the inequality token `token` is refused: `!=` after
    /// `from __future__ import barry_as_FLUFL`, which raises CPython's error.
    pub(crate) fn check_barry_as_flufl(&mut self, token: Token) -> bool {
        if self.barry_as_bdfl && self.text(token) != "<>" {
            self.raise_syntax_error::<()>("with Barry as BDFL, use '<>' instead of '!='");
            return true;
        }
        false
    }
}

/// Returns the identifier of a `Name` expression, as CPython's `a->v.Name.id`.
pub(crate) fn identifier(name: ast::Expr) -> ast::Identifier {
    match name {
        ast::Expr::Name(name) => Arc::unwrap_or_clone(name).id,
        _ => String::new(),
    }
}

/// Returns the dotted name `first.second` as one `Name`, as an import names a module.
pub(crate) fn join_names_with_dot(first: ast::Expr, second: ast::Expr) -> ast::Expr {
    let span = super::span_between(&first, &second);
    let id = format!("{}.{}", identifier(first), identifier(second));
    ast::Expr::Name(Arc::new(ast::ExprName {
        id,
        ctx: ast::ExprContext::Load,
        span,
    }))
}

/// Returns the level of a relative import: one for each `.` and three for each `...`.
pub(crate) fn seq_count_dots(dots: &[Token]) -> i32 {
    dots.iter()
        .map(|token| match token.kind() {
            TokenKind::Operator(Operator::Ellipsis) => 3,
            _ => 1,
        })
        .sum()
}

/// Returns the alias `*` of `from module import *`.
pub(crate) fn alias_for_star(span: Span) -> ast::Alias {
    ast::Alias {
        name: "*".to_owned(),
        asname: None,
        span,
    }
}

/// Returns whether `name` is `print` or `exec`, which Python 2 had as statements.
pub(crate) fn check_legacy_stmt(name: &ast::Expr) -> bool {
    matches!(name, ast::Expr::Name(name) if name.id == "print" || name.id == "exec")
}

/// Returns whether `second` starts where `first` ends.
pub(crate) fn tokens_are_adjacent(first: &impl Located, second: &impl Located) -> bool {
    first.span().end() == second.span().start()
}

/// Returns the function definition with its decorators; its place stays the `def`'s.
pub(crate) fn function_def_decorators(
    decorators: Vec<ast::Expr>,
    function: ast::Stmt,
) -> ast::Stmt {
    decorated(decorators, function)
}

/// Returns the class definition with its decorators; its place stays the `class`'s.
pub(crate) fn class_def_decorators(decorators: Vec<ast::Expr>, class: ast::Stmt) -> ast::Stmt {
    decorated(decorators, class)
}

/// Returns a definition with its decorators.
fn decorated(decorators: Vec<ast::Expr>, mut definition: ast::Stmt) -> ast::Stmt {
    match &mut definition {
        ast::Stmt::FunctionDef(function) => Arc::make_mut(function).decorator_list = decorators,
        ast::Stmt::AsyncFunctionDef(function) => {
            Arc::make_mut(function).decorator_list = decorators;
        }
        ast::Stmt::ClassDef(class) => Arc::make_mut(class).decorator_list = decorators,
        _ => {}
    }
    definition
}

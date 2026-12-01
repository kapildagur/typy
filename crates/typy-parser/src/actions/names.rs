//! Names, numbers and type comments: the values CPython's parser makes of its `NAME`,
//! `NUMBER`, `SOFT_KEYWORD` and `TYPE_COMMENT` tokens.

use std::sync::Arc;

use typy_lexer::{Severity, SoftKeyword, Token, TokenKind, decode_number, normalize_name};

use crate::ast;
use crate::engine::{Parser, terminals};
use crate::errors::ErrorClass;

impl<Memo> Parser<'_, Memo> {
    /// Reads a name as CPython's `NAME` gives it: a `Name` expression to load, whose
    /// identifier is in NFKC. A name that NFKC makes `None`, `True` or `False` raises
    /// CPython's `ValueError`, which stops the parse; a keyword written in ASCII is no
    /// `NAME`, so only a name with another character gets there.
    pub(crate) fn name_token(&mut self) -> Option<ast::Expr> {
        let token = self.kind(terminals::name)?;
        let id = normalize_name(self.text(token)).into_owned();
        if matches!(id.as_str(), "None" | "True" | "False") {
            self.raise_class(
                ErrorClass::ValueError,
                format!("identifier field can't represent '{id}' constant"),
                token.span(),
            );
            return None;
        }
        Some(ast::Expr::Name(Arc::new(ast::ExprName {
            id,
            ctx: ast::ExprContext::Load,
            span: token.span(),
        })))
    }

    /// Reads a soft keyword, such as `match`, as CPython's `SOFT_KEYWORD` does: by the
    /// name's text as written, before NFKC.
    pub(crate) fn soft_keyword_token(&mut self) -> Option<Token> {
        self.next_if(|kind, text| kind == TokenKind::Name && SoftKeyword::from_name(text).is_some())
    }

    /// Reads a number as CPython's `NUMBER` gives it: a `Constant` with its value. A value
    /// CPython refuses, a decimal integer of more than 4300 digits, raises its error at the
    /// number (DIA-14).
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
    /// after `type:`, or `None` without one, as CPython's `NEW_TYPE_COMMENT`.
    pub(crate) fn new_type_comment(&self, token: Option<Token>) -> Option<String> {
        Some(self.text(token?).to_owned())
    }
}

/// Returns the identifier of a `Name` expression, as CPython's `a->v.Name.id`; the grammar
/// passes no other expression.
pub(crate) fn identifier(name: ast::Expr) -> ast::Identifier {
    match name {
        ast::Expr::Name(name) => Arc::unwrap_or_clone(name).id,
        _ => String::new(),
    }
}

/// Returns whether `name` is `print` or `exec`, which Python 2 had as statements, so
/// CPython's error asks for the parentheses of a call.
pub(crate) fn check_legacy_stmt(name: &ast::Expr) -> bool {
    matches!(name, ast::Expr::Name(name) if name.id == "print" || name.id == "exec")
}

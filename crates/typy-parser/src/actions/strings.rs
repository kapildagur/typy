//! String literals, f-strings and t-strings: their values, and the joining of adjacent
//! literals into one (STR-04).

use std::sync::Arc;

use typy_lexer::{
    Severity, Span, StringValue, Text, Token, TokenKind, decode_interpolated_text, decode_string,
};

use crate::ast;
use crate::engine::Parser;
use crate::errors::ErrorClass;

impl<Memo> Parser<'_, Memo> {
    /// Returns the `Constant` of a string or bytes literal; an error in its value raises
    /// CPython's error (DIA-14). A string written with a lowercase `u` has the kind `u`.
    pub(crate) fn constant_from_string(&mut self, token: Token) -> Option<ast::Expr> {
        let text = self.text(token);
        let (value, diagnostics) = decode_string(text, token.span().start()).into_parts();
        let kind = text.starts_with('u').then(|| "u".to_owned());
        if let Some(error) = first_error(diagnostics) {
            return self.raise_diagnostic(&error);
        }
        let value = match value {
            StringValue::Text(text) => ast::ConstantValue::Text(text),
            StringValue::Bytes(bytes) => ast::ConstantValue::Bytes(bytes),
        };
        Some(constant(value, kind, token.span()))
    }

    /// Returns the literal text of an f-string or a t-string as it is written; the
    /// string's action decodes it, as CPython's does.
    pub(crate) fn constant_from_token(&self, token: Token) -> ast::Expr {
        constant(
            ast::ConstantValue::Text(Text::from(self.text(token))),
            None,
            token.span(),
        )
    }

    /// Returns the literal text of a format spec, decoded at once, as CPython decodes it.
    pub(crate) fn decoded_constant_from_token(&mut self, token: Token) -> Option<ast::Expr> {
        let raw = self.enclosing_string(token).is_some_and(prefix_is_raw);
        let span = token.span();
        let text = &self.source()[span.start() as usize..span.end() as usize];
        let (value, diagnostics) = decode_interpolated_text(text, span.start(), raw).into_parts();
        if let Some(error) = first_error(diagnostics) {
            // CPython lets its codec's error through here, without the `(unicode error)`
            // it gives a string literal's.
            let message = error.message();
            let message = message
                .strip_prefix("(unicode error) ")
                .unwrap_or(&message)
                .to_owned();
            self.raise_class(ErrorClass::UnicodeDecodeError, message, error.span());
            return None;
        }
        Some(constant(
            ast::ConstantValue::Text(value),
            None,
            token.span(),
        ))
    }

    /// Returns the `JoinedStr` of an f-string from its parts.
    pub(crate) fn joined_str(
        &mut self,
        start: Token,
        parts: Vec<ast::Expr>,
        end: Token,
    ) -> Option<ast::Expr> {
        let values = self.resized_exprs(start, parts)?;
        Some(ast::Expr::JoinedStr(Arc::new(ast::ExprJoinedStr {
            values,
            span: Span::new(start.span().start(), end.span().end()),
        })))
    }

    /// Returns the `TemplateStr` of a t-string from its parts.
    pub(crate) fn template_str(
        &mut self,
        start: Token,
        parts: Vec<ast::Expr>,
        end: Token,
    ) -> Option<ast::Expr> {
        let values = self.resized_exprs(start, parts)?;
        Some(ast::Expr::TemplateStr(Arc::new(ast::ExprTemplateStr {
            values,
            span: Span::new(start.span().start(), end.span().end()),
        })))
    }

    /// Returns the values of an f-string or a t-string: its literal text decoded, empty
    /// text dropped, and a debug field `{x=}` as its text and its value.
    fn resized_exprs(&mut self, start: Token, parts: Vec<ast::Expr>) -> Option<Vec<ast::Expr>> {
        let raw = prefix_is_raw(start);
        let mut values = Vec::with_capacity(parts.len());
        for part in parts {
            match part {
                ast::Expr::JoinedStr(debug) => values.extend(Arc::unwrap_or_clone(debug).values),
                ast::Expr::Constant(literal) => {
                    let value = self.decode_text(literal.span, raw)?;
                    if !value.is_empty() {
                        values.push(constant(
                            ast::ConstantValue::Text(value),
                            None,
                            literal.span,
                        ));
                    }
                }
                other => values.push(other),
            }
        }
        Some(values)
    }

    /// Returns the value of the literal text at `span` of an f-string or a t-string.
    fn decode_text(&mut self, span: Span, raw: bool) -> Option<Text> {
        let text = &self.source()[span.start() as usize..span.end() as usize];
        let (value, diagnostics) = decode_interpolated_text(text, span.start(), raw).into_parts();
        if let Some(error) = first_error(diagnostics) {
            return self.raise_diagnostic(&error);
        }
        Some(value)
    }

    /// Returns the start token of the innermost f-string or t-string around `token`.
    pub(super) fn enclosing_string(&self, token: Token) -> Option<Token> {
        let tokens = self.tokens();
        let index = tokens.partition_point(|other| other.span().start() < token.span().start());
        let mut depth = 0_usize;
        for other in tokens[..index].iter().rev() {
            match other.kind() {
                TokenKind::FStringEnd | TokenKind::TStringEnd => depth += 1,
                TokenKind::FStringStart(..) | TokenKind::TStringStart(..) => {
                    if depth == 0 {
                        return Some(*other);
                    }
                    depth -= 1;
                }
                _ => {}
            }
        }
        None
    }

    /// Returns the joined value of adjacent string literals and f-strings: one `Constant`
    /// for literals alone, else one `JoinedStr` whose adjacent text is one `Constant`.
    /// Bytes joined with a string raise CPython's error.
    pub(crate) fn concatenate_strings(
        &mut self,
        strings: Vec<ast::Expr>,
        span: Span,
    ) -> Option<ast::Expr> {
        let mut bytes = false;
        let mut text = false;
        let mut formatted = false;
        for string in &strings {
            match string {
                ast::Expr::Constant(constant) => match constant.value {
                    ast::ConstantValue::Bytes(_) => bytes = true,
                    _ => text = true,
                },
                _ => formatted = true,
            }
        }
        if bytes && (text || formatted) {
            return self.raise_syntax_error("cannot mix bytes and nonbytes literals");
        }
        if formatted {
            let values = concatenated_values(strings);
            return Some(ast::Expr::JoinedStr(Arc::new(ast::ExprJoinedStr {
                values,
                span,
            })));
        }
        if strings.len() == 1 {
            return strings.into_iter().next();
        }
        Some(join_constants(
            strings.into_iter().filter_map(literal).collect(),
            span,
        ))
    }
}

/// Returns the joined value of adjacent t-strings.
pub(crate) fn concatenate_tstrings(strings: Vec<ast::Expr>, span: Span) -> ast::Expr {
    ast::Expr::TemplateStr(Arc::new(ast::ExprTemplateStr {
        values: concatenated_values(strings),
        span,
    }))
}

pub(super) fn constant(value: ast::ConstantValue, kind: Option<String>, span: Span) -> ast::Expr {
    ast::Expr::Constant(Arc::new(ast::ExprConstant { value, kind, span }))
}

fn prefix_is_raw(start: Token) -> bool {
    match start.kind() {
        TokenKind::FStringStart(prefix, _) | TokenKind::TStringStart(prefix, _) => prefix.is_raw(),
        _ => false,
    }
}

pub(super) fn is_empty_text(expression: &ast::Expr) -> bool {
    matches!(expression, ast::Expr::Constant(constant) if matches!(&constant.value, ast::ConstantValue::Text(text) if text.is_empty()))
}

/// Returns the values of joined f-strings or t-strings: their parts in order, adjacent
/// text folded into one `Constant` with the kind of its first, and empty text dropped.
fn concatenated_values(strings: Vec<ast::Expr>) -> Vec<ast::Expr> {
    let flattened = strings.into_iter().flat_map(|string| match string {
        ast::Expr::JoinedStr(joined) => Arc::unwrap_or_clone(joined).values,
        ast::Expr::TemplateStr(template) => Arc::unwrap_or_clone(template).values,
        other => vec![other],
    });
    let mut values = Vec::new();
    let mut run = Vec::new();
    for item in flattened {
        match item {
            ast::Expr::Constant(text) => run.push(text),
            other => {
                fold(&mut run, &mut values);
                values.push(other);
            }
        }
    }
    fold(&mut run, &mut values);
    values
}

/// Moves a run of adjacent text into `values` as one `Constant`, unless it is empty; a
/// run of one keeps its own kind and place.
fn fold(run: &mut Vec<Arc<ast::ExprConstant>>, values: &mut Vec<ast::Expr>) {
    let folded = match run.len() {
        0 => return,
        1 => ast::Expr::Constant(run.remove(0)),
        _ => {
            let span = Span::new(run[0].span.start(), run[run.len() - 1].span.end());
            join_constants(std::mem::take(run), span)
        }
    };
    if !is_empty_text(&folded) {
        values.push(folded);
    }
}

/// Returns the constant of a string or bytes literal, or `None` for another expression.
fn literal(expression: ast::Expr) -> Option<Arc<ast::ExprConstant>> {
    match expression {
        ast::Expr::Constant(constant) => Some(constant),
        _ => None,
    }
}

/// Returns one `Constant` of adjacent string or bytes literals, with the kind of the first.
fn join_constants(constants: Vec<Arc<ast::ExprConstant>>, span: Span) -> ast::Expr {
    let mut kind = None;
    let mut text = Text::default();
    let mut bytes: Option<Vec<u8>> = None;
    for (index, item) in constants.into_iter().enumerate() {
        let item = Arc::unwrap_or_clone(item);
        if index == 0 {
            kind = item.kind;
        }
        match item.value {
            ast::ConstantValue::Bytes(value) => bytes.get_or_insert_with(Vec::new).extend(value),
            ast::ConstantValue::Text(value) => text.append(&value),
            _ => {}
        }
    }
    let value = bytes.map_or(ast::ConstantValue::Text(text), ast::ConstantValue::Bytes);
    constant(value, kind, span)
}

/// Returns the first error of a value; its warnings are the lexer's, which reports them.
fn first_error(diagnostics: Vec<typy_lexer::Diagnostic>) -> Option<typy_lexer::Diagnostic> {
    diagnostics
        .into_iter()
        .find(|diagnostic| diagnostic.severity() == Severity::Error)
}

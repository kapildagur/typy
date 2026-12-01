//! The replacement fields of f-strings and t-strings: their conversion, their format
//! spec, and the text of a debug field `{x=}`.

use std::sync::Arc;

use typy_lexer::{Span, Text, Token, TokenKind};

use super::strings::{constant, is_empty_text};
use crate::ast;
use crate::engine::Parser;

/// The conversion or the format spec of a replacement field, with the `!` or `:` token that
/// starts it, whose place gives the text of the expression before it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ResultWithToken {
    pub(crate) result: ast::Expr,
    pub(crate) token: Token,
}

impl<Memo> Parser<'_, Memo> {
    /// Returns `f` or `t`: the letter of the innermost string around `token`, as CPython's
    /// errors about a replacement field name it.
    fn string_letter(&self, token: Token) -> char {
        match self.enclosing_string(token).map(|start| start.kind()) {
            Some(TokenKind::TStringStart(..)) => 't',
            _ => 'f',
        }
    }

    /// Returns the conversion `!r` of a replacement field, or raises CPython's error for a
    /// space after `!` or a conversion other than `s`, `r` or `a`.
    pub(crate) fn check_fstring_conversion(
        &mut self,
        bang: Token,
        conversion: ast::Expr,
    ) -> Option<ResultWithToken> {
        let letter = self.string_letter(bang);
        if bang.span().end() != conversion.span().start() {
            let message = format!(
                "{letter}-string: conversion type must come right after the exclamation mark"
            );
            return self.raise_known_range(&bang, &conversion, message);
        }
        let id = match &conversion {
            ast::Expr::Name(name) => name.id.clone(),
            _ => return None,
        };
        if !matches!(id.as_str(), "s" | "r" | "a") {
            let message = format!(
                "{letter}-string: invalid conversion character '{id}': expected 's', 'r', or 'a'"
            );
            return self.raise_known_location(&conversion, message);
        }
        Some(ResultWithToken {
            result: conversion,
            token: bang,
        })
    }

    /// Returns the format spec of a replacement field, from its `:` to its end.
    pub(crate) fn setup_full_format_spec(
        &mut self,
        colon: Token,
        spec: Vec<ast::Expr>,
        span: Span,
    ) -> Option<ResultWithToken> {
        let spec: Vec<ast::Expr> = spec
            .into_iter()
            .filter(|item| !is_empty_text(item))
            .collect();
        let simple = spec.len() <= 1
            && spec
                .iter()
                .all(|item| matches!(item, ast::Expr::Constant(_)));
        let result = if simple {
            ast::Expr::JoinedStr(Arc::new(ast::ExprJoinedStr { values: spec, span }))
        } else {
            self.concatenate_strings(spec, span)?
        };
        Some(ResultWithToken {
            result,
            token: colon,
        })
    }

    /// Returns the `FormattedValue` of a replacement field of an f-string; a debug field
    /// `{x=}` also gives its text, which the f-string puts before it.
    pub(crate) fn formatted_value(
        &self,
        expression: ast::Expr,
        debug: Option<Token>,
        conversion: Option<ResultWithToken>,
        format: Option<ResultWithToken>,
        closing: Token,
        span: Span,
    ) -> ast::Expr {
        let (conversion, end) =
            conversion_and_end(debug.is_some(), conversion, format.as_ref(), closing);
        let value = ast::Expr::FormattedValue(Arc::new(ast::ExprFormattedValue {
            value: Box::new(expression),
            conversion,
            format_spec: format.map(|format| Box::new(format.result)),
            span,
        }));
        if debug.is_none() {
            return value;
        }
        debug_field(&self.expression_text(span.start(), end), value, span, end)
    }

    /// Returns the `Interpolation` of a replacement field of a t-string, which keeps the
    /// text of its expression; a debug field `{x=}` also gives the text before it.
    pub(crate) fn interpolation(
        &self,
        expression: ast::Expr,
        debug: Option<Token>,
        conversion: Option<ResultWithToken>,
        format: Option<ResultWithToken>,
        closing: Token,
        span: Span,
    ) -> ast::Expr {
        let (conversion, end) =
            conversion_and_end(debug.is_some(), conversion, format.as_ref(), closing);
        let text = self.expression_text(span.start(), end);
        let written = if debug.is_some() {
            strip_debug_text(&text)
        } else {
            text.clone()
        };
        let value = ast::Expr::Interpolation(Arc::new(ast::ExprInterpolation {
            value: Box::new(expression),
            str: ast::ConstantValue::Text(Text::from(written.as_str())),
            conversion,
            format_spec: format.map(|format| Box::new(format.result)),
            span,
        }));
        if debug.is_none() {
            return value;
        }
        debug_field(&text, value, span, end)
    }

    /// Returns the text of a replacement field's expression, from after its `{` at
    /// `opening` to `end`, as CPython's tokenizer keeps it: lines end with `\n`, and a
    /// comment is dropped up to its line's end.
    fn expression_text(&self, opening: u32, end: u32) -> String {
        let start = (opening + 1).min(end) as usize;
        let text = self.source()[start..end as usize]
            .replace("\r\n", "\n")
            .replace('\r', "\n");
        strip_comments(&text)
    }
}

/// Returns the conversion of a field, and where its expression ends. The conversion is
/// its letter, `r` for a debug field without a format spec, or -1 for none; the expression
/// ends at the field's `!`, its `:` or its `}`.
fn conversion_and_end(
    debug: bool,
    conversion: Option<ResultWithToken>,
    format: Option<&ResultWithToken>,
    closing: Token,
) -> (i32, u32) {
    if let Some(ResultWithToken { result, token }) = conversion {
        let letter = match result {
            ast::Expr::Name(name) => name.id.chars().next().map_or(-1, |letter| letter as i32),
            _ => -1,
        };
        return (letter, token.span().start());
    }
    let end = format.map_or(closing.span().start(), |format| format.token.span().start());
    let conversion = if debug && format.is_none() {
        i32::from(b'r')
    } else {
        -1
    };
    (conversion, end)
}

/// Returns the text of a debug field and its value, in a `JoinedStr` the string takes
/// apart: the text spans from after `{` to the `!`, `:` or `}` after it.
fn debug_field(text: &str, value: ast::Expr, span: Span, end: u32) -> ast::Expr {
    let opening = span.start() + 1;
    let text_span = Span::new(opening, end.max(opening));
    let text = constant(ast::ConstantValue::Text(Text::from(text)), None, text_span);
    ast::Expr::JoinedStr(Arc::new(ast::ExprJoinedStr {
        values: vec![text, value],
        span,
    }))
}

/// Returns the text of a t-string's debug field without the `=` and the space after it.
fn strip_debug_text(text: &str) -> String {
    let mut end = text.len();
    loop {
        let trimmed = text[..end].trim_end();
        let had_newline = text[trimmed.len()..end].contains(['\r', '\n']);
        end = trimmed.len();
        if !(had_newline && text[..end].ends_with('\\')) {
            break;
        }
        end -= 1;
    }
    match text[..end].strip_suffix('=') {
        Some(stripped) => stripped.to_owned(),
        None => text.to_owned(),
    }
}

/// Drops each comment, outside string literals, up to its line's end, as CPython's
/// tokenizer does for the text of a field's expression.
fn strip_comments(text: &str) -> String {
    let bytes = text.as_bytes();
    if !has_comment(bytes) {
        return text.to_owned();
    }
    let mut result = Vec::with_capacity(bytes.len());
    let mut quote = None;
    let mut index = 0;
    while index < bytes.len() {
        let byte = bytes[index];
        match byte {
            b'\\' => {
                // A backslash keeps the character after it, which is no quote and no comment.
                let escaped = bytes.get(index..index + 2).unwrap_or(&bytes[index..]);
                result.extend_from_slice(escaped);
                index += escaped.len() - 1;
            }
            b'"' | b'\'' => {
                quote = match quote {
                    None => Some(byte),
                    Some(open) if open == byte => None,
                    open => open,
                };
                result.push(byte);
            }
            b'#' if quote.is_none() => {
                // A comment ends at its line's end, whose newline stays.
                index = bytes[index..]
                    .iter()
                    .position(|&byte| byte == b'\n')
                    .map_or(bytes.len(), |offset| index + offset);
                result.extend(bytes.get(index).copied());
            }
            _ => result.push(byte),
        }
        index += 1;
    }
    String::from_utf8_lossy(&result).into_owned()
}

fn has_comment(bytes: &[u8]) -> bool {
    let mut quote = None;
    let mut index = 0;
    while index < bytes.len() {
        let byte = bytes[index];
        match byte {
            b'\\' => index += 1,
            b'"' | b'\'' => {
                quote = match quote {
                    None => Some(byte),
                    Some(open) if open == byte => None,
                    open => open,
                };
            }
            b'#' if quote.is_none() => return true,
            _ => {}
        }
        index += 1;
    }
    false
}

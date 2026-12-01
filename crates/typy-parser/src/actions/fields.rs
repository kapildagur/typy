//! The replacement fields of f-strings and t-strings: their conversion, their format
//! spec, and the text of a debug field `{x=}`.

#[cfg(test)]
mod tests;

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
    /// Returns `f` or `t`, the letter CPython's errors name a string by: that of the string
    /// its tokenizer is in.
    fn string_letter(&self) -> char {
        match self.tokenizer_string().map(|start| start.kind()) {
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
        if bang.span().end() != conversion.span().start() {
            let message = format!(
                "{}-string: conversion type must come right after the exclamation mark",
                self.string_letter()
            );
            return self.raise_known_range(&bang, &conversion, message);
        }
        let ast::Expr::Name(name) = &conversion else {
            return None;
        };
        if !matches!(name.id.as_str(), "s" | "r" | "a") {
            let message = format!(
                "{}-string: invalid conversion character {}: expected 's', 'r', or 'a'",
                self.string_letter(),
                identifier_repr(&name.id)
            );
            return self.raise_known_location(&conversion, message);
        }
        Some(ResultWithToken {
            result: conversion,
            token: bang,
        })
    }

    /// Returns the format spec of a replacement field, from its `:` to its end: a
    /// `JoinedStr` of its parts, or the `Constant` CPython joins text of several tokens
    /// into. Empty text is dropped.
    pub(crate) fn setup_full_format_spec(
        &mut self,
        colon: Token,
        spec: Vec<ast::Expr>,
        span: Span,
    ) -> Option<ResultWithToken> {
        // A `JoinedStr` here is the text of several tokens or a debug field `{x=}`; each
        // counts as its parts, as CPython's joining takes them apart.
        let spec: Vec<ast::Expr> = spec
            .into_iter()
            .flat_map(|item| match item {
                ast::Expr::JoinedStr(parts) => {
                    std::mem::take(&mut Arc::unwrap_or_clone(parts).values)
                }
                other => vec![other],
            })
            .filter(|item| !is_empty_text(item))
            .collect();
        let result = if matches!(spec.as_slice(), [] | [ast::Expr::Constant(_)]) {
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
            &text
        };
        let value = ast::Expr::Interpolation(Arc::new(ast::ExprInterpolation {
            value: Box::new(expression),
            str: ast::ConstantValue::Text(Text::from(written)),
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

/// Returns an identifier quoted as Python's `repr` quotes it. Of the characters an
/// identifier can hold, Python prints all but U+200C and U+200D, which it escapes.
fn identifier_repr(identifier: &str) -> String {
    let mut quoted = String::with_capacity(identifier.len() + 2);
    quoted.push('\'');
    for character in identifier.chars() {
        match character {
            '\u{200c}' => quoted.push_str("\\u200c"),
            '\u{200d}' => quoted.push_str("\\u200d"),
            other => quoted.push(other),
        }
    }
    quoted.push('\'');
    quoted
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

/// Returns the text of a t-string's debug field without the `=`, nor the whitespace and
/// line continuations after it; text without that `=` is returned whole.
fn strip_debug_text(text: &str) -> &str {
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
    text[..end].strip_suffix('=').unwrap_or(text)
}

/// Drops each comment, outside string literals, up to its line's end, as CPython's
/// tokenizer does for the text of a field's expression. A quote opens a string until the
/// same quote, and a backslash keeps the character after it from being read.
fn strip_comments(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut result = Vec::with_capacity(bytes.len());
    let mut quote = None;
    let mut index = 0;
    while index < bytes.len() {
        let byte = bytes[index];
        match byte {
            b'\\' => {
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
    // A comment starts and ends at an ASCII byte, so what is left is UTF-8 and nothing is
    // replaced.
    String::from_utf8_lossy(&result).into_owned()
}

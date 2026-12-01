//! The values of string literals and of the literal text of f-strings and t-strings, and
//! the joining of adjacent literals into one (STR-04).

#[cfg(test)]
mod tests;

use std::ops::Range;
use std::sync::Arc;

use typy_lexer::{
    Diagnostic, Severity, Span, StringValue, Text, Token, TokenKind, decode_interpolated_text,
    decode_string,
};

use crate::ast;
use crate::engine::{Mark, Parser};
use crate::errors::ErrorClass;

/// What CPython puts before a codec's message when it raises it as a `SyntaxError`.
const UNICODE_ERROR: &str = "(unicode error) ";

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

    /// Returns the literal text of a format spec, decoded at once, as CPython decodes it:
    /// a `Constant`, or a `JoinedStr` of one for each token CPython's tokenizer gives the
    /// text in, which `setup_full_format_spec` takes apart. An escape the codec refuses
    /// raises its `UnicodeDecodeError`.
    pub(crate) fn decoded_constant_from_token(&mut self, token: Token) -> Option<ast::Expr> {
        // CPython takes the prefix from the string its tokenizer is in, which in the second
        // pass is where the first pass left it. Text without a backslash decodes the same
        // either way, so that string is looked for only when the text holds one.
        let raw =
            self.text(token).contains('\\') && self.tokenizer_string().is_some_and(prefix_is_raw);
        match decoded_pieces(self.source(), token.span(), raw) {
            Ok(mut pieces) if pieces.len() == 1 => pieces.pop(),
            Ok(pieces) => Some(ast::Expr::JoinedStr(Arc::new(ast::ExprJoinedStr {
                values: pieces,
                span: token.span(),
            }))),
            Err((message, span)) => {
                // CPython lets its codec's error through here, without the prefix it gives
                // the error of a string literal.
                let message = message.strip_prefix(UNICODE_ERROR).unwrap_or(&message);
                self.raise_class(ErrorClass::UnicodeDecodeError, message, span);
                None
            }
        }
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

    /// Returns the values of an f-string or a t-string: its literal text decoded, one
    /// `Constant` for each token CPython's tokenizer gives it in, empty ones dropped, and a
    /// debug field `{x=}` as its text and its value. The string's joining folds adjacent
    /// constants into one.
    fn resized_exprs(&mut self, start: Token, parts: Vec<ast::Expr>) -> Option<Vec<ast::Expr>> {
        let raw = prefix_is_raw(start);
        let mut values = Vec::with_capacity(parts.len());
        for part in parts {
            match part {
                ast::Expr::JoinedStr(debug) => values.extend(Arc::unwrap_or_clone(debug).values),
                ast::Expr::Constant(literal) => {
                    let pieces = match decoded_pieces(self.source(), literal.span, raw) {
                        Ok(pieces) => pieces,
                        Err((message, span)) => {
                            self.raise(message, span);
                            return None;
                        }
                    };
                    values.extend(pieces.into_iter().filter(|piece| !is_empty_text(piece)));
                }
                other => values.push(other),
            }
        }
        Some(values)
    }

    /// Returns the start token of the f-string or t-string CPython's tokenizer is in: the
    /// innermost one open after the furthest token read. CPython's helpers read a string's
    /// prefix there, and in the second pass that can be a string other than the one being
    /// parsed.
    pub(super) fn tokenizer_string(&self) -> Option<Token> {
        self.string_open_after(self.furthest())
    }

    /// Returns the start token of the innermost f-string or t-string open after the token
    /// at `mark`. No string holds the end of a logical line, so the search stops there.
    fn string_open_after(&self, mark: Mark) -> Option<Token> {
        let tokens = self.tokens();
        let mut depth = 0_usize;
        for token in tokens[..=mark.min(tokens.len() - 1)].iter().rev() {
            match token.kind() {
                TokenKind::FStringEnd | TokenKind::TStringEnd => depth += 1,
                TokenKind::FStringStart(..) | TokenKind::TStringStart(..) => {
                    if depth == 0 {
                        return Some(*token);
                    }
                    depth -= 1;
                }
                TokenKind::Newline | TokenKind::Indent | TokenKind::Dedent => return None,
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
        let bytes = strings.iter().filter(|string| is_bytes(string)).count();
        if bytes > 0 && bytes < strings.len() {
            return self.raise_syntax_error("cannot mix bytes and nonbytes literals");
        }
        if strings
            .iter()
            .any(|string| !matches!(string, ast::Expr::Constant(_)))
        {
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

/// Returns a `Constant` without a kind, or with the kind `u`.
pub(super) fn constant(value: ast::ConstantValue, kind: Option<String>, span: Span) -> ast::Expr {
    ast::Expr::Constant(Arc::new(ast::ExprConstant { value, kind, span }))
}

/// Returns whether an expression is a `Constant` of the empty `str`.
pub(super) fn is_empty_text(expression: &ast::Expr) -> bool {
    matches!(expression, ast::Expr::Constant(constant) if matches!(&constant.value, ast::ConstantValue::Text(text) if text.is_empty()))
}

/// Returns whether an expression is a `Constant` of bytes.
fn is_bytes(expression: &ast::Expr) -> bool {
    matches!(expression, ast::Expr::Constant(constant) if matches!(constant.value, ast::ConstantValue::Bytes(_)))
}

/// Returns whether the start token of an f-string or a t-string has an `r` in its prefix.
fn prefix_is_raw(start: Token) -> bool {
    match start.kind() {
        TokenKind::FStringStart(prefix, _) | TokenKind::TStringStart(prefix, _) => prefix.is_raw(),
        _ => false,
    }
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
fn first_error(diagnostics: Vec<Diagnostic>) -> Option<Diagnostic> {
    diagnostics
        .into_iter()
        .find(|diagnostic| diagnostic.severity() == Severity::Error)
}

/// Returns one `Constant` for each token CPython's tokenizer gives the literal text at
/// `span` in, each decoded and placed at its token; or the message of the first error and
/// the place of its token.
fn decoded_pieces(source: &str, span: Span, raw: bool) -> Result<Vec<ast::Expr>, (String, Span)> {
    let text = &source[span.start() as usize..span.end() as usize];
    let offset = |index: usize| span.start() + u32::try_from(index).unwrap_or(u32::MAX);
    pieces(text, raw)
        .into_iter()
        .map(|piece| {
            let place = Span::new(offset(piece.token.start), offset(piece.token.end));
            let decoded = decode_interpolated_text(&text[piece.text], place.start(), raw);
            let (value, diagnostics) = decoded.into_parts();
            match first_error(diagnostics) {
                Some(error) => Err((error.message(), place)),
                None => Ok(constant(ast::ConstantValue::Text(value), None, place)),
            }
        })
        .collect()
}

/// A run of literal text CPython's tokenizer gives as one token: the bytes of its text,
/// and the bytes of its token, which after the first brace of a `{{` or a `}}` holds the
/// second brace too.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Piece {
    text: Range<usize>,
    token: Range<usize>,
}

/// Returns the pieces CPython's tokenizer gives literal text in, one token each: a piece
/// ends after the first brace of a `{{` or a `}}`, and after the `}` of a `\N{...}` escape
/// in a string that is not raw. Empty text is one empty piece.
fn pieces(text: &str, raw: bool) -> Vec<Piece> {
    let bytes = text.as_bytes();
    let mut pieces = Vec::new();
    let mut start = 0;
    let mut index = 0;
    let mut named_escape = false;
    while index < bytes.len() {
        let end = match bytes[index] {
            b'\\' => {
                // A backslash keeps the character after it from ending a piece, but for a
                // brace, which the tokenizer reads on its own.
                index += match bytes.get(index + 1) {
                    Some(b'{' | b'}') => 1,
                    Some(b'N') if !raw && bytes.get(index + 2) == Some(&b'{') => {
                        named_escape = true;
                        3
                    }
                    _ => 2,
                };
                continue;
            }
            b'}' if named_escape => index + 1,
            brace @ (b'{' | b'}') if bytes.get(index + 1) == Some(&brace) => index + 2,
            _ => {
                index += 1;
                continue;
            }
        };
        pieces.push(Piece {
            text: start..index + 1,
            token: start..end,
        });
        named_escape = false;
        start = end;
        index = end;
    }
    if start < bytes.len() || pieces.is_empty() {
        pieces.push(Piece {
            text: start..bytes.len(),
            token: start..bytes.len(),
        });
    }
    pieces
}

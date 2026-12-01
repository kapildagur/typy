//! The error CPython reports when its tokenizer fails: the token it stops at, and whether
//! the lexical error or the parser's is reported (SYN-04).

use typy_lexer::{Diagnostic, DiagnosticKind, Operator, Severity, Token, TokenKind};

use super::line_start;
use crate::ast;
use crate::engine::{Mark, Parser};
use crate::errors::{ErrorClass, SyntaxError};

/// Returns the lexical error CPython's tokenizer stops at: the lexer's first error but one
/// in a literal's value, which CPython's parser raises where it builds the value (DIA-14),
/// and `$` or `?`, which CPython's tokenizer gives as a token no rule reads. The end of the
/// input after a backslash, inside brackets, is the innermost bracket left open, as CPython
/// reports it.
pub(super) fn first_lexical_error(diagnostics: &[Diagnostic]) -> Option<&Diagnostic> {
    let mut errors = diagnostics.iter().filter(|diagnostic| {
        diagnostic.severity() == Severity::Error
            && !is_value_error(diagnostic.kind())
            && diagnostic.kind() != DiagnosticKind::InvalidSyntax
    });
    let first = errors.next()?;
    if first.kind() == DiagnosticKind::UnexpectedEndOfFile
        && let Some(bracket) =
            errors.find(|error| matches!(error.kind(), DiagnosticKind::UnclosedBracket(_)))
    {
        return Some(bracket);
    }
    Some(first)
}

/// Returns whether a lexical diagnostic is an error in a literal's value, which CPython's
/// parser raises when it builds the value rather than its tokenizer (DIA-14).
const fn is_value_error(kind: DiagnosticKind) -> bool {
    matches!(
        kind,
        DiagnosticKind::IntegerTooLong { .. }
            | DiagnosticKind::InvalidUnicodeEscape { .. }
            | DiagnosticKind::InvalidBytesHexEscape { .. }
            | DiagnosticKind::NonAsciiBytes
    )
}

/// Cuts `tokens` at the token where CPython's tokenizer fails with `error`, which becomes a
/// token no rule reads, and returns its position.
pub(super) fn stop_at_error(text: &str, tokens: &mut Vec<Token>, error: &Diagnostic) -> Mark {
    let stop = failing_token(text, tokens, error);
    let span = tokens[stop].span();
    tokens.truncate(stop);
    tokens.push(Token::new(TokenKind::Unknown, span));
    stop
}

/// Returns the index of the token at which CPython's tokenizer fails with `error`: for an
/// error of indentation, the first token of its line, as the tokenizer fails reading the
/// indentation; for a backslash not before a line it continues, the backslash, or the first
/// token of its line where it is in the indentation; for a bracket left open, the end of the
/// input; for an f-string or a t-string left unterminated, where the tokenizer finds that;
/// else the first token that ends after the error's start.
fn failing_token(text: &str, tokens: &[Token], error: &Diagnostic) -> usize {
    let span = error.span();
    let ends_after = |offset: usize| {
        tokens.partition_point(|token| {
            (token.span().end() as usize) <= offset && token.kind() != TokenKind::EndOfFile
        })
    };
    let starts_at =
        |offset: usize| tokens.partition_point(|token| (token.span().start() as usize) < offset);
    let index = match error.kind() {
        DiagnosticKind::InconsistentDedent
        | DiagnosticKind::InconsistentTabs
        | DiagnosticKind::TooManyIndentationLevels => {
            starts_at(line_start(text, span.start() as usize))
        }
        DiagnosticKind::UnexpectedCharacterAfterLineContinuation
        | DiagnosticKind::UnexpectedEndOfFile => {
            // The lexer places the error after the backslash, as CPython does.
            let backslash = (span.start() as usize).saturating_sub(1);
            let line = line_start(text, backslash);
            if text[line..backslash]
                .trim_start_matches([' ', '\t', '\x0c'])
                .is_empty()
            {
                starts_at(line)
            } else {
                ends_after(backslash)
            }
        }
        DiagnosticKind::UnclosedBracket(_) => starts_at(text.len()),
        DiagnosticKind::UnterminatedInterpolatedString { .. } => ends_after(span.end() as usize),
        _ => ends_after(span.start() as usize),
    };
    index.min(tokens.len() - 1)
}

/// Returns the error CPython reports when its tokenizer fails with `lexical` at the token
/// `stop`: the lexical error when a pass reads that token, as the tokenizer raises it
/// there; else the parser's error, unless the tokenizer, reading on to `lexical` from the
/// parser's furthest token, replaces it.
pub(super) fn choose_error<Memo>(
    parser: &Parser<'_, Memo>,
    parsed: Result<ast::ModModule, SyntaxError>,
    lexical: &Diagnostic,
    stop: Mark,
) -> SyntaxError {
    let parser_error = match parsed {
        Err(error) if parser.furthest() < stop => error,
        _ => return lexical_error(lexical),
    };
    // CPython stops at an error that is no SyntaxError and reads no further tokens.
    if matches!(
        parser_error.class(),
        ErrorClass::MemoryError | ErrorClass::UnicodeDecodeError | ErrorClass::ValueError
    ) {
        return parser_error;
    }
    later_error(parser, lexical, stop).unwrap_or(parser_error)
}

/// Returns the error that replaces the parser's when CPython's tokenizer reads on to
/// `lexical`, as `_PyPegen_tokenize_full_source_to_check_for_errors` does, or `None` when
/// the parser's error stays, as it does inside an f-string or a t-string. An error the
/// tokenizer raises itself replaces it. An error it gives without raising replaces it only
/// as a bracket left open, opened on a line before the parser's furthest token.
fn later_error<Memo>(
    parser: &Parser<'_, Memo>,
    lexical: &Diagnostic,
    stop: Mark,
) -> Option<SyntaxError> {
    let before = &parser.tokens()[..stop];
    if inside_interpolated_string(before) {
        return None;
    }
    if raised_by_tokenizer(lexical.kind()) {
        return Some(lexical_error(lexical));
    }
    let (bracket, opening) = innermost_open_bracket(before)?;
    let furthest = parser.token_at(parser.furthest()).span().start();
    if parser.line_number(bracket.span().start()) >= parser.line_number(furthest) {
        return None;
    }
    let opening = opening.text().chars().next()?;
    Some(SyntaxError::new(
        ErrorClass::SyntaxError,
        DiagnosticKind::UnclosedBracket(opening).to_string(),
        bracket.span(),
    ))
}

/// Returns whether CPython's tokenizer raises an error of `kind` itself. An error of
/// indentation, of a line continuation, or of the end of the input it gives as an error
/// token without raising, and the parser raises it only when it reads that token.
const fn raised_by_tokenizer(kind: DiagnosticKind) -> bool {
    !matches!(
        kind,
        DiagnosticKind::InconsistentDedent
            | DiagnosticKind::InconsistentTabs
            | DiagnosticKind::TooManyIndentationLevels
            | DiagnosticKind::UnexpectedCharacterAfterLineContinuation
            | DiagnosticKind::UnexpectedEndOfFile
            | DiagnosticKind::UnclosedBracket(_)
    )
}

/// Returns whether `tokens` leave an f-string or a t-string open.
fn inside_interpolated_string(tokens: &[Token]) -> bool {
    let depth: i32 = tokens
        .iter()
        .map(|token| match token.kind() {
            TokenKind::FStringStart(..) | TokenKind::TStringStart(..) => 1,
            TokenKind::FStringEnd | TokenKind::TStringEnd => -1,
            _ => 0,
        })
        .sum();
    depth > 0
}

/// Returns the innermost bracket `tokens` leave open, with its operator.
fn innermost_open_bracket(tokens: &[Token]) -> Option<(Token, Operator)> {
    let mut open = Vec::new();
    for &token in tokens {
        let TokenKind::Operator(operator) = token.kind() else {
            continue;
        };
        if operator.closing_bracket().is_some() {
            open.push((token, operator));
        } else if matches!(
            operator,
            Operator::RightParenthesis | Operator::RightBracket | Operator::RightBrace
        ) {
            open.pop();
        }
    }
    open.pop()
}

fn lexical_error(diagnostic: &Diagnostic) -> SyntaxError {
    SyntaxError::new(
        ErrorClass::of_diagnostic(diagnostic.kind().class()),
        diagnostic.message(),
        diagnostic.span(),
    )
}

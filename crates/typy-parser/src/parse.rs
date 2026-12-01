//! Parsing a module: CPython's two passes, and the error it chooses (SYN-04).

#[path = "generated/parser/mod.rs"]
#[rustfmt::skip]
mod grammar;

#[cfg(test)]
mod tests;

use std::sync::Arc;

use typy_lexer::{
    CommentKind, Diagnostic, DiagnosticKind, Severity, Source, Token, TokenKind, tokenize,
};

use crate::ast;
use crate::engine::{Mark, Parser, Raised};
use crate::errors::{ErrorClass, SyntaxError};
use crate::tokens::grammar_tokens;

/// The stack of the thread a parse runs on. A source as deep as CPython accepts takes
/// 4 MiB of stack in a release build and 13 MiB in a debug one, so the parser handles every
/// depth up to CPython's limit and refuses a deeper one with CPython's error (SYN-02). The
/// stack is address space; only the pages a parse touches take memory.
const PARSER_STACK: usize = 64 * 1024 * 1024;

/// How a source is parsed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ParseOptions {
    type_comments: bool,
}

impl ParseOptions {
    /// Returns the options with type comments parsed or not, as
    /// `ast.parse(..., type_comments=True)` parses them (SYN-06); they are not by default.
    #[must_use]
    pub const fn with_type_comments(self, type_comments: bool) -> Self {
        Self { type_comments }
    }

    /// Returns whether type comments are parsed.
    #[must_use]
    pub const fn type_comments(self) -> bool {
        self.type_comments
    }
}

/// A parsed module and the warnings its source gave, such as for an invalid escape.
#[derive(Debug, Clone, PartialEq)]
pub struct Parsed {
    module: ast::ModModule,
    warnings: Vec<Diagnostic>,
}

impl Parsed {
    /// Returns the module.
    #[must_use]
    pub const fn module(&self) -> &ast::ModModule {
        &self.module
    }

    /// Returns the warnings, in the order of the source.
    #[must_use]
    pub fn warnings(&self) -> &[Diagnostic] {
        &self.warnings
    }

    /// Returns the module, without the warnings.
    #[must_use]
    pub fn into_module(self) -> ast::ModModule {
        self.module
    }
}

/// Returns the module of `source`, as `ast.parse` gives it, or its first error, as
/// CPython's `compile` reports it.
///
/// # Errors
///
/// Returns the error CPython reports for a source it refuses: the lexer's first error,
/// else the first error a pass of the parser raises, else `invalid syntax` at the furthest
/// token the first pass read. A lexical error the parser does not reach yields to the
/// parser's error where CPython's does: inside an f-string, and for a bracket left open
/// on a line no earlier than the parser's error.
pub fn parse_module(source: &Source<'_>, options: ParseOptions) -> Result<Parsed, SyntaxError> {
    std::thread::scope(|scope| {
        let thread = std::thread::Builder::new()
            .name("typy-parser".to_owned())
            .stack_size(PARSER_STACK)
            .spawn_scoped(scope, || parse_here(source, options));
        match thread {
            Ok(thread) => thread
                .join()
                .unwrap_or_else(|panic| std::panic::resume_unwind(panic)),
            // Without a thread of its own, the parse runs here, on a stack that may hold
            // less depth than CPython's limit.
            Err(_) => parse_here(source, options),
        }
    })
}

/// Parses `source` on the current thread.
fn parse_here(source: &Source<'_>, options: ParseOptions) -> Result<Parsed, SyntaxError> {
    let text = source.text();
    let (tokens, diagnostics) = tokenize(source).into_parts();
    let lexical = diagnostics.iter().find(|diagnostic| {
        diagnostic.severity() == Severity::Error && !is_value_error(diagnostic.kind())
            // CPython's tokenizer gives `$` as a token no rule reads, and raises nothing.
            && diagnostic.kind() != DiagnosticKind::InvalidSyntax
    });
    let mut grammar_tokens = grammar_tokens(text, &tokens, options.type_comments);
    // CPython's tokenizer stops at its first error, so the parser reads up to that token.
    let stop = lexical.map(|error| {
        let stop = failing_token(text, &grammar_tokens, error);
        let span = grammar_tokens[stop].span();
        grammar_tokens.truncate(stop);
        grammar_tokens.push(Token::new(TokenKind::Unknown, span));
        stop
    });
    let mut parser: Parser<'_, grammar::Memo> = Parser::new(text, grammar_tokens);
    if options.type_comments {
        parser.type_ignores = type_ignores(text, &tokens);
    }
    let first_pass = parse_twice(&mut parser);
    let (Some(stop), Some(lexical)) = (stop, lexical) else {
        return match first_pass {
            Ok(module) => Ok(Parsed {
                module,
                warnings: diagnostics,
            }),
            Err(error) => Err(error),
        };
    };
    let parser_error = match first_pass {
        Err(error) if parser.furthest() < stop => error,
        _ => return Err(lexical_error(lexical)),
    };
    if matches!(
        parser_error.class(),
        ErrorClass::MemoryError | ErrorClass::UnicodeDecodeError
    ) {
        // CPython stops at an error that is no SyntaxError and reads no further tokens.
        return Err(parser_error);
    }
    if yields_to_parser(&parser, stop, lexical) {
        return Err(parser_error);
    }
    Err(lexical_error(lexical))
}

/// Runs the first pass, and the second with the `invalid_` rules when the first fails
/// without an error; returns the module or the error CPython would raise.
fn parse_twice(parser: &mut Parser<'_, grammar::Memo>) -> Result<ast::ModModule, SyntaxError> {
    let module = parser.rule_file();
    if let Some(raised) = parser.take_raised() {
        return Err(syntax_error(raised));
    }
    if let Some(ast::Mod::Module(module)) = module {
        return Ok(Arc::unwrap_or_clone(module));
    }
    let first_pass_end = parser.furthest();
    parser.restart(true);
    parser.rule_file();
    if let Some(raised) = parser.take_raised() {
        return Err(syntax_error(raised));
    }
    Err(generic_error(parser, first_pass_end))
}

/// Returns whether CPython reports the parser's error rather than a lexical error after it:
/// for a bracket left open, when the parser's error is on the bracket's line or before;
/// for another error, when the tokenizer met it inside an f-string or a t-string.
fn yields_to_parser<Memo>(parser: &Parser<'_, Memo>, stop: Mark, lexical: &Diagnostic) -> bool {
    if matches!(lexical.kind(), DiagnosticKind::UnclosedBracket(_)) {
        let parser_line = parser.line_number(parser.token_at(parser.furthest()).span().start());
        return parser_line <= parser.line_number(lexical.span().start());
    }
    let depth: i32 = parser.tokens()[..stop]
        .iter()
        .map(|token| match token.kind() {
            TokenKind::FStringStart(..) | TokenKind::TStringStart(..) => 1,
            TokenKind::FStringEnd | TokenKind::TStringEnd => -1,
            _ => 0,
        })
        .sum();
    depth > 0
}

/// Returns the index of the token at which CPython's tokenizer raises `error`: the end of
/// the input for an error it finds there, the end of an f-string or a t-string left
/// unterminated, where it finds that, else the first token that ends after the error's
/// start.
fn failing_token(text: &str, tokens: &[Token], error: &Diagnostic) -> usize {
    let at_end = matches!(
        error.kind(),
        DiagnosticKind::UnclosedBracket(_) | DiagnosticKind::UnexpectedEndOfFile
    );
    let offset = if at_end {
        u32::try_from(text.len()).unwrap_or(u32::MAX)
    } else if matches!(
        error.kind(),
        DiagnosticKind::UnterminatedInterpolatedString { .. }
    ) {
        error.span().end()
    } else {
        error.span().start()
    };
    let index = tokens.partition_point(|token| {
        token.span().end() <= offset && token.kind() != TokenKind::EndOfFile
    });
    let index = if at_end {
        tokens.partition_point(|token| token.span().start() < offset)
    } else {
        index
    };
    index.min(tokens.len() - 1)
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

/// Returns CPython's error when neither pass raised one: by the kind of the furthest token
/// the first pass read, an indentation error at the furthest token read, or `invalid
/// syntax` at the furthest token of the first pass.
fn generic_error<Memo>(parser: &Parser<'_, Memo>, first_pass_end: Mark) -> SyntaxError {
    let last = parser.token_at(first_pass_end);
    let furthest = parser.error_span(parser.furthest());
    match last.kind() {
        TokenKind::Indent => SyntaxError::new(
            ErrorClass::IndentationError,
            "unexpected indent".to_owned(),
            furthest,
        ),
        TokenKind::Dedent => SyntaxError::new(
            ErrorClass::IndentationError,
            "unexpected unindent".to_owned(),
            furthest,
        ),
        _ => SyntaxError::new(
            ErrorClass::SyntaxError,
            "invalid syntax".to_owned(),
            last.span(),
        ),
    }
}

fn syntax_error(raised: Raised) -> SyntaxError {
    SyntaxError::new(raised.class, raised.message, raised.span)
}

fn lexical_error(diagnostic: &Diagnostic) -> SyntaxError {
    let class = match diagnostic.kind().class() {
        typy_lexer::DiagnosticClass::IndentationError => ErrorClass::IndentationError,
        typy_lexer::DiagnosticClass::TabError => ErrorClass::TabError,
        typy_lexer::DiagnosticClass::SyntaxError | typy_lexer::DiagnosticClass::SyntaxWarning => {
            ErrorClass::SyntaxError
        }
    };
    SyntaxError::new(class, diagnostic.message(), diagnostic.span())
}

/// Returns the `type: ignore` comments of a source, with their lines and tags.
fn type_ignores(text: &str, tokens: &[Token]) -> Vec<ast::TypeIgnore> {
    let mut line = 1_usize;
    let mut counted = 0_usize;
    let mut ignores = Vec::new();
    for token in tokens {
        if token.kind() != TokenKind::Comment(CommentKind::TypeIgnore) {
            continue;
        }
        let start = token.span().start() as usize;
        let before = &text.as_bytes()[counted..start];
        line += before
            .iter()
            .enumerate()
            .filter(|&(index, &byte)| {
                byte == b'\n' || (byte == b'\r' && before.get(index + 1) != Some(&b'\n'))
            })
            .count();
        counted = start;
        let (_, tag) = CommentKind::classify(&text[start..token.span().end() as usize]);
        ignores.push(ast::TypeIgnore {
            lineno: i32::try_from(line).unwrap_or(i32::MAX),
            tag: tag.to_owned(),
        });
    }
    ignores
}

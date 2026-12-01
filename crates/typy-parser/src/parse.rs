//! Parsing a module: CPython's two passes, the error it chooses (SYN-04), and the check of
//! the module's future imports.

#[path = "generated/parser/mod.rs"]
#[rustfmt::skip]
mod grammar;

mod choice;
mod future;
#[cfg(test)]
mod tests;
mod type_ignores;

use std::sync::Arc;

use typy_lexer::{Diagnostic, Source, Span, TokenKind, tokenize};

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
/// token the first pass read. A lexical error after the parser's error replaces it where
/// CPython's does: outside an f-string or a t-string, an error CPython's tokenizer raises
/// itself, and a bracket left open on a line before the parser's furthest token. A module
/// that parses can still import a future feature CPython does not know, which is an error.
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
    let lexical = choice::first_lexical_error(&diagnostics);
    let mut grammar_tokens = grammar_tokens(text, &tokens, options.type_comments);
    // CPython's tokenizer stops at its first error, so the parser reads up to that token.
    let stop = lexical.map(|error| choice::stop_at_error(text, &mut grammar_tokens, error));
    let mut parser: Parser<'_, grammar::Memo> = Parser::new(text, grammar_tokens);
    if options.type_comments {
        parser.type_ignores = type_ignores::type_ignores(text, &tokens);
    }
    let parsed = parse_twice(&mut parser);
    if let Some((lexical, stop)) = lexical.zip(stop) {
        return Err(choice::choose_error(&parser, parsed, lexical, stop));
    }
    let module = parsed.map_err(|failure| failure.error)?;
    future::check_future_imports(&module)?;
    Ok(Parsed {
        module,
        warnings: diagnostics,
    })
}

/// The error a parse failed with, and whether CPython's tokenizer reads on after it to
/// the end of the source, where a lexical error it finds there replaces it.
#[derive(Debug)]
struct Failure {
    error: SyntaxError,
    reads_on: bool,
}

/// Runs the first pass, and the second with the `invalid_` rules when the first fails
/// without an error; returns the module or the error CPython would raise.
fn parse_twice(parser: &mut Parser<'_, grammar::Memo>) -> Result<ast::ModModule, Failure> {
    let module = parser.rule_file();
    if let Some(raised) = parser.take_raised() {
        return Err(raised_failure(raised));
    }
    if let Some(ast::Mod::Module(module)) = module {
        return Ok(Arc::unwrap_or_clone(module));
    }
    let first_pass_end = parser.furthest();
    parser.restart(true);
    parser.rule_file();
    if let Some(raised) = parser.take_raised() {
        return Err(raised_failure(raised));
    }
    Err(generic_error(parser, first_pass_end))
}

/// Returns the failure of an error a pass raised. CPython's tokenizer reads on after a
/// `SyntaxError` and its subclasses, and stops at any other error.
fn raised_failure(raised: Raised) -> Failure {
    let reads_on = !matches!(
        raised.class,
        ErrorClass::MemoryError | ErrorClass::UnicodeDecodeError | ErrorClass::ValueError
    );
    Failure {
        error: syntax_error(raised),
        reads_on,
    }
}

/// Returns CPython's error when neither pass raised one: by the kind of the furthest token
/// the first pass read, an indentation error at the furthest token read, or `invalid
/// syntax` at the furthest token of the first pass. CPython's tokenizer reads on after
/// `invalid syntax` only, as `_PyPegen_set_syntax_error` returns at once for the other two.
fn generic_error<Memo>(parser: &Parser<'_, Memo>, first_pass_end: Mark) -> Failure {
    let last = parser.token_at(first_pass_end);
    let unexpected = |message: &str| Failure {
        error: SyntaxError::new(
            ErrorClass::IndentationError,
            message.to_owned(),
            parser.error_span(parser.furthest()),
        ),
        reads_on: false,
    };
    let span = match last.kind() {
        TokenKind::Indent => return unexpected("unexpected indent"),
        TokenKind::Dedent => return unexpected("unexpected unindent"),
        // CPython's ENDMARKER has no column, so the error has its line, the last line read,
        // and an offset of 0.
        TokenKind::EndOfFile => Span::empty(last_line_start(parser.source())),
        _ => last.span(),
    };
    Failure {
        error: SyntaxError::new(ErrorClass::SyntaxError, "invalid syntax".to_owned(), span),
        reads_on: true,
    }
}

/// Returns the start of the last line of `text`, which its final newline, if any, ends.
fn last_line_start(text: &str) -> u32 {
    let body = text
        .strip_suffix("\r\n")
        .or_else(|| text.strip_suffix(['\n', '\r']))
        .unwrap_or(text);
    u32::try_from(line_start(text, body.len())).unwrap_or(u32::MAX)
}

/// Returns the start of the line that holds the byte at `offset`.
fn line_start(text: &str, offset: usize) -> usize {
    text[..offset]
        .rfind(['\n', '\r'])
        .map_or(0, |index| index + 1)
}

fn syntax_error(raised: Raised) -> SyntaxError {
    SyntaxError::new(raised.class, raised.message, raised.span)
}

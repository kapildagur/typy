//! Properties that hold for every input: the lexer never panics, and its tokens cover the
//! source in order, each with text that fits its kind.

use proptest::prelude::*;
use typy_lexer::{Lexer, MAX_SOURCE_LENGTH, Source, SourceError, TokenKind, tokenize};

/// Pieces of Python source, valid and not, that the generated inputs are made of.
const PIECES: &[&str] = &[
    "\n",
    "\r\n",
    "\r",
    " ",
    "    ",
    "\t",
    "\x0c",
    "\\",
    "\\\n",
    "#",
    "# type: int",
    "# type: ignore[x]",
    "'",
    "\"",
    "'''",
    "\"\"\"",
    "f'",
    "f\"",
    "rf\"",
    "t'",
    "f'''",
    "b'",
    "ub'",
    "{",
    "}",
    "{{",
    "}}",
    "(",
    ")",
    "[",
    "]",
    ":",
    "!",
    "=",
    "!=",
    ":=",
    "->",
    ".",
    "...",
    "+",
    "**=",
    "<>",
    "$",
    "?",
    "`",
    "0",
    "00",
    "012",
    "0x",
    "0b2",
    "1_0",
    "1__0",
    "1e",
    "1e+5",
    ".5",
    "1j",
    "1if",
    "x",
    "_",
    "if",
    "else",
    "def",
    "match",
    "lazy",
    "é",
    "€",
    "蛇",
    "\u{a0}",
    "\u{1}",
    "\u{feff}",
    "\\N{",
    "a",
];

fn python_like() -> impl Strategy<Value = String> {
    prop::collection::vec(prop::sample::select(PIECES), 0..120).prop_map(|pieces| pieces.concat())
}

/// Checks every property of the tokens of `text`; returns the first one broken.
fn check(text: &str) -> Result<(), String> {
    let source = Source::new(text).map_err(|error| error.to_string())?;
    let tokens = tokenize(&source);
    let list = tokens.tokens();
    let final_token = list.last().ok_or("no tokens")?;
    let ends_before_the_last = list[..list.len() - 1]
        .iter()
        .any(|token| token.kind() == TokenKind::EndOfFile);
    if final_token.kind() != TokenKind::EndOfFile || ends_before_the_last {
        return Err("the end of file is not the last and only end".to_owned());
    }
    let mut previous_end = source.start();
    for token in list {
        let span = token.span();
        if span.start() < previous_end || span.end() as usize > text.len() {
            return Err(format!(
                "{token:?} overlaps the previous token or leaves the source"
            ));
        }
        if !text.is_char_boundary(span.start() as usize)
            || !text.is_char_boundary(span.end() as usize)
        {
            return Err(format!("{token:?} splits a character"));
        }
        let gap = &text[previous_end as usize..span.start() as usize];
        if !is_whitespace_or_joins(gap, span.start() as usize == text.len()) {
            return Err(format!("{gap:?} before {token:?} belongs to no token"));
        }
        fits_its_kind(token.kind(), source.slice(span))?;
        previous_end = span.end();
    }
    if previous_end as usize != text.len() {
        return Err(format!(
            "{:?} at the end belongs to no token",
            &text[previous_end as usize..]
        ));
    }
    for diagnostic in tokens.diagnostics() {
        if diagnostic.span().end() as usize > text.len() {
            return Err(format!("{diagnostic:?} leaves the source"));
        }
    }
    let streamed: Vec<_> = Lexer::new(&source).collect();
    if streamed != list {
        return Err("the lexer and tokenize disagree".to_owned());
    }
    Ok(())
}

/// Returns whether `gap` holds only spaces, tabs, form feeds and backslash line joins.
///
/// A backslash at the very end joins with the implicit final newline, which has no width.
fn is_whitespace_or_joins(gap: &str, ends_the_text: bool) -> bool {
    let gap = if ends_the_text {
        gap.strip_suffix('\\').unwrap_or(gap)
    } else {
        gap
    };
    let joins_removed = gap
        .replace("\\\r\n", "")
        .replace("\\\n", "")
        .replace("\\\r", "");
    joins_removed
        .chars()
        .all(|character| matches!(character, ' ' | '\t' | '\x0c'))
}

/// Checks that a token's text is what its kind says.
fn fits_its_kind(kind: TokenKind, text: &str) -> Result<(), String> {
    let fits = match kind {
        TokenKind::Keyword(keyword) => text == keyword.text(),
        TokenKind::Operator(operator) => text == operator.text(),
        TokenKind::Newline | TokenKind::NonLogicalNewline => {
            matches!(text, "" | "\n" | "\r\n" | "\r")
        }
        TokenKind::Indent => {
            !text.is_empty()
                && text
                    .chars()
                    .all(|character| " \t\x0c\\\r\n".contains(character))
        }
        TokenKind::Dedent | TokenKind::EndOfFile => text.is_empty(),
        TokenKind::Comment(_) => text.starts_with('#') && !text.contains(['\n', '\r']),
        TokenKind::Name => {
            !text.is_empty() && !text.starts_with(|character: char| character.is_ascii_digit())
        }
        TokenKind::Number(_) => {
            text.starts_with(|character: char| character.is_ascii_digit() || character == '.')
        }
        TokenKind::String(_, quotes)
        | TokenKind::FStringStart(_, quotes)
        | TokenKind::TStringStart(_, quotes) => text.contains(quotes.text()),
        TokenKind::FStringEnd | TokenKind::TStringEnd => {
            matches!(text, "'" | "\"" | "'''" | "\"\"\"")
        }
        TokenKind::FStringMiddle | TokenKind::TStringMiddle | TokenKind::Unknown => {
            !text.is_empty()
        }
        // A kind a later release adds needs a check of its own here.
        _ => return Err(format!("{kind:?} has no check of its text")),
    };
    if fits {
        Ok(())
    } else {
        Err(format!("{kind:?} has the text {text:?}"))
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 4_000, ..ProptestConfig::default() })]

    #[test]
    fn tokens_cover_python_like_input_in_order(text in python_like()) {
        prop_assert_eq!(check(&text), Ok(()));
    }

    #[test]
    fn tokens_cover_any_text_in_order(text in any::<String>().prop_filter("no NUL", |text| !text.contains('\0'))) {
        prop_assert_eq!(check(&text), Ok(()));
    }

    #[test]
    fn a_source_is_refused_exactly_when_it_holds_a_null(text in any::<String>()) {
        let refused = matches!(Source::new(&text), Err(SourceError::NullCharacter { .. }));
        prop_assert_eq!(refused, text.contains('\0'));
    }
}

#[test]
fn deep_nesting_is_refused_without_exhausting_the_stack() {
    for text in [
        "(".repeat(100_000),
        "f'{".repeat(50_000),
        "[{(".repeat(30_000),
    ] {
        assert_eq!(check(&text), Ok(()));
    }
}

#[test]
fn the_largest_source_is_lexed() {
    let line = "value = [1, 2.5, 'text', f'{x!r}']  # comment\n";
    let text = line.repeat(MAX_SOURCE_LENGTH / line.len());
    assert_eq!(check(&text), Ok(()));
}

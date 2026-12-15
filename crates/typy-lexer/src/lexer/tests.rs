//! Tests of the token stream: layout, each kind of literal, and recovery after errors.

use super::{Lexer, Tokens, tokenize};
use crate::comments::CommentKind;
use crate::diagnostics::{Diagnostic, DiagnosticKind, InterpolatedKind, LiteralForm, Severity};
use crate::names::Keyword;
use crate::numbers::NumberKind;
use crate::operators::Operator;
use crate::source::Source;
use crate::strings::{Quotes, StringPrefix};
use crate::token::TokenKind::{
    self, Dedent, EndOfFile, FStringEnd, FStringMiddle, Indent, Name, Newline, NonLogicalNewline,
    TStringEnd, TStringMiddle, Unknown,
};

fn lexed(text: &str) -> (Vec<(TokenKind, &str)>, Vec<DiagnosticKind>) {
    let source = Source::new(text).expect("a source");
    let tokens = tokenize(&source);
    let pairs = tokens
        .tokens()
        .iter()
        .map(|token| (token.kind(), source.slice(token.span())))
        .collect();
    let diagnostics = tokens.diagnostics().iter().map(Diagnostic::kind).collect();
    (pairs, diagnostics)
}

fn tokens(text: &str) -> Vec<(TokenKind, &str)> {
    let (tokens, diagnostics) = lexed(text);
    assert_eq!(diagnostics, [], "{text:?}");
    tokens
}

const fn operator(operator: Operator) -> TokenKind {
    TokenKind::Operator(operator)
}

const fn keyword(keyword: Keyword) -> TokenKind {
    TokenKind::Keyword(keyword)
}

const INTEGER: TokenKind = TokenKind::Number(NumberKind::Integer);

fn f_start(prefix: &str, quotes: Quotes) -> TokenKind {
    let (prefix, _) = StringPrefix::before_quote(&format!("{prefix}'")).expect("a prefix");
    TokenKind::FStringStart(prefix, quotes)
}

fn string(quotes: Quotes) -> TokenKind {
    TokenKind::String(StringPrefix::default(), quotes)
}

#[test]
fn empty_source_is_only_the_end_of_file() {
    assert_eq!(tokens(""), [(EndOfFile, "")]);
}

#[test]
fn a_last_line_without_a_newline_ends_with_an_empty_one() {
    assert_eq!(tokens("x"), [(Name, "x"), (Newline, ""), (EndOfFile, "")]);
    assert_eq!(
        tokens("x\n"),
        [(Name, "x"), (Newline, "\n"), (EndOfFile, "")]
    );
    assert_eq!(
        tokens("# c"),
        [
            (TokenKind::Comment(CommentKind::Plain), "# c"),
            (NonLogicalNewline, ""),
            (EndOfFile, "")
        ]
    );
}

#[test]
fn blank_and_comment_only_lines_give_non_logical_newlines() {
    let expected = [
        (Name, "x"),
        (Newline, "\n"),
        (NonLogicalNewline, "\n"),
        (NonLogicalNewline, "\n"),
        (TokenKind::Comment(CommentKind::Plain), "# c"),
        (NonLogicalNewline, "\n"),
        (Name, "y"),
        (TokenKind::Comment(CommentKind::Type), "# type: int"),
        (Newline, "\n"),
        (EndOfFile, ""),
    ];
    assert_eq!(tokens("x\n\n  \n  # c\ny# type: int\n"), expected);
}

#[test]
fn indentation_opens_and_closes_blocks_and_the_end_closes_the_rest() {
    let expected = [
        (keyword(Keyword::If), "if"),
        (Name, "a"),
        (operator(Operator::Colon), ":"),
        (Newline, "\n"),
        (Indent, "  "),
        (keyword(Keyword::If), "if"),
        (Name, "b"),
        (operator(Operator::Colon), ":"),
        (Newline, "\n"),
        (Indent, "    "),
        (Name, "c"),
        (Newline, "\n"),
        (Dedent, ""),
        (Name, "d"),
        (Newline, ""),
        (Dedent, ""),
        (EndOfFile, ""),
    ];
    assert_eq!(tokens("if a:\n  if b:\n    c\n  d"), expected);
}

#[test]
fn newlines_inside_brackets_do_not_end_the_logical_line() {
    let expected = [
        (operator(Operator::LeftParenthesis), "("),
        (Name, "a"),
        (operator(Operator::Comma), ","),
        (NonLogicalNewline, "\r\n"),
        (Name, "b"),
        (operator(Operator::RightParenthesis), ")"),
        (Newline, "\r"),
        (EndOfFile, ""),
    ];
    assert_eq!(tokens("(a,\r\n      b)\r"), expected);
}

#[test]
fn a_backslash_joins_two_lines_into_one() {
    let expected = [
        (Name, "a"),
        (operator(Operator::Equal), "="),
        (INTEGER, "1"),
        (Newline, "\n"),
        (EndOfFile, ""),
    ];
    assert_eq!(tokens("a = \\\n  1\n"), expected);
}

#[test]
fn names_keywords_and_soft_keywords_are_told_apart() {
    let expected = [
        (Name, "match"),
        (keyword(Keyword::None), "None"),
        (Name, "type"),
        (keyword(Keyword::Lambda), "lambda"),
        (Name, "蛇"),
        (Newline, "\n"),
        (EndOfFile, ""),
    ];
    assert_eq!(tokens("match None type lambda 蛇\n"), expected);
}

#[test]
fn a_dot_starts_a_number_only_before_a_digit() {
    let float = TokenKind::Number(NumberKind::Float);
    let expected = [
        (float, ".5"),
        (operator(Operator::Dot), "."),
        (Name, "x"),
        (operator(Operator::Ellipsis), "..."),
        (Newline, ""),
        (EndOfFile, ""),
    ];
    assert_eq!(tokens(".5 .x ..."), expected);
}

#[test]
fn strings_keep_their_prefix_and_quotes() {
    let (raw_bytes, _) = StringPrefix::before_quote("rb'").expect("a prefix");
    let expected = [
        (
            TokenKind::String(raw_bytes, Quotes::TripleDouble),
            "rb\"\"\"a\nb\"\"\"",
        ),
        (string(Quotes::Single), "'c'"),
        (Newline, ""),
        (EndOfFile, ""),
    ];
    assert_eq!(tokens("rb\"\"\"a\nb\"\"\" 'c'"), expected);
}

#[test]
fn an_f_string_gives_its_literal_text_and_the_tokens_of_its_fields() {
    let expected = [
        (f_start("f", Quotes::Double), "f\""),
        (FStringMiddle, "a{{"),
        (operator(Operator::LeftBrace), "{"),
        (Name, "x"),
        (operator(Operator::Exclamation), "!"),
        (Name, "r"),
        (operator(Operator::Colon), ":"),
        (FStringMiddle, ">"),
        (operator(Operator::LeftBrace), "{"),
        (Name, "w"),
        (operator(Operator::RightBrace), "}"),
        (operator(Operator::RightBrace), "}"),
        (FStringMiddle, "}}b"),
        (FStringEnd, "\""),
        (Newline, ""),
        (EndOfFile, ""),
    ];
    assert_eq!(tokens("f\"a{{{x!r:>{w}}}}b\""), expected);
}

#[test]
fn a_colon_inside_brackets_of_a_field_is_no_format_specifier() {
    let expected = [
        (f_start("f", Quotes::Single), "f'"),
        (operator(Operator::LeftBrace), "{"),
        (Name, "a"),
        (operator(Operator::LeftBracket), "["),
        (INTEGER, "1"),
        (operator(Operator::Colon), ":"),
        (operator(Operator::RightBracket), "]"),
        (operator(Operator::NotEqual), "!="),
        (Name, "b"),
        (operator(Operator::Equal), "="),
        (operator(Operator::RightBrace), "}"),
        (FStringEnd, "'"),
        (Newline, ""),
        (EndOfFile, ""),
    ];
    assert_eq!(tokens("f'{a[1:]!=b=}'"), expected);
}

#[test]
fn a_field_may_hold_strings_with_the_same_quotes_and_nested_f_strings() {
    let expected = [
        (f_start("f", Quotes::Double), "f\""),
        (operator(Operator::LeftBrace), "{"),
        (string(Quotes::Double), "\"a\""),
        (operator(Operator::Plus), "+"),
        (f_start("f", Quotes::Double), "f\""),
        (operator(Operator::LeftBrace), "{"),
        (Name, "x"),
        (operator(Operator::RightBrace), "}"),
        (FStringEnd, "\""),
        (operator(Operator::RightBrace), "}"),
        (FStringEnd, "\""),
        (Newline, ""),
        (EndOfFile, ""),
    ];
    assert_eq!(tokens("f\"{\"a\" + f\"{x}\"}\""), expected);
}

#[test]
fn a_field_may_span_lines_and_hold_a_comment() {
    let expected = [
        (f_start("f", Quotes::Double), "f\""),
        (operator(Operator::LeftBrace), "{"),
        (NonLogicalNewline, "\n"),
        (Name, "x"),
        (TokenKind::Comment(CommentKind::Plain), "# a comment }\""),
        (NonLogicalNewline, "\n"),
        (operator(Operator::RightBrace), "}"),
        (FStringEnd, "\""),
        (Newline, "\n"),
        (EndOfFile, ""),
    ];
    assert_eq!(tokens("f\"{\n    x  # a comment }\"\n}\"\n"), expected);
}

#[test]
fn a_t_string_gives_t_string_tokens() {
    let (raw_template, _) = StringPrefix::before_quote("tr'").expect("a prefix");
    let expected = [
        (TokenKind::TStringStart(raw_template, Quotes::Single), "tr'"),
        (TStringMiddle, "\\d"),
        (operator(Operator::LeftBrace), "{"),
        (Name, "x"),
        (operator(Operator::RightBrace), "}"),
        (TStringEnd, "'"),
        (Newline, ""),
        (EndOfFile, ""),
    ];
    assert_eq!(tokens("tr'\\d{x}'"), expected);
}

#[test]
fn empty_f_strings_have_no_middle() {
    let expected = [
        (f_start("f", Quotes::TripleSingle), "f'''"),
        (FStringEnd, "'''"),
        (Newline, ""),
        (EndOfFile, ""),
    ];
    assert_eq!(tokens("f''''''"), expected);
}

#[test]
fn a_character_that_starts_no_token_is_unknown_and_lexing_goes_on() {
    let (tokens, diagnostics) = lexed("a $ b");
    assert_eq!(tokens[..3], [(Name, "a"), (Unknown, "$"), (Name, "b")]);
    assert_eq!(diagnostics, [DiagnosticKind::InvalidSyntax]);
    let (tokens, diagnostics) = lexed("x\u{1}");
    assert_eq!(tokens[1], (Unknown, "\u{1}"));
    assert_eq!(
        diagnostics,
        [DiagnosticKind::InvalidNonPrintableCharacter('\u{1}')]
    );
}

#[test]
fn a_name_with_an_invalid_character_is_split_around_it() {
    let (tokens, diagnostics) = lexed("if€x");
    assert_eq!(
        tokens[..3],
        [(keyword(Keyword::If), "if"), (Unknown, "€"), (Name, "x")]
    );
    assert_eq!(diagnostics, [DiagnosticKind::InvalidCharacter('€')]);
}

#[test]
fn an_unterminated_string_ends_at_its_line_and_lexing_goes_on() {
    let (tokens, diagnostics) = lexed("x = 'abc\ny = 1\n");
    assert_eq!(tokens[2], (string(Quotes::Single), "'abc"));
    assert_eq!(tokens[3], (Newline, "\n"));
    assert_eq!(tokens[4], (Name, "y"));
    assert_eq!(
        diagnostics,
        [DiagnosticKind::UnterminatedString {
            detected_at_line: 1,
            escaped_quote: false
        }]
    );
}

#[test]
fn a_missing_closing_brace_ends_the_field_at_the_f_strings_quote() {
    let (tokens, diagnostics) = lexed("f\"{x\" + 1\n");
    let expected = [
        (f_start("f", Quotes::Double), "f\""),
        (operator(Operator::LeftBrace), "{"),
        (Name, "x"),
        (FStringEnd, "\""),
        (operator(Operator::Plus), "+"),
        (INTEGER, "1"),
        (Newline, "\n"),
        (EndOfFile, ""),
    ];
    assert_eq!(tokens, expected);
    let expecting = DiagnosticKind::ExpectingClosingBrace {
        kind: InterpolatedKind::FString,
        opening_line: None,
    };
    assert_eq!(diagnostics, [expecting]);
}

#[test]
fn a_missing_closing_brace_names_the_line_of_its_field() {
    let (_, diagnostics) = lexed("f\"{x\n\"\n");
    let expecting = DiagnosticKind::ExpectingClosingBrace {
        kind: InterpolatedKind::FString,
        opening_line: Some(1),
    };
    assert_eq!(diagnostics, [expecting]);
}

#[test]
fn an_unterminated_f_string_closes_its_fields_brackets() {
    let (tokens, diagnostics) = lexed("x = (f\"{a:\n\"\n)\n");
    assert!(tokens.contains(&(operator(Operator::RightParenthesis), ")")));
    assert_eq!(
        diagnostics[0],
        DiagnosticKind::NewlineInFormatSpecifier(InterpolatedKind::FString)
    );
    assert!(!diagnostics.contains(&DiagnosticKind::UnclosedBracket('(')));
}

#[test]
fn a_lone_closing_brace_in_an_f_string_is_reported_and_read_as_text_after() {
    let (tokens, diagnostics) = lexed("f\"a}b\"");
    assert_eq!(
        tokens[..5],
        [
            (f_start("f", Quotes::Double), "f\""),
            (FStringMiddle, "a"),
            (operator(Operator::RightBrace), "}"),
            (FStringMiddle, "b"),
            (FStringEnd, "\""),
        ]
    );
    assert_eq!(
        diagnostics,
        [DiagnosticKind::SingleClosingBrace(
            InterpolatedKind::FString
        )]
    );
}

#[test]
fn a_bracket_of_another_kind_inside_a_field_is_reported() {
    let (_, diagnostics) = lexed("f\"{a)}\"");
    let unmatched = DiagnosticKind::UnmatchedInInterpolation {
        kind: InterpolatedKind::FString,
        bracket: ')',
    };
    assert_eq!(diagnostics, [unmatched]);
}

#[test]
fn brackets_still_open_at_the_end_are_reported_innermost_and_the_line_ends() {
    let (tokens, diagnostics) = lexed("x = [(1,\n");
    assert_eq!(tokens[tokens.len() - 2..], [(Newline, ""), (EndOfFile, "")]);
    assert_eq!(diagnostics, [DiagnosticKind::UnclosedBracket('(')]);
}

#[test]
fn a_closing_bracket_without_its_opening_is_reported_and_kept() {
    let (tokens, diagnostics) = lexed("a)\n(]\n");
    assert_eq!(tokens[1], (operator(Operator::RightParenthesis), ")"));
    let mismatched = DiagnosticKind::MismatchedBracket {
        closing: ']',
        opening: '(',
        opening_line: None,
    };
    assert_eq!(
        diagnostics,
        [DiagnosticKind::UnmatchedBracket(')'), mismatched]
    );
}

#[test]
fn a_backslash_before_anything_but_a_newline_is_unknown() {
    let (tokens, diagnostics) = lexed("a \\ b\n");
    assert_eq!(tokens[..3], [(Name, "a"), (Unknown, "\\"), (Name, "b")]);
    assert_eq!(
        diagnostics,
        [DiagnosticKind::UnexpectedCharacterAfterLineContinuation]
    );
}

#[test]
fn incompatible_prefixes_are_reported_and_the_string_is_read() {
    let (tokens, diagnostics) = lexed("bf'x'");
    assert_eq!(tokens[0].1, "bf'");
    assert_eq!(
        diagnostics,
        [DiagnosticKind::IncompatiblePrefixes('b', 'f')]
    );
    let (tokens, diagnostics) = lexed("ub'x'");
    assert_eq!(tokens[0].1, "ub'x'");
    assert_eq!(
        diagnostics,
        [DiagnosticKind::IncompatiblePrefixes('u', 'b')]
    );
}

#[test]
fn bad_indentation_is_reported_and_lexing_goes_on() {
    let (tokens, diagnostics) = lexed("if a:\n    b\n  c\n");
    assert!(tokens.contains(&(Name, "c")));
    assert_eq!(diagnostics, [DiagnosticKind::InconsistentDedent]);
}

#[test]
fn a_literal_followed_by_a_keyword_warns_without_an_error() {
    let source = Source::new("x = 1if y else 2\n").expect("a source");
    let tokens = tokenize(&source);
    assert!(!tokens.has_errors());
    assert_eq!(
        tokens.diagnostics()[0].kind(),
        DiagnosticKind::LiteralFollowedByKeyword(LiteralForm::Decimal)
    );
    assert_eq!(tokens.diagnostics()[0].severity(), Severity::Warning);
}

#[test]
fn too_many_nested_f_strings_are_reported() {
    let depth = 150;
    let text = "f'{".repeat(depth) + &"}'".repeat(depth);
    let (_, diagnostics) = lexed(&text);
    assert!(diagnostics.contains(&DiagnosticKind::TooManyNestedInterpolatedStrings));
}

#[test]
fn the_lexer_is_an_iterator_that_ends_after_the_end_of_file() {
    let source = Source::new("x $").expect("a source");
    let mut lexer = Lexer::new(&source);
    let kinds: Vec<TokenKind> = lexer.by_ref().map(|token| token.kind()).collect();
    assert_eq!(kinds, [Name, Unknown, Newline, EndOfFile]);
    assert_eq!(lexer.next(), None);
    assert_eq!(lexer.diagnostics().len(), 1);
    assert_eq!(
        lexer.into_diagnostics()[0].kind(),
        DiagnosticKind::InvalidSyntax
    );
}

#[test]
fn tokens_give_up_their_parts() {
    let source = Source::new("$").expect("a source");
    let tokens: Tokens = tokenize(&source);
    assert!(tokens.has_errors());
    let (list, diagnostics) = tokens.into_parts();
    // `$`, the newline that ends its line, and the end of the file.
    assert_eq!((list.len(), diagnostics.len()), (3, 1));
}

#[test]
fn a_backslash_that_joins_no_lines_after_indentation_is_its_own_token() {
    let (tokens, diagnostics) = lexed("if x:\n  \\N\n");
    assert_eq!(tokens[4..7], [(Indent, "  "), (Unknown, "\\"), (Name, "N")]);
    assert_eq!(
        diagnostics,
        [DiagnosticKind::UnexpectedCharacterAfterLineContinuation]
    );
}

#[test]
fn a_decimal_literal_too_long_to_convert_is_refused_after_the_other_errors() {
    let long = "1".repeat(4301);
    let text = format!("x = {long}\ny = 0x\n");
    let (tokens, diagnostics) = lexed(&text);
    assert_eq!(
        tokens[2],
        (TokenKind::Number(NumberKind::Integer), long.as_str())
    );
    assert_eq!(
        diagnostics,
        [
            DiagnosticKind::InvalidLiteral(LiteralForm::Hexadecimal),
            DiagnosticKind::IntegerTooLong { digits: 4301 }
        ]
    );
}

#[test]
fn a_long_literal_is_refused_only_when_it_is_a_well_formed_decimal_integer() {
    let digits = "1".repeat(4301);
    for (text, expected) in [
        (
            format!("{digits}_\n"),
            vec![DiagnosticKind::InvalidLiteral(LiteralForm::Decimal)],
        ),
        (format!("0x{digits}\n"), vec![]),
        (format!("{digits}.5\n"), vec![]),
        (
            format!("x = {digits}if y else 2\n"),
            vec![
                DiagnosticKind::LiteralFollowedByKeyword(LiteralForm::Decimal),
                DiagnosticKind::IntegerTooLong { digits: 4301 },
            ],
        ),
    ] {
        let (_, diagnostics) = lexed(&text);
        assert_eq!(diagnostics, expected, "{}", text.len());
    }
}

#[test]
fn a_literal_is_decoded_only_where_it_can_hold_a_problem() {
    for text in ["r'\\q'\n", "rb'\\q'\n", "'abc'\n", "f'\\{{x}}'\n"] {
        let (_, diagnostics) = lexed(text);
        assert!(
            !diagnostics.iter().any(|kind| matches!(
                kind,
                DiagnosticKind::InvalidEscapeSequence(_) | DiagnosticKind::NonAsciiBytes
            )),
            "{text:?}: {diagnostics:?}"
        );
    }
    let (_, diagnostics) = lexed("'\\x4\n");
    assert_eq!(diagnostics.len(), 1);
    assert!(matches!(
        diagnostics[0],
        DiagnosticKind::UnterminatedString { .. }
    ));
}

#[test]
fn an_escape_error_follows_the_errors_of_the_tokenizer() {
    let (_, diagnostics) = lexed("x = b'\u{e9}'\ny = $\nz = '\\q'\n");
    assert_eq!(
        diagnostics,
        [
            DiagnosticKind::InvalidSyntax,
            DiagnosticKind::InvalidEscapeSequence('q'),
            DiagnosticKind::NonAsciiBytes
        ]
    );
}

#[test]
fn an_escape_warning_of_f_string_text_follows_the_warning_about_its_brace() {
    let (_, diagnostics) = lexed("x = f'\\q\\{1}'\n");
    assert_eq!(
        diagnostics,
        [
            DiagnosticKind::InvalidEscapeBeforeBrace('{'),
            DiagnosticKind::InvalidEscapeSequence('q')
        ]
    );
}

#[test]
fn the_text_of_the_tokens_is_a_line_each_with_cpython_s_name_offsets_and_quoted_text() {
    let source = Source::new("x = 'é\"\\\\'\n").expect("a source");
    assert_eq!(
        tokenize(&source).text(&source),
        "NAME 0..1 \"x\"\n\
         OP 2..3 \"=\"\n\
         STRING 4..11 \"'\\u{e9}\\u{22}\\u{5c}\\u{5c}'\"\n\
         NEWLINE 11..12 \"\\u{a}\"\n\
         ENDMARKER 12..12 \"\"\n"
    );
}

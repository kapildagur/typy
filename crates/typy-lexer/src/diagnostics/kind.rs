//! What a lexical diagnostic reports, and the message CPython gives for it.

use std::borrow::Cow;
use std::fmt;

use super::{DiagnosticClass, InterpolatedKind, LiteralForm};

/// What a diagnostic reports, with the values its message names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DiagnosticKind {
    /// A character that can start no token, such as `€` (LR 2.3).
    InvalidCharacter(char),
    /// A character that is neither printable nor allowed in a name, such as U+00A0.
    InvalidNonPrintableCharacter(char),
    /// `$`, `?` or a backquote outside a string or a comment.
    InvalidSyntax,
    /// A numeric literal followed by a letter, a digit out of place or a misplaced `_`.
    InvalidLiteral(LiteralForm),
    /// A numeric literal followed at once by a keyword, as in `1if`, which CPython still accepts.
    LiteralFollowedByKeyword(LiteralForm),
    /// A digit that its `0o` or `0b` literal cannot hold.
    InvalidDigit {
        /// The digit.
        digit: char,
        /// The form of the literal, octal or binary.
        form: LiteralForm,
    },
    /// A decimal integer that starts with `0` and holds another digit, such as `012`.
    LeadingZeros,
    /// A decimal integer of more digits than CPython converts, 4300 (NUM-04).
    IntegerTooLong {
        /// The number of digits, without underscores and leading zeros.
        digits: u32,
    },
    /// Two prefix letters that cannot be combined, such as `ub`.
    IncompatiblePrefixes(char, char),
    /// A string that a newline or the end of the input ends before its closing quote.
    UnterminatedString {
        /// The line where the string ended.
        detected_at_line: u32,
        /// Whether a backslash escaped what may have been meant as the closing quote.
        escaped_quote: bool,
    },
    /// A triple-quoted string that the end of the input ends before its closing quotes.
    UnterminatedTripleQuotedString {
        /// The line where the input ended.
        detected_at_line: u32,
    },
    /// An f-string or t-string that a newline or the end of the input ends before its quote.
    UnterminatedInterpolatedString {
        /// Whether the string is an f-string or a t-string.
        kind: InterpolatedKind,
        /// Whether its quotes are triple.
        triple_quoted: bool,
        /// The line where it ended.
        detected_at_line: u32,
    },
    /// A replacement field whose `{` is never closed before the string's quote.
    ExpectingClosingBrace {
        /// Whether the string is an f-string or a t-string.
        kind: InterpolatedKind,
        /// The line of the `{`, when it is not the line of the quote.
        opening_line: Option<u32>,
    },
    /// A `}` outside a replacement field that is not doubled.
    SingleClosingBrace(InterpolatedKind),
    /// A closing bracket in a replacement field with no opening bracket in that field.
    UnmatchedInInterpolation {
        /// Whether the string is an f-string or a t-string.
        kind: InterpolatedKind,
        /// The closing bracket.
        bracket: char,
    },
    /// A replacement field nested in format specifications three deep.
    ExpressionsNestedTooDeeply(InterpolatedKind),
    /// A newline in the format specification of a single-quoted f-string or t-string.
    NewlineInFormatSpecifier(InterpolatedKind),
    /// More than 149 f-strings and t-strings nested in one another.
    TooManyNestedInterpolatedStrings,
    /// `\{` or `\}` in an f-string or t-string that is not raw.
    InvalidEscapeBeforeBrace(char),
    /// A backslash before a character that starts no escape, such as `\q`, which CPython
    /// keeps as written; the first such escape of a literal is reported.
    InvalidEscapeSequence(char),
    /// An octal escape past `\377`, such as `\777`, by its value.
    InvalidOctalEscape(u16),
    /// An escape of a `str` literal that CPython's `unicodeescape` codec refuses.
    InvalidUnicodeEscape {
        /// What is wrong with the escape.
        problem: EscapeProblem,
        /// The byte offset of its backslash in CPython's view of the literal's text, in
        /// which each non-ASCII character is the ten bytes of a `\U` escape.
        start: u32,
        /// The offset after the last byte the codec read.
        end: u32,
    },
    /// A `\x` escape of a bytes literal without two hexadecimal digits.
    InvalidBytesHexEscape {
        /// The offset of its backslash in the literal's text.
        position: u32,
    },
    /// A character past U+007F in a bytes literal.
    NonAsciiBytes,
    /// A backslash followed by anything but a newline, outside a string.
    UnexpectedCharacterAfterLineContinuation,
    /// A backslash and a newline at the end of the input.
    UnexpectedEndOfFile,
    /// An opening bracket still open at the end of the input.
    UnclosedBracket(char),
    /// A closing bracket with no opening bracket.
    UnmatchedBracket(char),
    /// A closing bracket of another kind than the innermost opening one.
    MismatchedBracket {
        /// The closing bracket.
        closing: char,
        /// The innermost opening bracket.
        opening: char,
        /// The line of the opening bracket, when it is not the line of the closing one.
        opening_line: Option<u32>,
    },
    /// Brackets nested more than 200 deep.
    TooManyNestedBrackets,
    /// Blocks indented more than 99 levels deep.
    TooManyIndentationLevels,
    /// A dedent to a column that no enclosing block starts at.
    InconsistentDedent,
    /// Indentation whose meaning depends on how many spaces a tab is worth.
    InconsistentTabs,
}

impl DiagnosticKind {
    /// Returns the class CPython raises.
    #[must_use]
    pub const fn class(self) -> DiagnosticClass {
        match self {
            Self::LiteralFollowedByKeyword(_)
            | Self::InvalidEscapeBeforeBrace(_)
            | Self::InvalidEscapeSequence(_)
            | Self::InvalidOctalEscape(_) => DiagnosticClass::SyntaxWarning,
            Self::TooManyIndentationLevels | Self::InconsistentDedent => {
                DiagnosticClass::IndentationError
            }
            Self::InconsistentTabs => DiagnosticClass::TabError,
            _ => DiagnosticClass::SyntaxError,
        }
    }
}

impl fmt::Display for DiagnosticKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message: Cow<'static, str> = match *self {
            Self::InvalidCharacter(character) => format!(
                "invalid character '{character}' ({})",
                code_point(character)
            )
            .into(),
            Self::InvalidNonPrintableCharacter(character) => {
                format!("invalid non-printable character {}", code_point(character)).into()
            }
            Self::InvalidSyntax => "invalid syntax".into(),
            Self::InvalidLiteral(form) | Self::LiteralFollowedByKeyword(form) => {
                format!("invalid {} literal", form.word()).into()
            }
            Self::InvalidDigit { digit, form } => {
                format!("invalid digit '{digit}' in {} literal", form.word()).into()
            }
            Self::LeadingZeros => LEADING_ZEROS.into(),
            Self::IntegerTooLong { digits } => integer_too_long(digits).into(),
            Self::IncompatiblePrefixes(first, second) => {
                format!("'{first}' and '{second}' prefixes are incompatible").into()
            }
            Self::UnterminatedString {
                detected_at_line,
                escaped_quote,
            } => unterminated_string(detected_at_line, escaped_quote).into(),
            Self::UnterminatedTripleQuotedString { detected_at_line } => format!(
                "unterminated triple-quoted string literal (detected at line {detected_at_line})"
            )
            .into(),
            Self::UnterminatedInterpolatedString {
                kind,
                triple_quoted,
                detected_at_line,
            } => unterminated_interpolated_string(kind, triple_quoted, detected_at_line).into(),
            Self::ExpectingClosingBrace { kind, opening_line } => {
                expecting_closing_brace(kind, opening_line).into()
            }
            Self::SingleClosingBrace(kind) => {
                format!("{}-string: single '}}' is not allowed", kind.letter()).into()
            }
            Self::UnmatchedInInterpolation { kind, bracket } => {
                format!("{}-string: unmatched '{bracket}'", kind.letter()).into()
            }
            Self::ExpressionsNestedTooDeeply(kind) => {
                format!("{}-string: expressions nested too deeply", kind.letter()).into()
            }
            Self::NewlineInFormatSpecifier(kind) => newline_in_format_specifier(kind).into(),
            Self::TooManyNestedInterpolatedStrings => {
                "too many nested f-strings or t-strings".into()
            }
            Self::InvalidEscapeBeforeBrace(character) | Self::InvalidEscapeSequence(character) => {
                invalid_escape(character).into()
            }
            Self::InvalidOctalEscape(value) => invalid_octal_escape(value).into(),
            Self::InvalidUnicodeEscape {
                problem,
                start,
                end,
            } => format!(
                "(unicode error) 'unicodeescape' codec can't decode bytes in position {start}-{}: {}",
                end.saturating_sub(1),
                problem.reason()
            )
            .into(),
            Self::InvalidBytesHexEscape { position } => {
                format!("(value error) invalid \\x escape at position {position}").into()
            }
            Self::NonAsciiBytes => "bytes can only contain ASCII literal characters".into(),
            Self::UnexpectedCharacterAfterLineContinuation => {
                "unexpected character after line continuation character".into()
            }
            Self::UnexpectedEndOfFile => "unexpected EOF while parsing".into(),
            Self::UnclosedBracket(bracket) => format!("'{bracket}' was never closed").into(),
            Self::UnmatchedBracket(bracket) => format!("unmatched '{bracket}'").into(),
            Self::MismatchedBracket {
                closing,
                opening,
                opening_line,
            } => mismatched_bracket(closing, opening, opening_line).into(),
            Self::TooManyNestedBrackets => "too many nested parentheses".into(),
            Self::TooManyIndentationLevels => "too many levels of indentation".into(),
            Self::InconsistentDedent => {
                "unindent does not match any outer indentation level".into()
            }
            Self::InconsistentTabs => "inconsistent use of tabs and spaces in indentation".into(),
        };
        formatter.write_str(&message)
    }
}

const LEADING_ZEROS: &str = "leading zeros in decimal integer literals are not permitted; \
                             use an 0o prefix for octal integers";

/// The most decimal digits CPython converts to an integer, `sys.int_info.default_max_str_digits`.
pub(crate) const MAX_DECIMAL_DIGITS: u32 = 4300;

fn integer_too_long(digits: u32) -> String {
    format!(
        "Exceeds the limit ({MAX_DECIMAL_DIGITS} digits) for integer string conversion: value has \
         {digits} digits; use sys.set_int_max_str_digits() to increase the limit - Consider \
         hexadecimal for huge integer literals to avoid decimal conversion limits."
    )
}

fn code_point(character: char) -> String {
    format!("U+{:04X}", u32::from(character))
}

fn unterminated_string(detected_at_line: u32, escaped_quote: bool) -> String {
    let hint = if escaped_quote {
        "; perhaps you escaped the end quote?"
    } else {
        ""
    };
    format!("unterminated string literal (detected at line {detected_at_line}){hint}")
}

fn unterminated_interpolated_string(
    kind: InterpolatedKind,
    triple_quoted: bool,
    detected_at_line: u32,
) -> String {
    let triple = if triple_quoted { "triple-quoted " } else { "" };
    let letter = kind.letter();
    format!("unterminated {triple}{letter}-string literal (detected at line {detected_at_line})")
}

fn expecting_closing_brace(kind: InterpolatedKind, opening_line: Option<u32>) -> String {
    let opening = opening_line.map(|line| format!(" to close '{{' on line {line}"));
    format!(
        "{}-string: expecting '}}'{}",
        kind.letter(),
        opening.unwrap_or_default()
    )
}

fn newline_in_format_specifier(kind: InterpolatedKind) -> String {
    let letter = kind.letter();
    format!(
        "{letter}-string: newlines are not allowed in format specifiers \
         for single quoted {letter}-strings"
    )
}

fn invalid_escape(character: char) -> String {
    format!(
        "\"\\{character}\" is an invalid escape sequence. Such sequences will not work in the \
         future. Did you mean \"\\\\{character}\"? A raw string is also an option."
    )
}

fn invalid_octal_escape(value: u16) -> String {
    format!(
        "\"\\{value:o}\" is an invalid octal escape sequence. Such sequences will not work in \
         the future. Did you mean \"\\\\{value:o}\"? A raw string is also an option."
    )
}

/// What makes an escape of a `str` literal one CPython's `unicodeescape` codec refuses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum EscapeProblem {
    /// A `\x`, `\u` or `\U` escape, by its letter, with too few hexadecimal digits.
    Truncated(char),
    /// A `\u` or `\U` escape of a code point past U+10FFFF.
    IllegalCharacter,
    /// A `\N` without a name in braces.
    MalformedName,
    /// A `\N{...}` of a name that is no character's.
    UnknownName,
}

impl EscapeProblem {
    /// Returns the reason CPython's codec gives.
    fn reason(self) -> String {
        match self {
            Self::Truncated(letter) => {
                let digits = match letter {
                    'x' => 2,
                    'u' => 4,
                    _ => 8,
                };
                format!("truncated \\{letter}{} escape", "X".repeat(digits))
            }
            Self::IllegalCharacter => "illegal Unicode character".to_owned(),
            Self::MalformedName => "malformed \\N character escape".to_owned(),
            Self::UnknownName => "unknown Unicode character name".to_owned(),
        }
    }
}

fn mismatched_bracket(closing: char, opening: char, opening_line: Option<u32>) -> String {
    let line = opening_line.map(|line| format!(" on line {line}"));
    format!(
        "closing parenthesis '{closing}' does not match opening parenthesis '{opening}'{}",
        line.unwrap_or_default()
    )
}

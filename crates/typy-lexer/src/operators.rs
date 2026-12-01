//! Operators and delimiters (LR 2.7), read by the longest match.

#[cfg(test)]
mod tests;

use crate::source::Cursor;

/// The groups the Language Reference sorts operators and delimiters into (LR 2.7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OperatorGroup {
    /// `+ - * ** / // %`.
    Arithmetic,
    /// `& | ^ ~ << >>`.
    Bitwise,
    /// `< > <= >= == !=`.
    Comparison,
    /// The augmented assignments, such as `+=`, and `:=`.
    Assignment,
    /// `( ) [ ] { }`.
    EnclosingDelimiter,
    /// `, : ! ; = ->`.
    OtherDelimiter,
    /// `. @ ...`.
    Other,
}

/// An operator or delimiter: the tokens CPython's `tokenize` reports as `OP`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Operator {
    /// `+`
    Plus,
    /// `-`
    Minus,
    /// `*`
    Star,
    /// `**`
    DoubleStar,
    /// `/`
    Slash,
    /// `//`
    DoubleSlash,
    /// `%`
    Percent,
    /// `&`
    Ampersand,
    /// `|`
    VerticalBar,
    /// `^`
    Circumflex,
    /// `~`
    Tilde,
    /// `<<`
    LeftShift,
    /// `>>`
    RightShift,
    /// `<`
    Less,
    /// `>`
    Greater,
    /// `<=`
    LessEqual,
    /// `>=`
    GreaterEqual,
    /// `==`
    EqualEqual,
    /// `!=`
    NotEqual,
    /// `+=`
    PlusEqual,
    /// `-=`
    MinusEqual,
    /// `*=`
    StarEqual,
    /// `**=`
    DoubleStarEqual,
    /// `/=`
    SlashEqual,
    /// `//=`
    DoubleSlashEqual,
    /// `%=`
    PercentEqual,
    /// `&=`
    AmpersandEqual,
    /// `|=`
    VerticalBarEqual,
    /// `^=`
    CircumflexEqual,
    /// `<<=`
    LeftShiftEqual,
    /// `>>=`
    RightShiftEqual,
    /// `@=`
    AtEqual,
    /// `:=`
    ColonEqual,
    /// `(`
    LeftParenthesis,
    /// `)`
    RightParenthesis,
    /// `[`
    LeftBracket,
    /// `]`
    RightBracket,
    /// `{`
    LeftBrace,
    /// `}`
    RightBrace,
    /// `,`
    Comma,
    /// `:`
    Colon,
    /// `!`, before the conversion of a replacement field.
    Exclamation,
    /// `;`
    Semicolon,
    /// `=`
    Equal,
    /// `->`
    Arrow,
    /// `.`
    Dot,
    /// `@`
    At,
    /// `...`
    Ellipsis,
}

impl Operator {
    /// Every operator, in the order of the reference's groups.
    pub const ALL: [Self; 48] = [
        Self::Plus,
        Self::Minus,
        Self::Star,
        Self::DoubleStar,
        Self::Slash,
        Self::DoubleSlash,
        Self::Percent,
        Self::Ampersand,
        Self::VerticalBar,
        Self::Circumflex,
        Self::Tilde,
        Self::LeftShift,
        Self::RightShift,
        Self::Less,
        Self::Greater,
        Self::LessEqual,
        Self::GreaterEqual,
        Self::EqualEqual,
        Self::NotEqual,
        Self::PlusEqual,
        Self::MinusEqual,
        Self::StarEqual,
        Self::DoubleStarEqual,
        Self::SlashEqual,
        Self::DoubleSlashEqual,
        Self::PercentEqual,
        Self::AmpersandEqual,
        Self::VerticalBarEqual,
        Self::CircumflexEqual,
        Self::LeftShiftEqual,
        Self::RightShiftEqual,
        Self::AtEqual,
        Self::ColonEqual,
        Self::LeftParenthesis,
        Self::RightParenthesis,
        Self::LeftBracket,
        Self::RightBracket,
        Self::LeftBrace,
        Self::RightBrace,
        Self::Comma,
        Self::Colon,
        Self::Exclamation,
        Self::Semicolon,
        Self::Equal,
        Self::Arrow,
        Self::Dot,
        Self::At,
        Self::Ellipsis,
    ];

    /// Returns the text of the operator, such as `+=`.
    #[must_use]
    pub const fn text(self) -> &'static str {
        match self {
            Self::Plus => "+",
            Self::Minus => "-",
            Self::Star => "*",
            Self::DoubleStar => "**",
            Self::Slash => "/",
            Self::DoubleSlash => "//",
            Self::Percent => "%",
            Self::Ampersand => "&",
            Self::VerticalBar => "|",
            Self::Circumflex => "^",
            Self::Tilde => "~",
            Self::LeftShift => "<<",
            Self::RightShift => ">>",
            Self::Less => "<",
            Self::Greater => ">",
            Self::LessEqual => "<=",
            Self::GreaterEqual => ">=",
            Self::EqualEqual => "==",
            Self::NotEqual => "!=",
            Self::PlusEqual => "+=",
            Self::MinusEqual => "-=",
            Self::StarEqual => "*=",
            Self::DoubleStarEqual => "**=",
            Self::SlashEqual => "/=",
            Self::DoubleSlashEqual => "//=",
            Self::PercentEqual => "%=",
            Self::AmpersandEqual => "&=",
            Self::VerticalBarEqual => "|=",
            Self::CircumflexEqual => "^=",
            Self::LeftShiftEqual => "<<=",
            Self::RightShiftEqual => ">>=",
            Self::AtEqual => "@=",
            Self::ColonEqual => ":=",
            Self::LeftParenthesis => "(",
            Self::RightParenthesis => ")",
            Self::LeftBracket => "[",
            Self::RightBracket => "]",
            Self::LeftBrace => "{",
            Self::RightBrace => "}",
            Self::Comma => ",",
            Self::Colon => ":",
            Self::Exclamation => "!",
            Self::Semicolon => ";",
            Self::Equal => "=",
            Self::Arrow => "->",
            Self::Dot => ".",
            Self::At => "@",
            Self::Ellipsis => "...",
        }
    }

    /// Returns the group the Language Reference puts the operator in.
    #[must_use]
    pub const fn group(self) -> OperatorGroup {
        match self {
            Self::Plus
            | Self::Minus
            | Self::Star
            | Self::DoubleStar
            | Self::Slash
            | Self::DoubleSlash
            | Self::Percent => OperatorGroup::Arithmetic,
            Self::Ampersand
            | Self::VerticalBar
            | Self::Circumflex
            | Self::Tilde
            | Self::LeftShift
            | Self::RightShift => OperatorGroup::Bitwise,
            Self::Less
            | Self::Greater
            | Self::LessEqual
            | Self::GreaterEqual
            | Self::EqualEqual
            | Self::NotEqual => OperatorGroup::Comparison,
            Self::PlusEqual
            | Self::MinusEqual
            | Self::StarEqual
            | Self::DoubleStarEqual
            | Self::SlashEqual
            | Self::DoubleSlashEqual
            | Self::PercentEqual
            | Self::AmpersandEqual
            | Self::VerticalBarEqual
            | Self::CircumflexEqual
            | Self::LeftShiftEqual
            | Self::RightShiftEqual
            | Self::AtEqual
            | Self::ColonEqual => OperatorGroup::Assignment,
            Self::LeftParenthesis
            | Self::RightParenthesis
            | Self::LeftBracket
            | Self::RightBracket
            | Self::LeftBrace
            | Self::RightBrace => OperatorGroup::EnclosingDelimiter,
            Self::Comma
            | Self::Colon
            | Self::Exclamation
            | Self::Semicolon
            | Self::Equal
            | Self::Arrow => OperatorGroup::OtherDelimiter,
            Self::Dot | Self::At | Self::Ellipsis => OperatorGroup::Other,
        }
    }

    /// Returns the operator whose text is `text`.
    #[must_use]
    pub fn from_text(text: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|operator| operator.text() == text)
    }

    /// Returns the bracket that closes this opening bracket.
    #[must_use]
    pub const fn closing_bracket(self) -> Option<Self> {
        match self {
            Self::LeftParenthesis => Some(Self::RightParenthesis),
            Self::LeftBracket => Some(Self::RightBracket),
            Self::LeftBrace => Some(Self::RightBrace),
            _ => None,
        }
    }
}

/// Reads the longest operator at the cursor; `<>` is two operators, as in CPython.
pub(crate) fn scan(cursor: &mut Cursor<'_>) -> Option<Operator> {
    let operator = longest(cursor.rest().as_bytes())?;
    for _ in 0..operator.text().len() {
        cursor.bump();
    }
    Some(operator)
}

/// Returns the longest operator `bytes` start with.
fn longest(bytes: &[u8]) -> Option<Operator> {
    use Operator as O;
    let at = |index: usize| bytes.get(index).copied();
    let equal_follows = at(1) == Some(b'=');
    let pick =
        |with_equal: Operator, alone: Operator| if equal_follows { with_equal } else { alone };
    let operator = match at(0)? {
        b'+' => pick(O::PlusEqual, O::Plus),
        b'-' if at(1) == Some(b'>') => O::Arrow,
        b'-' => pick(O::MinusEqual, O::Minus),
        b'*' if at(1) == Some(b'*') => {
            if at(2) == Some(b'=') {
                O::DoubleStarEqual
            } else {
                O::DoubleStar
            }
        }
        b'*' => pick(O::StarEqual, O::Star),
        b'/' if at(1) == Some(b'/') => {
            if at(2) == Some(b'=') {
                O::DoubleSlashEqual
            } else {
                O::DoubleSlash
            }
        }
        b'/' => pick(O::SlashEqual, O::Slash),
        b'%' => pick(O::PercentEqual, O::Percent),
        b'&' => pick(O::AmpersandEqual, O::Ampersand),
        b'|' => pick(O::VerticalBarEqual, O::VerticalBar),
        b'^' => pick(O::CircumflexEqual, O::Circumflex),
        b'~' => O::Tilde,
        b'<' if at(1) == Some(b'<') => {
            if at(2) == Some(b'=') {
                O::LeftShiftEqual
            } else {
                O::LeftShift
            }
        }
        b'<' => pick(O::LessEqual, O::Less),
        b'>' if at(1) == Some(b'>') => {
            if at(2) == Some(b'=') {
                O::RightShiftEqual
            } else {
                O::RightShift
            }
        }
        b'>' => pick(O::GreaterEqual, O::Greater),
        b'=' => pick(O::EqualEqual, O::Equal),
        b'!' => pick(O::NotEqual, O::Exclamation),
        b'@' => pick(O::AtEqual, O::At),
        b':' => pick(O::ColonEqual, O::Colon),
        b'(' => O::LeftParenthesis,
        b')' => O::RightParenthesis,
        b'[' => O::LeftBracket,
        b']' => O::RightBracket,
        b'{' => O::LeftBrace,
        b'}' => O::RightBrace,
        b',' => O::Comma,
        b';' => O::Semicolon,
        b'.' if at(1) == Some(b'.') && at(2) == Some(b'.') => O::Ellipsis,
        b'.' => O::Dot,
        _ => return None,
    };
    Some(operator)
}

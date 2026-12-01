//! Names: identifiers, keywords and soft keywords (LR 2.3).

mod normalization;
mod normalization_tables;
mod unicode_tables;

#[cfg(test)]
mod tests;

pub use normalization::normalize_name;

use crate::diagnostics::DiagnosticKind;
use crate::source::Cursor;

/// A word reserved by the language, which cannot be an identifier (LR 2.3.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Keyword {
    /// `False`
    False,
    /// `None`
    None,
    /// `True`
    True,
    /// `and`
    And,
    /// `as`
    As,
    /// `assert`
    Assert,
    /// `async`
    Async,
    /// `await`
    Await,
    /// `break`
    Break,
    /// `class`
    Class,
    /// `continue`
    Continue,
    /// `def`
    Def,
    /// `del`
    Del,
    /// `elif`
    Elif,
    /// `else`
    Else,
    /// `except`
    Except,
    /// `finally`
    Finally,
    /// `for`
    For,
    /// `from`
    From,
    /// `global`
    Global,
    /// `if`
    If,
    /// `import`
    Import,
    /// `in`
    In,
    /// `is`
    Is,
    /// `lambda`
    Lambda,
    /// `nonlocal`
    Nonlocal,
    /// `not`
    Not,
    /// `or`
    Or,
    /// `pass`
    Pass,
    /// `raise`
    Raise,
    /// `return`
    Return,
    /// `try`
    Try,
    /// `while`
    While,
    /// `with`
    With,
    /// `yield`
    Yield,
}

impl Keyword {
    /// Every keyword, in the order of the Language Reference's list.
    pub const ALL: [Self; 35] = [
        Self::False,
        Self::None,
        Self::True,
        Self::And,
        Self::As,
        Self::Assert,
        Self::Async,
        Self::Await,
        Self::Break,
        Self::Class,
        Self::Continue,
        Self::Def,
        Self::Del,
        Self::Elif,
        Self::Else,
        Self::Except,
        Self::Finally,
        Self::For,
        Self::From,
        Self::Global,
        Self::If,
        Self::Import,
        Self::In,
        Self::Is,
        Self::Lambda,
        Self::Nonlocal,
        Self::Not,
        Self::Or,
        Self::Pass,
        Self::Raise,
        Self::Return,
        Self::Try,
        Self::While,
        Self::With,
        Self::Yield,
    ];

    /// Returns the keyword as it is spelled.
    #[must_use]
    pub const fn text(self) -> &'static str {
        match self {
            Self::False => "False",
            Self::None => "None",
            Self::True => "True",
            Self::And => "and",
            Self::As => "as",
            Self::Assert => "assert",
            Self::Async => "async",
            Self::Await => "await",
            Self::Break => "break",
            Self::Class => "class",
            Self::Continue => "continue",
            Self::Def => "def",
            Self::Del => "del",
            Self::Elif => "elif",
            Self::Else => "else",
            Self::Except => "except",
            Self::Finally => "finally",
            Self::For => "for",
            Self::From => "from",
            Self::Global => "global",
            Self::If => "if",
            Self::Import => "import",
            Self::In => "in",
            Self::Is => "is",
            Self::Lambda => "lambda",
            Self::Nonlocal => "nonlocal",
            Self::Not => "not",
            Self::Or => "or",
            Self::Pass => "pass",
            Self::Raise => "raise",
            Self::Return => "return",
            Self::Try => "try",
            Self::While => "while",
            Self::With => "with",
            Self::Yield => "yield",
        }
    }

    /// Returns the keyword spelled `name`; keywords are ASCII and case-sensitive.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        let keyword = match name {
            "False" => Self::False,
            "None" => Self::None,
            "True" => Self::True,
            "and" => Self::And,
            "as" => Self::As,
            "assert" => Self::Assert,
            "async" => Self::Async,
            "await" => Self::Await,
            "break" => Self::Break,
            "class" => Self::Class,
            "continue" => Self::Continue,
            "def" => Self::Def,
            "del" => Self::Del,
            "elif" => Self::Elif,
            "else" => Self::Else,
            "except" => Self::Except,
            "finally" => Self::Finally,
            "for" => Self::For,
            "from" => Self::From,
            "global" => Self::Global,
            "if" => Self::If,
            "import" => Self::Import,
            "in" => Self::In,
            "is" => Self::Is,
            "lambda" => Self::Lambda,
            "nonlocal" => Self::Nonlocal,
            "not" => Self::Not,
            "or" => Self::Or,
            "pass" => Self::Pass,
            "raise" => Self::Raise,
            "return" => Self::Return,
            "try" => Self::Try,
            "while" => Self::While,
            "with" => Self::With,
            "yield" => Self::Yield,
            _ => return None,
        };
        Some(keyword)
    }
}

/// A name that is a keyword only where the grammar expects one (LR 2.3.2); its token is a
/// `TokenKind::Name`, as in CPython.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SoftKeyword {
    /// `match`, which starts a `match` statement.
    Match,
    /// `case`, in a `match` statement.
    Case,
    /// `_`, the wildcard pattern of a `case`.
    Underscore,
    /// `type`, which starts a `type` statement.
    Type,
    /// `lazy`, before an `import` statement (Python 3.15, PEP 810).
    Lazy,
}

impl SoftKeyword {
    /// Every soft keyword.
    pub const ALL: [Self; 5] = [
        Self::Match,
        Self::Case,
        Self::Underscore,
        Self::Type,
        Self::Lazy,
    ];

    /// Returns the soft keyword as it is spelled.
    #[must_use]
    pub const fn text(self) -> &'static str {
        match self {
            Self::Match => "match",
            Self::Case => "case",
            Self::Underscore => "_",
            Self::Type => "type",
            Self::Lazy => "lazy",
        }
    }

    /// Returns the soft keyword spelled `name`.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|keyword| keyword.text() == name)
    }
}

/// What reading a name found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ScannedName {
    /// A name, with the keyword it spells, if any.
    Valid(Option<Keyword>),
    /// A name, possibly empty, ended by a character no name may hold, which the cursor
    /// stands on; the diagnostic reports that character.
    EndedByInvalid {
        /// Whether a valid name came before the character.
        has_name: bool,
        /// The diagnostic for the character.
        diagnostic: DiagnosticKind,
    },
}

/// Returns whether `character` can start a name or a prefixed string; a non-ASCII character
/// is checked afterwards, as in CPython.
pub(crate) fn is_name_start(character: char) -> bool {
    character.is_ascii_alphabetic() || character == '_' || !character.is_ascii()
}

/// Reads a name up to the first character CPython rejects in it, and its keyword, if any; the
/// cursor stands on a character `is_name_start` accepts.
pub(crate) fn scan(cursor: &mut Cursor<'_>) -> ScannedName {
    let start = cursor.position();
    let mut ascii = true;
    loop {
        cursor.eat_ascii_while(|byte| byte.is_ascii_alphanumeric() || byte == b'_');
        let character = cursor.first();
        if character.is_ascii() {
            break;
        }
        let first = cursor.position() == start;
        let allowed = if first {
            is_non_ascii_name_start(character)
        } else {
            is_non_ascii_name_continue(character)
        };
        if !allowed {
            return ScannedName::EndedByInvalid {
                has_name: !first,
                diagnostic: invalid_character(character),
            };
        }
        ascii = false;
        cursor.bump();
    }
    let keyword = if ascii {
        Keyword::from_name(cursor.text_from(start))
    } else {
        None
    };
    ScannedName::Valid(keyword)
}

/// Returns the diagnostic for a character that can appear in no token.
pub(crate) fn invalid_character(character: char) -> DiagnosticKind {
    if is_printable(character) {
        DiagnosticKind::InvalidCharacter(character)
    } else {
        DiagnosticKind::InvalidNonPrintableCharacter(character)
    }
}

/// Returns whether CPython prints `character` as it is in a message.
pub(crate) fn is_printable(character: char) -> bool {
    if character.is_ascii() {
        return matches!(character, ' '..='~');
    }
    contains(unicode_tables::PRINTABLE, character)
}

fn is_non_ascii_name_start(character: char) -> bool {
    contains(unicode_tables::NAME_START, character)
}

fn is_non_ascii_name_continue(character: char) -> bool {
    contains(unicode_tables::NAME_CONTINUE, character)
}

/// Returns whether `character` falls in one of the sorted, inclusive `ranges`.
fn contains(ranges: &[(u32, u32)], character: char) -> bool {
    let code_point = u32::from(character);
    let index = ranges.partition_point(|&(_, high)| high < code_point);
    ranges.get(index).is_some_and(|&(low, _)| low <= code_point)
}

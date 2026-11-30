//! Comments, including the type comments of typed Python (LR 2.1.3, PEP 484).

#[cfg(test)]
mod tests;

use crate::source::Cursor;

/// What a comment holds, as CPython's tokenizer tells them apart when it reads type comments.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CommentKind {
    /// Any other comment.
    Plain,
    /// A type comment, such as `# type: list[int]`, which annotates the line it ends.
    Type,
    /// A `# type: ignore` comment, which may name the errors it ignores: `# type: ignore[misc]`.
    TypeIgnore,
}

impl CommentKind {
    /// Returns the kind of `comment`, which starts with `#`, and the text CPython's token
    /// holds: a type comment's annotation, what follows `ignore`, or the whole comment.
    ///
    /// A type comment starts with `#`, `type` and `:`, with any spaces and tabs before
    /// `type` and after `:`. It is a type ignore when `ignore` follows, then the end of the
    /// comment or an ASCII character that is not a letter or a digit.
    #[must_use]
    pub fn classify(comment: &str) -> (Self, &str) {
        let Some(annotation) = comment
            .strip_prefix('#')
            .map(|rest| rest.trim_start_matches([' ', '\t']))
            .and_then(|rest| rest.strip_prefix("type:"))
            .map(|rest| rest.trim_start_matches([' ', '\t']))
        else {
            return (Self::Plain, comment);
        };
        if let Some(after) = annotation.strip_prefix("ignore") {
            let ends_word = after
                .chars()
                .next()
                .is_none_or(|next| next.is_ascii() && !next.is_ascii_alphanumeric());
            if ends_word {
                return (Self::TypeIgnore, after);
            }
        }
        (Self::Type, annotation)
    }
}

/// Reads a comment at the cursor, which stands on `#`, up to the end of its line.
pub(crate) fn scan(cursor: &mut Cursor<'_>) -> CommentKind {
    let start = cursor.position();
    cursor.eat_line();
    CommentKind::classify(cursor.text_from(start)).0
}

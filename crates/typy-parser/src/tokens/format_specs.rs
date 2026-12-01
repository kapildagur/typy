//! The empty middle token CPython's tokenizer gives where a format spec reaches its `}`.
//!
//! In a format spec, CPython's tokenizer reads literal text up to the next `{` or `}`. At a
//! `}` with no text since the `:` that started the spec, or since a nested field closed, it
//! gives an empty `FSTRING_MIDDLE` or `TSTRING_MIDDLE`, as in `f'{x:}'` and `f'{x:{y}}'`.
//! The tree drops it, as `_PyPegen_setup_full_format_spec` drops empty text, but a rule can
//! look for it: `f'{lambda x:}'` is refused for its lambda.

use typy_lexer::{Operator, Span, Token, TokenKind};

/// What the tokens read so far are inside, innermost last.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Frame {
    /// The literal text of an f-string or a t-string, whose middle tokens are of `middle`.
    Text { middle: TokenKind },
    /// A replacement field: the kind of its string's middle tokens, the brackets open in its
    /// expression, and its format spec.
    Field {
        middle: TokenKind,
        brackets: u32,
        spec: Spec,
    },
}

/// Where a replacement field is in its format spec.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Spec {
    /// The field has no format spec yet: its tokens are its expression's.
    None,
    /// No text since the spec started or since a nested field in it closed.
    Empty,
    /// Text since then.
    Text,
}

/// Follows the f-strings and t-strings of a token stream to find each empty middle token.
#[derive(Debug, Default)]
pub(super) struct FormatSpecs {
    frames: Vec<Frame>,
}

impl FormatSpecs {
    /// Reads `token`, the next token, and returns the empty middle token CPython's tokenizer
    /// gives before it, if any.
    pub(super) fn before(&mut self, token: Token) -> Option<Token> {
        match token.kind() {
            TokenKind::FStringStart(..) => self.push_text(TokenKind::FStringMiddle),
            TokenKind::TStringStart(..) => self.push_text(TokenKind::TStringMiddle),
            TokenKind::FStringEnd | TokenKind::TStringEnd => {
                if matches!(self.frames.last(), Some(Frame::Text { .. })) {
                    self.frames.pop();
                }
            }
            TokenKind::FStringMiddle | TokenKind::TStringMiddle => self.set_spec(Spec::Text),
            TokenKind::Operator(operator) => return self.operator(operator, token.span()),
            _ => {}
        }
        None
    }

    fn push_text(&mut self, middle: TokenKind) {
        self.frames.push(Frame::Text { middle });
    }

    /// Sets the format spec of the innermost field, if it has started one.
    fn set_spec(&mut self, to: Spec) {
        if let Some(Frame::Field { spec, .. }) = self.frames.last_mut()
            && *spec != Spec::None
        {
            *spec = to;
        }
    }

    fn operator(&mut self, operator: Operator, span: Span) -> Option<Token> {
        let &frame = self.frames.last()?;
        match (frame, operator) {
            // A `{` in literal text or in a format spec opens a field.
            (
                Frame::Text { middle }
                | Frame::Field {
                    middle,
                    spec: Spec::Empty | Spec::Text,
                    ..
                },
                Operator::LeftBrace,
            ) => self.frames.push(Frame::Field {
                middle,
                brackets: 0,
                spec: Spec::None,
            }),
            (
                Frame::Field {
                    middle,
                    brackets: 0,
                    spec,
                },
                Operator::RightBrace,
            ) => {
                self.frames.pop();
                // The field closed is nested in a format spec, which has no text since.
                self.set_spec(Spec::Empty);
                return (spec == Spec::Empty)
                    .then(|| Token::new(middle, Span::empty(span.start())));
            }
            (
                Frame::Field {
                    brackets: 0,
                    spec: Spec::None,
                    ..
                },
                Operator::Colon,
            ) => self.set_innermost(|_, spec| *spec = Spec::Empty),
            (
                Frame::Field {
                    spec: Spec::None, ..
                },
                _,
            ) => {
                if operator.closing_bracket().is_some() {
                    self.set_innermost(|brackets, _| *brackets = brackets.saturating_add(1));
                } else if matches!(
                    operator,
                    Operator::RightParenthesis | Operator::RightBracket | Operator::RightBrace
                ) {
                    self.set_innermost(|brackets, _| *brackets = brackets.saturating_sub(1));
                }
            }
            _ => {}
        }
        None
    }

    /// Changes the brackets and the spec of the innermost frame, a field.
    fn set_innermost(&mut self, change: impl FnOnce(&mut u32, &mut Spec)) {
        if let Some(Frame::Field { brackets, spec, .. }) = self.frames.last_mut() {
            change(brackets, spec);
        }
    }
}

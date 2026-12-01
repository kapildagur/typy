//! The errors the actions raise, each placed as CPython's macro of the same name places it.

use typy_lexer::{Diagnostic, DiagnosticClass, Span};

use super::{Located, get_last_comprehension_item, span_between};
use crate::ast;
use crate::engine::Parser;
use crate::errors::ErrorClass;

/// Which targets an invalid one was found among: CPython's `TARGETS_TYPE`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TargetsType {
    /// The targets of an assignment or a `with` item.
    Star,
    /// The targets of a `del` statement.
    Del,
    /// The targets of a `for` loop or a comprehension.
    For,
}

impl<Memo> Parser<'_, Memo> {
    /// `RAISE_SYNTAX_ERROR`: an error at the furthest token read.
    pub(crate) fn raise_syntax_error<T>(&mut self, message: impl Into<String>) -> Option<T> {
        let span = self.error_span(self.furthest());
        self.raise(message, span);
        None
    }

    /// `RAISE_INDENTATION_ERROR`: an `IndentationError` at the furthest token read.
    pub(crate) fn raise_indentation_error<T>(&mut self, message: impl Into<String>) -> Option<T> {
        let span = self.error_span(self.furthest());
        self.raise_class(ErrorClass::IndentationError, message, span);
        None
    }

    /// `RAISE_SYNTAX_ERROR_ON_NEXT_TOKEN`: an error at the token after the last one read.
    pub(crate) fn raise_on_next_token<T>(&mut self, message: impl Into<String>) -> Option<T> {
        let span = self.error_span(self.mark());
        self.raise(message, span);
        None
    }

    /// `RAISE_SYNTAX_ERROR_KNOWN_LOCATION`: an error at `node`.
    pub(crate) fn raise_known_location<T>(
        &mut self,
        node: &impl Located,
        message: impl Into<String>,
    ) -> Option<T> {
        self.raise(message, node.span());
        None
    }

    /// `RAISE_SYNTAX_ERROR_KNOWN_RANGE`: an error from the start of `first` to the end of
    /// `last`.
    pub(crate) fn raise_known_range<T>(
        &mut self,
        first: &impl Located,
        last: &impl Located,
        message: impl Into<String>,
    ) -> Option<T> {
        self.raise(message, span_between(first, last));
        None
    }

    /// `RAISE_SYNTAX_ERROR_STARTING_FROM`: an error from the start of `node` to where
    /// CPython's tokenizer stands, after the furthest token read. CPython counts that end
    /// one column short of a token's end, so it ends at the last character before it.
    pub(crate) fn raise_starting_from<T>(
        &mut self,
        node: &impl Located,
        message: impl Into<String>,
    ) -> Option<T> {
        let standing = self.token_at(self.furthest()).span().end() as usize;
        let end = self.source()[..standing]
            .char_indices()
            .next_back()
            .map_or(0, |(index, _)| index);
        let start = node.span().start();
        let end = u32::try_from(end).unwrap_or(start).max(start);
        self.raise(message, Span::new(start, end));
        None
    }

    /// An error at the last character of `node`, with no end, as CPython places `':'
    /// expected after dictionary key`.
    pub(crate) fn raise_at_last_character<T>(
        &mut self,
        node: &impl Located,
        message: impl Into<String>,
    ) -> Option<T> {
        let span = node.span();
        let text = &self.source()[span.start() as usize..span.end() as usize];
        let last = text
            .char_indices()
            .next_back()
            .map_or(0, |(index, _)| index);
        self.raise(
            message,
            Span::empty(span.start() + u32::try_from(last).unwrap_or(0)),
        );
        None
    }

    /// Raises a lexical diagnostic of a literal's value, with its class and place (DIA-14).
    pub(crate) fn raise_diagnostic<T>(&mut self, diagnostic: &Diagnostic) -> Option<T> {
        let class = match diagnostic.kind().class() {
            DiagnosticClass::IndentationError => ErrorClass::IndentationError,
            DiagnosticClass::TabError => ErrorClass::TabError,
            DiagnosticClass::SyntaxError | DiagnosticClass::SyntaxWarning => {
                ErrorClass::SyntaxError
            }
        };
        self.raise_class(class, diagnostic.message(), diagnostic.span());
        None
    }

    /// `RAISE_SYNTAX_ERROR_INVALID_TARGET`: an error at the first target in `targets` that
    /// cannot be assigned to or deleted; when there is none, the alternative fails.
    pub(crate) fn raise_invalid_target<T>(
        &mut self,
        targets_type: TargetsType,
        targets: &ast::Expr,
    ) -> Option<T> {
        let target = get_invalid_target(targets, targets_type)?;
        let verb = match targets_type {
            TargetsType::Star | TargetsType::For => "assign to",
            TargetsType::Del => "delete",
        };
        let message = format!("cannot {verb} {}", expression_name(target));
        self.raise_known_location(target, message)
    }

    /// Raises CPython's error for two expressions in brackets without a comma between them;
    /// outside brackets, or after `print` or `exec`, the alternative fails.
    pub(crate) fn raise_error_for_missing_comma<T>(
        &mut self,
        first: &ast::Expr,
        second: &ast::Expr,
    ) -> Option<T> {
        if super::check_legacy_stmt(first) || self.bracket_depth(self.mark().checked_sub(1)?) == 0 {
            return None;
        }
        let message = "invalid syntax. Perhaps you forgot a comma?";
        let span = first.span();
        let text = self.source();
        let end_line_start = text[..span.end() as usize]
            .rfind(['\n', '\r'])
            .map_or(0, |index| index + 1);
        let start_line_start = text[..span.start() as usize]
            .rfind(['\n', '\r'])
            .map_or(0, |index| index + 1);
        if end_line_start > start_line_start {
            // A first expression over several lines is placed on its last line, from the
            // column it starts at, which can be after its end, and then has no end.
            let column = span.start() as usize - start_line_start;
            let line_end = text[end_line_start..]
                .find(['\n', '\r'])
                .map_or(text.len(), |index| end_line_start + index);
            let start =
                u32::try_from((end_line_start + column).min(line_end)).unwrap_or(span.end());
            let error = if start <= span.end() {
                Span::new(start, span.end())
            } else {
                Span::empty(start)
            };
            self.raise(message, error);
            return None;
        }
        self.raise_known_range(first, second, message)
    }

    /// Raises CPython's error for a positional argument after keyword arguments.
    pub(crate) fn arguments_parsing_error<T>(&mut self, call: &ast::Expr) -> Option<T> {
        let unpacking = matches!(call, ast::Expr::Call(call) if call.keywords.iter().any(|keyword| keyword.arg.is_none()));
        if unpacking {
            return self
                .raise_syntax_error("positional argument follows keyword argument unpacking");
        }
        self.raise_syntax_error("positional argument follows keyword argument")
    }

    /// Raises CPython's error for a generator expression that is one of several arguments
    /// without its own parentheses; with one argument, the alternative fails.
    pub(crate) fn nonparen_genexp_in_call<T>(
        &mut self,
        call: &ast::Expr,
        comprehensions: &[ast::Comprehension],
    ) -> Option<T> {
        let args = match call {
            ast::Expr::Call(call) => &call.args,
            _ => return None,
        };
        if args.len() <= 1 {
            return None;
        }
        let last = comprehensions.last()?;
        self.raise_known_range(
            args.last()?,
            get_last_comprehension_item(last),
            "Generator expression must be parenthesized",
        )
    }

    /// Returns `number` when it is a real number; an imaginary one raises CPython's error.
    pub(crate) fn ensure_real(&mut self, number: ast::Expr) -> Option<ast::Expr> {
        if is_imaginary(&number) == Some(false) {
            return Some(number);
        }
        self.raise_known_location(&number, "real number required in complex literal")
    }

    /// Returns `number` when it is an imaginary number; a real one raises CPython's error.
    pub(crate) fn ensure_imaginary(&mut self, number: ast::Expr) -> Option<ast::Expr> {
        if is_imaginary(&number) == Some(true) {
            return Some(number);
        }
        self.raise_known_location(&number, "imaginary number required in complex literal")
    }
}

/// Returns whether a number constant is imaginary, or `None` for another expression.
fn is_imaginary(expression: &ast::Expr) -> Option<bool> {
    match expression {
        ast::Expr::Constant(constant) => match &constant.value {
            ast::ConstantValue::Number(number) => {
                Some(matches!(number, typy_lexer::Number::Imaginary(_)))
            }
            _ => None,
        },
        _ => None,
    }
}

/// Returns CPython's word for an expression in its errors, such as `function call`.
pub(crate) fn expression_name(expression: &ast::Expr) -> &'static str {
    use ast::Expr as E;
    match expression {
        E::Attribute(_) => "attribute",
        E::Subscript(_) => "subscript",
        E::Starred(_) => "starred",
        E::Name(_) => "name",
        E::List(_) => "list",
        E::Tuple(_) => "tuple",
        E::Lambda(_) => "lambda",
        E::Call(_) => "function call",
        E::BoolOp(_) | E::BinOp(_) | E::UnaryOp(_) => "expression",
        E::GeneratorExp(_) => "generator expression",
        E::Yield(_) | E::YieldFrom(_) => "yield expression",
        E::Await(_) => "await expression",
        E::ListComp(_) => "list comprehension",
        E::SetComp(_) => "set comprehension",
        E::DictComp(_) => "dict comprehension",
        E::Dict(_) => "dict literal",
        E::Set(_) => "set display",
        E::JoinedStr(_) | E::FormattedValue(_) => "f-string expression",
        E::TemplateStr(_) | E::Interpolation(_) => "t-string expression",
        E::Constant(constant) => match constant.value {
            ast::ConstantValue::None => "None",
            ast::ConstantValue::False => "False",
            ast::ConstantValue::True => "True",
            ast::ConstantValue::Ellipsis => "ellipsis",
            _ => "literal",
        },
        E::Compare(_) => "comparison",
        E::IfExp(_) => "conditional expression",
        E::NamedExpr(_) => "named expression",
        E::Slice(_) => "slice",
    }
}

/// Returns the first target in `expression` that cannot be assigned to or deleted, as
/// CPython's `_PyPegen_get_invalid_target` finds it.
fn get_invalid_target(expression: &ast::Expr, targets_type: TargetsType) -> Option<&ast::Expr> {
    use ast::Expr as E;
    match expression {
        E::List(list) => list
            .elts
            .iter()
            .find_map(|element| get_invalid_target(element, targets_type)),
        E::Tuple(tuple) => tuple
            .elts
            .iter()
            .find_map(|element| get_invalid_target(element, targets_type)),
        E::Starred(starred) => {
            if targets_type == TargetsType::Del {
                return Some(expression);
            }
            get_invalid_target(&starred.value, targets_type)
        }
        E::Compare(compare) => {
            if targets_type != TargetsType::For {
                return Some(expression);
            }
            // `for a in b` reads `a in b` as a comparison, so its left side is the target;
            // after another operator, CPython finds no invalid target.
            if compare.ops.first() == Some(&ast::Cmpop::In) {
                return get_invalid_target(&compare.left, targets_type);
            }
            None
        }
        E::Name(_) | E::Subscript(_) | E::Attribute(_) => None,
        _ => Some(expression),
    }
}

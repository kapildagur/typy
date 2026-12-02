//! Expressions, as CPython's `codegen_visit_expr` compiles them: `yield` and `yield from`
//! where a function can hold them, calls with their keywords checked first, and starred
//! elements where an unpacking takes them.

use typy_lexer::Span;
use typy_parser::SyntaxError;
use typy_parser::ast::{self, ExprContext};

use super::{Checker, Unit, UnitKind, refusal};
use crate::table::NodeKey;
use crate::tree::Comprehended;

/// The place of a starred target in an unpacking assignment that CPython refuses, 256,
/// as its instruction packs the count of targets before the star in a byte. CPython also
/// refuses 8,388,607 targets after the star, `INT_MAX >> 8`, which no source holds: they
/// take 16,777,218 bytes at least, and a source at most `MAX_SOURCE_LENGTH`, 16 MiB.
const STAR_PLACE_LIMIT: usize = 1 << 8;

impl<'tree> Checker<'tree> {
    /// Walks each expression in order.
    pub(super) fn visit_exprs(
        &mut self,
        expressions: &'tree [ast::Expr],
    ) -> Result<(), SyntaxError> {
        expressions
            .iter()
            .try_for_each(|expression| self.visit_expr(expression))
    }

    /// Walks an expression if there is one.
    pub(super) fn visit_optional(
        &mut self,
        expression: Option<&'tree ast::Expr>,
    ) -> Result<(), SyntaxError> {
        expression.map_or(Ok(()), |expression| self.visit_expr(expression))
    }

    /// Walks an expression where a starred one is unpacked: a starred one by its value.
    pub(super) fn visit_starred_value(
        &mut self,
        expression: &'tree ast::Expr,
    ) -> Result<(), SyntaxError> {
        match expression {
            ast::Expr::Starred(starred) => self.visit_expr(&starred.value),
            other => self.visit_expr(other),
        }
    }

    /// Walks `expression` as CPython's `codegen_visit_expr` does.
    pub(super) fn visit_expr(&mut self, expression: &'tree ast::Expr) -> Result<(), SyntaxError> {
        let span = expression.span();
        match expression {
            ast::Expr::NamedExpr(named) => {
                self.visit_expr(&named.value)?;
                self.visit_expr(&named.target)
            }
            ast::Expr::BoolOp(operation) => self.visit_exprs(&operation.values),
            ast::Expr::BinOp(operation) => {
                self.visit_expr(&operation.left)?;
                self.visit_expr(&operation.right)
            }
            ast::Expr::UnaryOp(operation) => self.visit_expr(&operation.operand),
            ast::Expr::Lambda(lambda) => self.visit_lambda(lambda),
            ast::Expr::IfExp(choice) => {
                self.visit_expr(&choice.test)?;
                self.visit_expr(&choice.body)?;
                self.visit_expr(&choice.orelse)
            }
            ast::Expr::Dict(dict) => {
                dict.keys
                    .iter()
                    .zip(&dict.values)
                    .try_for_each(|(key, value)| {
                        self.visit_optional(key.as_ref())?;
                        self.visit_expr(value)
                    })
            }
            ast::Expr::Set(set) => self.visit_elements(&set.elts),
            ast::Expr::GeneratorExp(generator) => {
                self.visit_comprehension(&Comprehended::generator(generator, span))
            }
            ast::Expr::ListComp(list) => self.visit_comprehension(&Comprehended::list(list, span)),
            ast::Expr::SetComp(set) => self.visit_comprehension(&Comprehended::set(set, span)),
            ast::Expr::DictComp(dict) => self.visit_comprehension(&Comprehended::dict(dict, span)),
            ast::Expr::Yield(expression) => {
                self.refuse_outside_function("'yield' outside function", span)?;
                self.visit_optional(expression.value.as_deref())
            }
            ast::Expr::YieldFrom(expression) => {
                self.refuse_outside_function("'yield from' outside function", span)?;
                if self.unit().kind == UnitKind::AsyncFunction {
                    return Err(refusal("'yield from' inside async function", Some(span)));
                }
                self.visit_expr(&expression.value)
            }
            ast::Expr::Await(expression) => self.visit_expr(&expression.value),
            ast::Expr::Compare(comparison) => {
                self.visit_expr(&comparison.left)?;
                self.visit_exprs(&comparison.comparators)
            }
            ast::Expr::Call(call) => self.visit_call(call),
            ast::Expr::FormattedValue(field) => {
                self.visit_expr(&field.value)?;
                self.visit_optional(field.format_spec.as_deref())
            }
            ast::Expr::Interpolation(field) => {
                self.visit_expr(&field.value)?;
                self.visit_optional(field.format_spec.as_deref())
            }
            ast::Expr::JoinedStr(string) => self.visit_exprs(&string.values),
            ast::Expr::TemplateStr(string) => self.visit_exprs(&string.values),
            ast::Expr::Constant(_) | ast::Expr::Name(_) => Ok(()),
            ast::Expr::Attribute(attribute) => self.visit_expr(&attribute.value),
            ast::Expr::Subscript(subscript) => {
                self.visit_expr(&subscript.value)?;
                self.visit_expr(&subscript.slice)
            }
            ast::Expr::Starred(starred) => Err(refusal(
                if starred.ctx == ExprContext::Store {
                    "starred assignment target must be in a list or tuple"
                } else {
                    "can't use starred expression here"
                },
                Some(span),
            )),
            ast::Expr::Slice(slice) => {
                self.visit_optional(slice.lower.as_deref())?;
                self.visit_optional(slice.upper.as_deref())?;
                self.visit_optional(slice.step.as_deref())
            }
            ast::Expr::List(list) => self.visit_sequence(&list.elts, list.ctx, span),
            ast::Expr::Tuple(tuple) => self.visit_sequence(&tuple.elts, tuple.ctx, span),
        }
    }

    /// Refuses `message` at `span` when the current code unit is not function-like.
    fn refuse_outside_function(&mut self, message: &str, span: Span) -> Result<(), SyntaxError> {
        if self.unit().is_function_like() {
            return Ok(());
        }
        Err(refusal(message, Some(span)))
    }

    /// Walks a lambda: its defaults, then its body in a unit of its own.
    fn visit_lambda(&mut self, lambda: &'tree ast::ExprLambda) -> Result<(), SyntaxError> {
        self.visit_defaults(&lambda.args)?;
        let block = self.blocks.of_node(NodeKey::of(lambda));
        let unit = Unit {
            generator: block.generator,
            ..Unit::new(UnitKind::Lambda)
        };
        self.in_unit(unit, |checker| checker.visit_expr(&lambda.body))
    }

    /// Walks the elements of a list, a tuple or a set that builds a value, a starred one by
    /// its value.
    fn visit_elements(&mut self, elements: &'tree [ast::Expr]) -> Result<(), SyntaxError> {
        elements
            .iter()
            .try_for_each(|element| self.visit_starred_value(element))
    }

    /// Walks a list or a tuple read in `context`, placed at `span`: as targets of an
    /// unpacking, which takes one starred target and not after its 256th, as CPython's
    /// `unpack_helper` refuses others; as a value; or as targets of `del`, where a starred
    /// one is refused.
    fn visit_sequence(
        &mut self,
        elements: &'tree [ast::Expr],
        context: ExprContext,
        span: Span,
    ) -> Result<(), SyntaxError> {
        match context {
            ExprContext::Store => {
                let mut stars = elements
                    .iter()
                    .enumerate()
                    .filter(|(_, element)| matches!(element, ast::Expr::Starred(_)));
                if let Some((index, _)) = stars.next() {
                    if index >= STAR_PLACE_LIMIT {
                        return Err(refusal(
                            "too many expressions in star-unpacking assignment",
                            Some(span),
                        ));
                    }
                    if stars.next().is_some() {
                        return Err(refusal(
                            "multiple starred expressions in assignment",
                            Some(span),
                        ));
                    }
                }
                self.visit_elements(elements)
            }
            ExprContext::Load => self.visit_elements(elements),
            ExprContext::Del => self.visit_exprs(elements),
        }
    }

    /// Walks a call, as CPython's `codegen_call` does: its repeated keywords are refused
    /// before its callee is walked, then its arguments.
    fn visit_call(&mut self, call: &'tree ast::ExprCall) -> Result<(), SyntaxError> {
        check_keywords(&call.keywords)?;
        self.visit_expr(&call.func)?;
        self.visit_call_arguments(&call.args, &call.keywords)
    }

    /// Walks the arguments of a call or the bases of a class, as CPython's
    /// `codegen_call_helper_impl` does: repeated keywords refused, then the positional
    /// arguments, a starred one by its value, then the values of the keywords in order.
    pub(super) fn visit_call_arguments(
        &mut self,
        args: &'tree [ast::Expr],
        keywords: &'tree [ast::Keyword],
    ) -> Result<(), SyntaxError> {
        check_keywords(keywords)?;
        self.visit_elements(args)?;
        keywords
            .iter()
            .try_for_each(|keyword| self.visit_expr(&keyword.value))
    }
}

/// Refuses a keyword repeated in a call, as CPython's `codegen_validate_keywords` does:
/// for each keyword in order, the first later one of its name, placed there.
fn check_keywords(keywords: &[ast::Keyword]) -> Result<(), SyntaxError> {
    for (index, keyword) in keywords.iter().enumerate() {
        let Some(name) = &keyword.arg else {
            continue;
        };
        let repeated = keywords[index + 1..]
            .iter()
            .find(|other| other.arg.as_ref() == Some(name));
        if let Some(other) = repeated {
            return Err(refusal(
                format!("keyword argument repeated: {name}"),
                Some(other.span),
            ));
        }
    }
    Ok(())
}

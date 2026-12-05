//! The reader of a stub of the built-ins: each class with the class it derives from, then
//! each method and function with its signatures, as typed Python declares them. A stub it
//! cannot read is an internal error, as only TyPy writes the stubs.

use typy_diagnostics::{Code, Diagnostic};
use typy_lexer::{LineIndex, Source, Span};
use typy_parser::ast::{Arg, ConstantValue, Expr, Stmt, StmtClassDef, StmtFunctionDef};
use typy_parser::{ParseOptions, parse_module};
use typy_types::{ClassId, Parameter, ParameterKind, Signature, Type, TypeId, TypeTable};

use super::Builtins;
use crate::annotations;

/// The classes ADR-0015 promotes, each to the second of its pair, when the stub holds both.
const PROMOTIONS: [(&str, &str); 3] = [("int", "float"), ("int", "complex"), ("float", "complex")];

/// A name the stub defines, with the signature of each of its definitions, and whether
/// they are overloads.
type Definitions = Vec<(String, Vec<Signature>, bool)>;

/// Returns the built-ins the stub `text` declares, or the internal error of the first
/// thing it cannot read.
pub(super) fn read(text: &str) -> Result<Builtins, Diagnostic> {
    let source = Source::new(text).map_err(|error| internal(text, 0, &error.to_string()))?;
    let parsed = parse_module(&source, ParseOptions::default()).map_err(|error| {
        let place = error.place().map_or(0, Span::start);
        internal(text, place, error.message())
    })?;
    let module = parsed.module();
    let mut builtins = Builtins {
        types: TypeTable::new(),
        classes: Vec::new(),
        functions: Vec::new(),
    };
    for statement in &module.body {
        if let Stmt::ClassDef(class) = statement {
            declare(&mut builtins, class, text)?;
        }
    }
    for (from, to) in PROMOTIONS {
        if let (Some(from), Some(to)) = (builtins.class(from), builtins.class(to)) {
            builtins.types.add_promotion(from, to);
        }
    }
    let mut functions: Definitions = Vec::new();
    for statement in &module.body {
        match statement {
            Stmt::ClassDef(class) => read_class(&mut builtins, class, text)?,
            Stmt::FunctionDef(function) => {
                let overload = is_overload(function, text)?;
                let signature = read_function(&mut builtins, function, None, text)?;
                define(&mut functions, function, (signature, overload), text)?;
            }
            Stmt::ImportFrom(import) if import.module.as_deref() == Some("typing") => {}
            Stmt::Expr(expression) if is_text(&expression.value) => {}
            other => return Err(fail(text, other.span(), "a statement a stub does not hold")),
        }
    }
    builtins.functions = functions
        .into_iter()
        .map(|(name, overloads, _)| (name, overloads))
        .collect();
    Ok(builtins)
}

/// Adds the class `class` to the table, derived from the class it names, or from
/// `object` when it names none.
fn declare(builtins: &mut Builtins, class: &StmtClassDef, text: &str) -> Result<(), Diagnostic> {
    if builtins.class(&class.name).is_some() {
        return Err(fail(text, class.span, "a class declared twice"));
    }
    if !class.keywords.is_empty()
        || !class.decorator_list.is_empty()
        || !class.type_params.is_empty()
    {
        return Err(fail(
            text,
            class.span,
            "a class with keywords, decorators or type parameters",
        ));
    }
    let base = match class.bases.as_slice() {
        [] if class.name == "object" => None,
        [] => Some(
            builtins
                .class("object")
                .ok_or_else(|| fail(text, class.span, "a class declared before object"))?,
        ),
        [Expr::Name(base)] => Some(
            builtins
                .class(&base.id)
                .ok_or_else(|| fail(text, base.span, "a base the stub has not declared"))?,
        ),
        _ => {
            return Err(fail(
                text,
                class.span,
                "a class with a base that is not one class",
            ));
        }
    };
    let id = builtins.types.add_class(class.name.clone(), base);
    builtins.classes.push((class.name.clone(), id));
    Ok(())
}

/// Reads the methods of `class` into the table.
fn read_class(builtins: &mut Builtins, class: &StmtClassDef, text: &str) -> Result<(), Diagnostic> {
    let owner = builtins
        .class(&class.name)
        .expect("each class is declared first");
    let mut methods: Definitions = Vec::new();
    for statement in &class.body {
        match statement {
            Stmt::FunctionDef(method) => {
                let overload = is_overload(method, text)?;
                let signature = read_function(builtins, method, Some(owner), text)?;
                define(&mut methods, method, (signature, overload), text)?;
            }
            Stmt::Pass(_) => {}
            Stmt::Expr(expression) if is_text(&expression.value) => {}
            other => {
                return Err(fail(
                    text,
                    other.span(),
                    "a statement a class of a stub does not hold",
                ));
            }
        }
    }
    for (name, overloads, _) in methods {
        builtins.types.add_method(owner, name, overloads);
    }
    Ok(())
}

/// Returns whether `function` is an overload, the one decorator a stub's function has.
fn is_overload(function: &StmtFunctionDef, text: &str) -> Result<bool, Diagnostic> {
    match function.decorator_list.as_slice() {
        [] => Ok(false),
        [Expr::Name(decorator)] if decorator.id == "overload" => Ok(true),
        _ => Err(fail(
            text,
            function.span,
            "a decorator other than @overload",
        )),
    }
}

/// Adds the signature of `function` to its name's definitions: a second definition of a
/// name is accepted when both are overloads.
fn define(
    definitions: &mut Definitions,
    function: &StmtFunctionDef,
    (signature, overload): (Signature, bool),
    text: &str,
) -> Result<(), Diagnostic> {
    match definitions
        .iter_mut()
        .find(|(name, _, _)| *name == function.name)
    {
        Some((_, overloads, true)) if overload => overloads.push(signature),
        Some(_) => {
            return Err(fail(
                text,
                function.span,
                "a name defined twice without @overload",
            ));
        }
        None => definitions.push((function.name.clone(), vec![signature], overload)),
    }
    Ok(())
}

/// Returns the signature of `function`, a method of `owner` when it has one, whose first
/// parameter, `self` or `cls`, takes the class's instance or the class itself.
fn read_function(
    builtins: &mut Builtins,
    function: &StmtFunctionDef,
    owner: Option<ClassId>,
    text: &str,
) -> Result<Signature, Diagnostic> {
    let args = &function.args;
    if args.kwarg.is_some() || !function.type_params.is_empty() {
        return Err(fail(
            text,
            function.span,
            "a **kwargs parameter or type parameters",
        ));
    }
    let positional: Vec<(&Arg, ParameterKind)> = args
        .posonlyargs
        .iter()
        .map(|arg| (arg, ParameterKind::PositionalOnly))
        .chain(
            args.args
                .iter()
                .map(|arg| (arg, ParameterKind::PositionalOrKeyword)),
        )
        .collect();
    if owner.is_some() && positional.is_empty() {
        return Err(fail(text, function.span, "a method without self or cls"));
    }
    let first_default = positional.len() - args.defaults.len();
    let mut parameters = Vec::new();
    for (index, &(arg, kind)) in positional.iter().enumerate() {
        let ty = match (owner, index, arg.annotation.as_deref()) {
            (Some(owner), 0, None) if arg.arg == "self" => builtins.types.instance(owner),
            (Some(owner), 0, None) if arg.arg == "cls" => {
                builtins.types.intern(Type::ClassObject(owner))
            }
            (_, _, annotation) => annotation_of(builtins, arg, annotation, text)?,
        };
        parameters.push(Parameter::new(
            arg.arg.clone(),
            kind,
            ty,
            index >= first_default,
        ));
    }
    if let Some(arg) = args.vararg.as_deref() {
        let ty = annotation_of(builtins, arg, arg.annotation.as_deref(), text)?;
        parameters.push(Parameter::new(
            arg.arg.clone(),
            ParameterKind::VarPositional,
            ty,
            false,
        ));
    }
    for (arg, default) in args.kwonlyargs.iter().zip(&args.kw_defaults) {
        let ty = annotation_of(builtins, arg, arg.annotation.as_deref(), text)?;
        parameters.push(Parameter::new(
            arg.arg.clone(),
            ParameterKind::KeywordOnly,
            ty,
            default.is_some(),
        ));
    }
    let returns = function.returns.as_deref().ok_or_else(|| {
        fail(
            text,
            function.span,
            "a function without a return annotation",
        )
    })?;
    let returns = read_annotation(builtins, returns, text)?;
    Ok(Signature::new(parameters, returns))
}

/// Returns the type of the parameter `arg`, whose annotation every parameter but `self`
/// and `cls` has.
fn annotation_of(
    builtins: &mut Builtins,
    arg: &Arg,
    annotation: Option<&Expr>,
    text: &str,
) -> Result<TypeId, Diagnostic> {
    let annotation =
        annotation.ok_or_else(|| fail(text, arg.span, "a parameter without an annotation"))?;
    read_annotation(builtins, annotation, text)
}

/// Returns the type `annotation` names among the stub's classes.
fn read_annotation(
    builtins: &mut Builtins,
    annotation: &Expr,
    text: &str,
) -> Result<TypeId, Diagnostic> {
    let Builtins { types, classes, .. } = builtins;
    let class = |name: &str| {
        classes
            .iter()
            .find(|(class, _)| class == name)
            .map(|&(_, id)| id)
    };
    annotations::read(annotation, types, &class).map_err(|part| {
        fail(
            text,
            part.span(),
            "an annotation that names no class of the stub",
        )
    })
}

/// Returns whether `expression` is a string or `...`, which a stub may hold as a
/// docstring or a body.
fn is_text(expression: &Expr) -> bool {
    matches!(
        expression,
        Expr::Constant(constant)
            if matches!(constant.value, ConstantValue::Text(_) | ConstantValue::Ellipsis)
    )
}

/// Returns the internal error of a stub at `span` that the reader cannot read.
fn fail(text: &str, span: Span, reason: &str) -> Diagnostic {
    internal(text, span.start(), reason)
}

/// Returns the internal error ``TY9000`` of a stub at `offset`, its line in the message,
/// as the program's source, which the diagnostic is shown with, is another text.
fn internal(text: &str, offset: u32, reason: &str) -> Diagnostic {
    let line = LineIndex::new(text).position(text, offset).line;
    Diagnostic::error(
        Code::INTERNAL,
        format!("internal error: line {line} of the built-ins' stub: {reason}; please report it"),
        0..0,
    )
}

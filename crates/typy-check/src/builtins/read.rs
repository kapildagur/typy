//! The reader of a stub of the built-ins: each class with the class it derives from, then
//! each method and function with its signatures, as typed Python declares them. A stub it
//! cannot read is an internal error, as only TyPy writes the stubs.

use typy_diagnostics::{Code, Diagnostic};
use typy_lexer::{LineIndex, Source, Span};
use typy_parser::ast::{Arg, ConstantValue, Expr, Stmt, StmtClassDef, StmtFunctionDef};
use typy_parser::{ParseOptions, parse_module};
use typy_types::{ClassId, Parameter, ParameterKind, Signature, Type, TypeId, TypeTable};

use super::{Builtins, Planned};
use crate::annotations;

/// The classes ADR-0015 promotes, each to the second of its pair, when the stub holds both.
const PROMOTIONS: [(&str, &str); 3] = [("int", "float"), ("int", "complex"), ("float", "complex")];

/// A name the stub defines, with the signature of each of its definitions and the release
/// that plans it, if one does, and whether they are overloads.
type Definitions = Vec<(String, Vec<(Signature, Option<String>)>, bool)>;

/// What the decorators of a function say: whether it is an overload, and the release
/// that plans it, if one does.
type Decorators = (bool, Option<String>);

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
        planned_functions: Vec::new(),
        planned_methods: Vec::new(),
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
                let decorators = decorators(function, text)?;
                let signature = read_function(&mut builtins, function, None, &decorators, text)?;
                define(&mut functions, function, (signature, decorators), text)?;
            }
            Stmt::ImportFrom(import) if import.module.as_deref() == Some("typing") => {}
            Stmt::Expr(expression) if is_text(&expression.value) => {}
            other => return Err(fail(text, other.span(), "a statement a stub does not hold")),
        }
    }
    for (name, definitions, _) in functions {
        let (overloads, planned) = split(definitions);
        if overloads.is_empty() {
            return Err(internal(
                text,
                0,
                &format!("'{name}' is planned without an overload TyPy runs"),
            ));
        }
        if !planned.is_empty() {
            builtins.planned_functions.push((name.clone(), planned));
        }
        builtins.functions.push((name, overloads));
    }
    Ok(builtins)
}

/// Returns the signatures of `definitions` TyPy runs, and apart from them those a later
/// release plans.
fn split(definitions: Vec<(Signature, Option<String>)>) -> (Vec<Signature>, Vec<Planned>) {
    let mut overloads = Vec::new();
    let mut planned = Vec::new();
    for (signature, release) in definitions {
        match release {
            Some(release) => planned.push(Planned { signature, release }),
            None => overloads.push(signature),
        }
    }
    (overloads, planned)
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
                let decorators = decorators(method, text)?;
                let signature = read_function(builtins, method, Some(owner), &decorators, text)?;
                define(&mut methods, method, (signature, decorators), text)?;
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
    for (name, definitions, _) in methods {
        let (overloads, planned) = split(definitions);
        if !planned.is_empty() {
            builtins
                .planned_methods
                .push((owner, name.clone(), planned));
        }
        if !overloads.is_empty() {
            builtins.types.add_method(owner, name, overloads);
        }
    }
    Ok(())
}

/// Returns what the decorators of `function` say: `@overload`, `@planned("RELEASE")`, or
/// both in that order, the decorators a stub's function may have.
fn decorators(function: &StmtFunctionDef, text: &str) -> Result<Decorators, Diagnostic> {
    let release = |decorator: &Expr| match decorator {
        Expr::Call(call) if call.keywords.is_empty() => {
            match (call.func.as_ref(), &call.args[..]) {
                (Expr::Name(name), [Expr::Constant(constant)]) if name.id == "planned" => {
                    match &constant.value {
                        ConstantValue::Text(release) => release.as_str().map(str::to_owned),
                        _ => None,
                    }
                }
                _ => None,
            }
        }
        _ => None,
    };
    let is_overload =
        |decorator: &Expr| matches!(decorator, Expr::Name(name) if name.id == "overload");
    let read = match function.decorator_list.as_slice() {
        [] => Some((false, None)),
        [only] if is_overload(only) => Some((true, None)),
        [only] => release(only).map(|release| (false, Some(release))),
        [overload, planned] if is_overload(overload) => {
            release(planned).map(|release| (true, Some(release)))
        }
        _ => None,
    };
    read.ok_or_else(|| {
        fail(
            text,
            function.span,
            "decorators other than @overload, @planned(\"RELEASE\") or both in that order",
        )
    })
}

/// Adds the signature of `function` to its name's definitions, with the release that
/// plans it: a second definition of a name is accepted when both are overloads.
fn define(
    definitions: &mut Definitions,
    function: &StmtFunctionDef,
    (signature, (overload, release)): (Signature, Decorators),
    text: &str,
) -> Result<(), Diagnostic> {
    match definitions
        .iter_mut()
        .find(|(name, _, _)| *name == function.name)
    {
        Some((_, overloads, true)) if overload => overloads.push((signature, release)),
        Some(_) => {
            return Err(fail(
                text,
                function.span,
                "a name defined twice without @overload",
            ));
        }
        None => definitions.push((function.name.clone(), vec![(signature, release)], overload)),
    }
    Ok(())
}

/// Returns the signature of `function`, a method of `owner` when it has one, whose first
/// parameter, `self` or `cls`, takes the class's instance or the class itself. The result
/// of a planned function is typed `Never`, and its annotation is not read, so it may name
/// a class the stub does not declare yet.
fn read_function(
    builtins: &mut Builtins,
    function: &StmtFunctionDef,
    owner: Option<ClassId>,
    (_, release): &Decorators,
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
    let returns = match release {
        Some(_) => builtins.types.intern(Type::Never),
        None => read_annotation(builtins, returns, text)?,
    };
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

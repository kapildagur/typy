//! The phases of a run, in order: parsing with lexing, resolving, checking, lowering,
//! verifying TyIR, generating code and linking, each stopping the run at its first error,
//! and the guard that turns a panic in any of them into `TY9000` (NFR-12).

#[cfg(test)]
mod tests;

use std::any::Any;
use std::panic::{AssertUnwindSafe, catch_unwind};

use typy_build::{Home, Symbols};
use typy_check::{Builtins, TypedModule, check_module};
use typy_codegen::{Emit, Mode, compile};
use typy_diagnostics::Diagnostic;
use typy_ir::Module;
use typy_lexer::{Source, tokenize};
use typy_parser::{ParseOptions, dump, parse_module};
use typy_resolve::resolve_module;

use crate::diagnostics::{build, internal, syntax, warning};
use crate::outputs::write;
use crate::request::{Request, Stage};

/// Returns every diagnostic of the phases `request` asks for, on the source `text`, with
/// a panic in any of them as `TY9000`.
pub(crate) fn run(request: &Request, text: &str) -> Vec<Diagnostic> {
    guarded(&|| {
        let mut found = Vec::new();
        if let Err(errors) = phases(request, text, &mut found) {
            found.extend(errors);
        }
        found
    })
}

/// Returns what `phases` returns, or `TY9000` with the message of its panic.
fn guarded(phases: &dyn Fn() -> Vec<Diagnostic>) -> Vec<Diagnostic> {
    catch_unwind(AssertUnwindSafe(phases))
        .unwrap_or_else(|payload| vec![internal(&message(payload.as_ref()))])
}

/// Returns the message a panic carries.
fn message(payload: &(dyn Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|message| (*message).to_owned())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "a panic without a message".to_owned())
}

/// Runs the phases up to the request's stage, adding warnings to `found`, and returns
/// the errors of the phase that stops the run.
fn phases(
    request: &Request,
    text: &str,
    found: &mut Vec<Diagnostic>,
) -> Result<(), Vec<Diagnostic>> {
    let source = Source::new(text).map_err(|error| {
        // The source was read with the lexer's limit, so a NUL is what the lexer refuses.
        let start = u32::try_from(text.find('\0').unwrap_or(0)).expect("16 MiB at most");
        vec![Diagnostic::error(
            typy_diagnostics::Code::SYNTAX_ERROR,
            error.to_string(),
            start..start + 1,
        )]
    })?;
    // A source the lexer refuses is reported by the parser, as for every other stage.
    let tokens = (request.stage() == Stage::Tokens).then(|| tokenize(&source));
    if let Some(tokens) = tokens.filter(|tokens| !tokens.has_errors()) {
        return written(request, tokens.text(&source).as_bytes());
    }
    let parsed =
        parse_module(&source, ParseOptions::default()).map_err(|error| vec![syntax(&error)])?;
    found.extend(parsed.warnings().iter().map(warning));
    if request.stage() == Stage::Ast {
        return written(request, dump(parsed.module(), &source).as_bytes());
    }
    let names = resolve_module(parsed.module(), &source).map_err(|error| vec![syntax(&error)])?;
    let builtins = Builtins::load().expect("the built-ins' stub, which typy-check tests, is valid");
    let typed = check_module(parsed.module(), &names, &builtins)?;
    let mode = request.mode();
    match request.stage() {
        // Each returned above, the tokens when the lexer refuses nothing, the tree once
        // the parser gives it.
        Stage::Check | Stage::Tokens | Stage::Ast => Ok(()),
        Stage::TypedAst => written(request, typed.dump().as_bytes()),
        Stage::Tyir => written(request, tyir(&typed, request, text).text().as_bytes()),
        Stage::LlvmIr => written(
            request,
            &compile(&tyir(&typed, request, text), mode, Emit::LlvmIr),
        ),
        Stage::Assembly => written(
            request,
            &compile(&tyir(&typed, request, text), mode, Emit::Assembly),
        ),
        Stage::Object => written(
            request,
            &compile(&tyir(&typed, request, text), mode, Emit::Object),
        ),
        Stage::Program => program(request, &tyir(&typed, request, text)),
    }
}

/// Writes `bytes` to the request's output.
fn written(request: &Request, bytes: &[u8]) -> Result<(), Vec<Diagnostic>> {
    let output = request.output().expect("a stage that writes has an output");
    write(&output, bytes).map_err(|error| vec![error])
}

/// Returns the TyIR of `typed`, of the source `text` the request names, which TyIR's
/// verifier accepts. A traceback names the source by its absolute path, as CPython names
/// the script it runs.
fn tyir(typed: &TypedModule, request: &Request, text: &str) -> Module {
    // The source was read from this path, which is therefore not empty, in a working
    // folder that exists.
    let path = std::path::absolute(request.source()).expect("the path of a source read");
    verified(typy_lower::lower(typed, &path.to_string_lossy(), text))
}

/// Returns `module`, or panics with each rule it breaks: a module the lowering makes
/// that the verifier refuses is an internal error.
fn verified(module: Module) -> Module {
    let broken = typy_ir::verify(&module);
    assert!(
        broken.is_empty(),
        "TyIR's verifier refuses the module: {}",
        broken.join("; ")
    );
    module
}

/// Links the program of `module` into the request's output, with the runtime of the
/// home the request names or else the one `Home::locate` finds; a `ReleaseSmall` program
/// drops its symbols.
fn program(request: &Request, module: &Module) -> Result<(), Vec<Diagnostic>> {
    let mode = request.mode();
    let object = compile(module, mode, Emit::Object);
    let home = request
        .home()
        .map_or_else(Home::locate, Home::at)
        .map_err(|error| vec![build(&error)])?;
    let symbols = if mode == Mode::ReleaseSmall {
        Symbols::Strip
    } else {
        Symbols::Keep
    };
    let output = request.output().expect("a program has an output");
    typy_build::link(&home, &object, &output, symbols).map_err(|error| vec![build(&error)])
}

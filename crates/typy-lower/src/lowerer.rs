//! The state of a lowering: the module's types, variables and functions, the lines of
//! its source, and the function being built, with the value of each of its locals, the
//! values it holds while it evaluates an expression, and how it ends.

use typy_check::{Function, Variable};
use typy_ir::{BlockId, FunctionBuilder, RuntimeFunction, Ty, Value};
use typy_lexer::LineIndex;

use crate::ownership::{Lowered, holds_reference};
use crate::places::{Place, Plan};
use typy_types::{TypeId, TypeTable};

/// The text of the module's source and the index of its lines, which give the line of
/// each place an exception may leave a frame at.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Source<'module> {
    pub(crate) text: &'module str,
    pub(crate) lines: &'module LineIndex,
}

impl Source<'_> {
    /// Returns the line, from 1, of the byte `offset` of the source.
    pub(crate) fn line(&self, offset: u32) -> u32 {
        self.lines.position(self.text, offset).line
    }
}

/// The TyIR type of each class a value of TyIR holds.
const REPRESENTATIONS: [(&str, Ty); 5] = [
    ("int", Ty::Int),
    ("bool", Ty::Bool),
    ("float", Ty::Float),
    ("str", Ty::Str),
    ("NoneType", Ty::None),
];

/// Returns the TyIR type of a value of `ty`, of `types`, a class the checker lets a
/// variable, a parameter or a result hold.
pub(crate) fn representation(types: &TypeTable, ty: TypeId) -> Ty {
    let class = types
        .class_of(ty)
        .expect("a variable holds a value of one class");
    let name = types.class(class).name();
    let (_, representation) = REPRESENTATIONS
        .iter()
        .find(|(held, _)| *held == name)
        .expect("the checker lets a variable hold only these classes");
    representation.clone()
}

/// The state of a lowering. `held` are the values the frame owns while it evaluates the
/// rest of an expression, such as the left operand of `+` while the right one is
/// evaluated, which a path that raises releases; `module_code` tells whether the function
/// is the module's code, `__main__`, which clears the module's globals on such a path,
/// as CPython clears a module an exception ends.
pub(crate) struct Lowerer<'module> {
    pub(crate) types: &'module TypeTable,
    pub(crate) plan: &'module Plan,
    pub(crate) function: Option<usize>,
    pub(crate) returns: Ty,
    pub(crate) found: Vec<(Place, Ty)>,
    pub(crate) variables: &'module [Variable],
    pub(crate) functions: &'module [Function],
    pub(crate) source: Source<'module>,
    pub(crate) builder: FunctionBuilder,
    pub(crate) locals: Vec<Lowered>,
    pub(crate) local_types: Vec<Ty>,
    pub(crate) loops: Vec<Loop>,
    pub(crate) held: Vec<Lowered>,
    pub(crate) module_code: bool,
}

/// A loop being lowered: the block its test is in, the locals its body assigns, which
/// that block takes as its parameters, in order, and the block each `break` leaves
/// through, with the locals there; the number of locals that outlive the loop, and for a
/// `for`, the slot of its counter, followed by those of its stop and its step.
pub(crate) struct Loop {
    pub(crate) header: BlockId,
    pub(crate) carried: Vec<usize>,
    pub(crate) breaks: Vec<(BlockId, Vec<Lowered>)>,
    pub(crate) kept: usize,
    pub(crate) counter: Option<usize>,
}

impl<'module> Lowerer<'module> {
    /// Returns the lowering of a function of `module`, of the source `source`, with the
    /// places `plan` makes unions, named `name`, the module's function of the index
    /// `function`, or its code for none, which returns a value of `returns` and has a
    /// local of each of the types `locals`.
    pub(crate) fn new(
        (module, source, plan): (
            &'module typy_check::TypedModule,
            Source<'module>,
            &'module Plan,
        ),
        (name, function): (&str, Option<usize>),
        returns: Ty,
        locals: Vec<Ty>,
    ) -> Self {
        Self {
            types: module.types(),
            plan,
            function,
            returns: returns.clone(),
            found: Vec::new(),
            variables: module.variables(),
            functions: module.functions(),
            source,
            builder: FunctionBuilder::new(name, returns),
            locals: vec![Lowered::NOTHING; locals.len()],
            local_types: locals,
            loops: Vec::new(),
            held: Vec::new(),
            module_code: false,
        }
    }

    /// Returns `value`, which the frame now holds until `let_go` lets go of it, so a path
    /// that raises before then releases it.
    pub(crate) fn hold(&mut self, value: Lowered) -> Lowered {
        self.held.push(value);
        value
    }

    /// Lets go of the values held since `held` of them were, in the order they were
    /// held, once the expression that holds them has used them.
    pub(crate) fn let_go(&mut self, held: usize) {
        self.held.truncate(held);
    }

    /// Returns the value of each of `expressions`, evaluated in order, each held until
    /// `let_go` lets go of it.
    pub(crate) fn evaluate_all(&mut self, expressions: &[typy_check::Expr]) -> Vec<Lowered> {
        expressions
            .iter()
            .map(|expression| {
                let value = self.expr(expression);
                self.hold(value)
            })
            .collect()
    }

    /// Returns the TyIR type of a value of `ty`, a class the checker lets a variable hold.
    pub(crate) fn representation(&self, ty: TypeId) -> Ty {
        representation(self.types, ty)
    }

    /// Returns `value`, which the frame owns when its type may hold a reference, as an
    /// `int` or a `str` does; a value of another type, such as a `float`, holds none.
    pub(crate) fn owning(&self, value: Value) -> Lowered {
        Lowered::of(value, self.builder.ty(value))
    }

    /// Returns the TyIR type of `place`, which holds values of `ty`: a union where the
    /// plan has an `int` reach a `float` place.
    pub(crate) fn place_ty(&self, place: Place, ty: TypeId) -> Ty {
        self.plan.ty(place, self.representation(ty))
    }

    /// Returns `value` as the place `place` of the TyIR type `ty` keeps it: itself, a
    /// member made a union, or each member of a narrower union made a member of the
    /// place's, which the frame then owns, the value released. A value of a class the
    /// place does not hold is recorded, so the module is lowered again with the place
    /// holding it, and this lowering, which is then not used, goes on with a constant
    /// of the place's type.
    pub(crate) fn kept(&mut self, place: Place, ty: &Ty, value: Lowered) -> Lowered {
        let Some(held) = value.value else {
            return value;
        };
        let actual = self.builder.ty(held).clone();
        if actual == *ty {
            return value;
        }
        let members = ty.members();
        if !actual
            .members()
            .iter()
            .all(|member| members.contains(member))
        {
            self.found.push((place, actual));
            return self.placeholder(ty);
        }
        self.widened(value, ty)
    }

    /// Returns a constant of `ty`, which stands for a value its place does not hold yet
    /// in a lowering that is not used. A place that gains a class is of an `int` or a
    /// `float`, so its first member is one of them.
    fn placeholder(&mut self, ty: &Ty) -> Lowered {
        let member = &ty.members()[0];
        let value = if *member == Ty::Int {
            self.builder.const_int(0_u64.into())
        } else {
            self.builder.const_float(0.0)
        };
        if member == ty {
            return Lowered::borrowed(value);
        }
        Lowered::borrowed(self.builder.union_wrap(value, ty.clone()))
    }

    /// Adds a reference to `value` when its type may hold one.
    pub(crate) fn retain(&mut self, value: Value) {
        if holds_reference(self.builder.ty(value)) {
            self.builder.retain(value);
        }
    }

    /// Writes the constant `text` to standard output.
    pub(crate) fn write(&mut self, text: &str) {
        let text = self.builder.const_str(text);
        self.builder
            .call_runtime(RuntimeFunction::WriteStdout, vec![text]);
    }
}

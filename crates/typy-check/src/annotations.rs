//! An annotation read as a type: the name of a class, `None`, or a union written with
//! `|`. The stubs' reader reads the built-ins' annotations with it, and the checker a
//! program's.

#[cfg(test)]
mod tests;

use typy_lexer::Span;
use typy_parser::ast::{ConstantValue, Expr, Operator};
use typy_types::{ClassId, TypeId, TypeTable};

/// Returns the type `annotation` names, finding a class by its name with `class`, or the
/// span of the part that names no type TyPy knows.
pub(crate) fn read(
    annotation: &Expr,
    table: &mut TypeTable,
    class: &dyn Fn(&str) -> Option<ClassId>,
) -> Result<TypeId, Span> {
    match annotation {
        Expr::Name(name) => class(&name.id)
            .map(|class| table.instance(class))
            .ok_or(name.span),
        Expr::Constant(constant) if constant.value == ConstantValue::None => class("NoneType")
            .map(|class| table.instance(class))
            .ok_or(constant.span),
        Expr::BinOp(union) if union.op == Operator::BitOr => {
            let left = read(&union.left, table, class)?;
            let right = read(&union.right, table, class)?;
            Ok(table.union(&[left, right]))
        }
        other => Err(other.span()),
    }
}

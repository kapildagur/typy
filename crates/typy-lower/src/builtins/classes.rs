//! What a call of each built-in class lowers to, by the overload of its `__new__` the
//! call takes.

use typy_check::{Expr, Fill, MethodRef};

use crate::lowerer::Lowerer;
use crate::ownership::Lowered;

/// The lowering of a call of a built-in class, with its arguments and what fills each
/// parameter of its `__new__` after `cls`.
type Lowering = fn(&mut Lowerer<'_>, &[Expr], &[Fill]) -> Lowered;

/// Each overload of a built-in class's `__new__`, by the class and the overload's index,
/// with its lowering.
const CLASSES: [(&str, usize, Lowering); 1] = [("int", 0, int)];

/// Lowers a call of a built-in class through the overload `method` of its `__new__`.
pub(crate) fn construct(
    lowerer: &mut Lowerer<'_>,
    method: &MethodRef,
    arguments: &[Expr],
    fills: &[Fill],
) -> Lowered {
    let key = (lowerer.types.class(method.class).name(), method.overload);
    let &(.., lowering) = CLASSES
        .iter()
        .find(|&&(class, overload, _)| (class, overload) == key)
        .expect("the stubs declare only classes the lowering implements");
    lowering(lowerer, arguments, fills)
}

/// Lowers `int()`, which is 0, and `int(x)` of an `int`, which is `x` itself, as
/// CPython gives an `int` back unchanged.
fn int(lowerer: &mut Lowerer<'_>, arguments: &[Expr], fills: &[Fill]) -> Lowered {
    match fills[0].indexes() {
        [index] => lowerer.expr(&arguments[*index]),
        _ => Lowered::borrowed(lowerer.builder.const_int(0_u64.into())),
    }
}

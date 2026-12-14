//! The functions of the runtime that generated code calls, declared as the runtime
//! defines them, in C's calling convention (the runtime's design, section 3).

use inkwell::module::Module;
use inkwell::types::BasicMetadataTypeEnum;
use inkwell::values::FunctionValue;
use typy_ir::{IntBinaryOperation, IntUnaryOperation, RaisingOperation, RuntimeFunction, Ty};

use crate::layout::Types;

/// What a function of the runtime returns.
pub(crate) enum Returns {
    /// No value.
    Nothing,
    /// C's `int`: the exit status of the program.
    Status,
    /// C's `int`: how two values order, below zero, zero or above zero, as `memcmp`
    /// returns it.
    Order,
    /// A value of the type.
    Value(Ty),
}

/// A function of the runtime: its C name, the types of its parameters and what it
/// returns.
pub(crate) struct Signature {
    pub(crate) name: &'static str,
    pub(crate) parameters: &'static [Ty],
    pub(crate) returns: Returns,
}

/// `typy_start`, which `main` calls first.
pub(crate) const START: Signature = Signature {
    name: "typy_start",
    parameters: &[],
    returns: Returns::Nothing,
};

/// `typy_finish`, which `main` calls last, for the exit status.
pub(crate) const FINISH: Signature = Signature {
    name: "typy_finish",
    parameters: &[],
    returns: Returns::Status,
};

/// `typy_report_uncaught`, which `main` calls when `__main__` raised.
pub(crate) const REPORT_UNCAUGHT: Signature = Signature {
    name: "typy_report_uncaught",
    parameters: &[],
    returns: Returns::Nothing,
};

/// `typy_raise_recursion`, which raises `RecursionError` when a function's frame passes
/// the stack's limit.
pub(crate) const RAISE_RECURSION: Signature = Signature {
    name: "typy_raise_recursion",
    parameters: &[],
    returns: Returns::Nothing,
};

/// `typy_int_retain`, a new reference to a big integer.
pub(crate) const INT_RETAIN: Signature = Signature {
    name: "typy_int_retain",
    parameters: &[Ty::Int],
    returns: Returns::Nothing,
};

/// `typy_int_release`, the end of a reference to a big integer.
pub(crate) const INT_RELEASE: Signature = Signature {
    name: "typy_int_release",
    parameters: &[Ty::Int],
    returns: Returns::Nothing,
};

/// `typy_int_compare`, how two `int` values order when either is a big integer.
pub(crate) const INT_COMPARE: Signature = Signature {
    name: "typy_int_compare",
    parameters: &[Ty::Int, Ty::Int],
    returns: Returns::Order,
};

/// `typy_str_from_int_whole`, the `str` of an `int`, every digit of it, which the
/// deprecated `StrFromInt` instruction calls.
pub(crate) const STR_FROM_INT: Signature = Signature {
    name: "typy_str_from_int_whole",
    parameters: &[Ty::Int],
    returns: Returns::Value(Ty::Str),
};

/// `typy_str_len`, the number of code points of a `str`, an `int`.
pub(crate) const STR_LEN: Signature = Signature {
    name: "typy_str_len",
    parameters: &[Ty::Str],
    returns: Returns::Value(Ty::Int),
};

/// `typy_float_compare_int`, how a `float` orders against an `int` exactly, 2 for a NaN.
pub(crate) const FLOAT_COMPARE_INT: Signature = Signature {
    name: "typy_float_compare_int",
    parameters: &[Ty::Float, Ty::Int],
    returns: Returns::Order,
};

/// `typy_str_from_float`, the `str` of a `float`.
pub(crate) const STR_FROM_FLOAT: Signature = Signature {
    name: "typy_str_from_float",
    parameters: &[Ty::Float],
    returns: Returns::Value(Ty::Str),
};

/// `typy_str_repr`, the `str` `repr()` writes for a `str`.
pub(crate) const STR_REPR: Signature = Signature {
    name: "typy_str_repr",
    parameters: &[Ty::Str],
    returns: Returns::Value(Ty::Str),
};

/// `typy_str_concat`, the `str` of two joined.
pub(crate) const STR_CONCAT: Signature = Signature {
    name: "typy_str_concat",
    parameters: &[Ty::Str, Ty::Str],
    returns: Returns::Value(Ty::Str),
};

/// `typy_str_compare`, how two `str` values order.
pub(crate) const STR_COMPARE: Signature = Signature {
    name: "typy_str_compare",
    parameters: &[Ty::Str, Ty::Str],
    returns: Returns::Order,
};

/// `typy_str_retain`, a new reference to a text on the heap.
pub(crate) const STR_RETAIN: Signature = Signature {
    name: "typy_str_retain",
    parameters: &[Ty::Str],
    returns: Returns::Nothing,
};

/// `typy_str_release`, the end of a reference to a text on the heap.
pub(crate) const STR_RELEASE: Signature = Signature {
    name: "typy_str_release",
    parameters: &[Ty::Str],
    returns: Returns::Nothing,
};

/// Returns the signature of the runtime's function for `operation` on two `int` words
/// that are not both inline or whose inline result overflows, such as `typy_int_add`.
pub(crate) fn int_binary(operation: IntBinaryOperation) -> Signature {
    let name = match operation {
        IntBinaryOperation::Add => "typy_int_add",
        IntBinaryOperation::Sub => "typy_int_sub",
        IntBinaryOperation::Mul => "typy_int_mul",
        IntBinaryOperation::And => "typy_int_and",
        IntBinaryOperation::Or => "typy_int_or",
        IntBinaryOperation::Xor => "typy_int_xor",
        IntBinaryOperation::Min => "typy_int_min",
        IntBinaryOperation::Max => "typy_int_max",
        IntBinaryOperation::Pow => "typy_int_pow",
    };
    Signature {
        name,
        parameters: &[Ty::Int, Ty::Int],
        returns: Returns::Value(Ty::Int),
    }
}

/// Returns the signature of the runtime's function for `operation` on an `int` word that
/// is a big integer or whose inline result overflows, such as `typy_int_neg`.
pub(crate) fn int_unary(operation: IntUnaryOperation) -> Signature {
    let name = match operation {
        IntUnaryOperation::Neg => "typy_int_neg",
        IntUnaryOperation::Invert => "typy_int_invert",
        IntUnaryOperation::Abs => "typy_int_abs",
    };
    Signature {
        name,
        parameters: &[Ty::Int],
        returns: Returns::Value(Ty::Int),
    }
}

/// Returns the signature of `function`, which a `call.runtime` calls for its effect.
pub(crate) fn called(function: RuntimeFunction) -> Signature {
    Signature {
        name: function.name(),
        parameters: function.parameters(),
        returns: Returns::Nothing,
    }
}

/// Returns the declaration of `typy_raise`, which takes the class's name and the
/// message, each an address and a length, adding it at its first call.
pub(crate) fn raise<'ctx>(module: &Module<'ctx>, types: &Types<'ctx>) -> FunctionValue<'ctx> {
    const NAME: &str = "typy_raise";
    module.get_function(NAME).unwrap_or_else(|| {
        let text = [types.pointer.into(), types.word.into()];
        let ty = types
            .void
            .fn_type(&[text[0], text[1], text[0], text[1]], false);
        module.add_function(NAME, ty, None)
    })
}

/// Returns the declaration of `typy_traceback_add`, which takes the address of a
/// `Site`, adding it at its first call.
pub(crate) fn traceback_add<'ctx>(
    module: &Module<'ctx>,
    types: &Types<'ctx>,
) -> FunctionValue<'ctx> {
    const NAME: &str = "typy_traceback_add";
    module.get_function(NAME).unwrap_or_else(|| {
        let ty = types.void.fn_type(&[types.pointer.into()], false);
        module.add_function(NAME, ty, None)
    })
}

/// Returns the declaration of the runtime's function for `operation`, such as
/// `typy_int_lshift`, which takes its operands, each aggregate as its fields, gives its
/// result through the address it takes last, and returns whether it raised, adding it
/// at its first call.
pub(crate) fn raising<'ctx>(
    module: &Module<'ctx>,
    types: &Types<'ctx>,
    operation: RaisingOperation,
) -> FunctionValue<'ctx> {
    let name = match operation {
        RaisingOperation::IntLshift => "typy_int_lshift",
        RaisingOperation::IntRshift => "typy_int_rshift",
        RaisingOperation::IntFloordiv => "typy_int_floordiv",
        RaisingOperation::IntMod => "typy_int_mod",
        RaisingOperation::StrRepeat => "typy_str_repeat",
        RaisingOperation::StrGetitem => "typy_str_getitem",
        RaisingOperation::StrOrd => "typy_str_ord",
        RaisingOperation::StrChr => "typy_str_chr",
        RaisingOperation::StrToInt => "typy_str_to_int",
        RaisingOperation::StrFromInt => "typy_str_from_int",
        RaisingOperation::FloatTruediv => "typy_float_truediv",
        RaisingOperation::FloatFloordiv => "typy_float_floordiv",
        RaisingOperation::FloatMod => "typy_float_mod",
        RaisingOperation::FloatPow => "typy_float_pow",
        RaisingOperation::StrToFloat => "typy_str_to_float",
        RaisingOperation::IntFromFloat => "typy_int_from_float",
        RaisingOperation::FloatFromInt => "typy_float_from_int",
        RaisingOperation::IntTruediv => "typy_int_truediv",
        RaisingOperation::StrWrite => "typy_str_write",
    };
    module.get_function(name).unwrap_or_else(|| {
        let operands = types.function(operation.operands(), None);
        let mut parameters: Vec<BasicMetadataTypeEnum<'ctx>> = operands.get_param_types();
        if types.value(&operation.result()).is_some() {
            parameters.push(types.pointer.into());
        }
        module.add_function(name, types.bit.fn_type(&parameters, false), None)
    })
}

/// Returns the declaration of `signature` in `module`, adding it at its first call, so
/// the module declares only what it calls.
pub(crate) fn declare<'ctx>(
    module: &Module<'ctx>,
    types: &Types<'ctx>,
    signature: &Signature,
) -> FunctionValue<'ctx> {
    if let Some(declared) = module.get_function(signature.name) {
        return declared;
    }
    let returns = match &signature.returns {
        Returns::Nothing => None,
        Returns::Status | Returns::Order => Some(types.half.into()),
        Returns::Value(ty) => types.value(ty),
    };
    let ty = types.function(signature.parameters, returns);
    module.add_function(signature.name, ty, None)
}

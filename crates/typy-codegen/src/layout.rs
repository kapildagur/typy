//! The LLVM type of each TyIR type and of each object compiled into a program, as the
//! runtime lays them out (the runtime's design, section 4).

#[cfg(test)]
mod tests;

use inkwell::AddressSpace;
use inkwell::context::Context;
use inkwell::types::{
    BasicMetadataTypeEnum, BasicType, BasicTypeEnum, FloatType, FunctionType, IntType, PointerType,
    StructType, VoidType,
};
use typy_ir::Ty;

/// The count of an object compiled into a program, which the runtime never changes, so
/// the object is never freed.
pub(crate) const IMMORTAL: u32 = u32::MAX;

/// The kind of a big integer's header.
pub(crate) const BIG_INT_KIND: u32 = 1;

/// The kind of a text's header.
pub(crate) const TEXT_KIND: u32 = 2;

/// The LLVM types generated code uses.
pub(crate) struct Types<'ctx> {
    context: &'ctx Context,
    /// A 64-bit word: an `int`, half a `str`, a limb or a length.
    pub(crate) word: IntType<'ctx>,
    /// A 32-bit integer: a field of a header, the length and the capacity of a big
    /// integer, and C's `int`, the exit status.
    pub(crate) half: IntType<'ctx>,
    /// A byte of a text.
    pub(crate) byte: IntType<'ctx>,
    /// A bit: a `bool`, or whether a global is set.
    pub(crate) bit: IntType<'ctx>,
    /// A double: a `float`.
    pub(crate) double: FloatType<'ctx>,
    /// A `str`: two words.
    pub(crate) str: StructType<'ctx>,
    /// A union: its tag and its member's payload, a word each (ADR-0015).
    pub(crate) union: StructType<'ctx>,
    /// No value, the result of a function that returns `None`.
    pub(crate) void: VoidType<'ctx>,
    /// An address.
    pub(crate) pointer: PointerType<'ctx>,
    /// A `Site` of the runtime: the path of the source and the function's name, each an
    /// address and a length, then the line.
    pub(crate) site: StructType<'ctx>,
}

impl<'ctx> Types<'ctx> {
    /// Returns the types of `context`.
    pub(crate) fn new(context: &'ctx Context) -> Self {
        let word = context.i64_type();
        let half = context.i32_type();
        let pointer = context.ptr_type(AddressSpace::default());
        let site = [
            pointer.into(),
            word.into(),
            pointer.into(),
            word.into(),
            half.into(),
        ];
        Self {
            context,
            word,
            half,
            byte: context.i8_type(),
            bit: context.bool_type(),
            double: context.f64_type(),
            str: context.struct_type(&[word.into(), word.into()], false),
            union: context.struct_type(&[word.into(), word.into()], false),
            void: context.void_type(),
            pointer,
            site: context.struct_type(&site, false),
        }
    }

    /// Returns what a function of the program that returns a value of `ty` returns: the
    /// value and a bit that is set when it raised, or the bit alone for a function that
    /// returns `None` (ADR-0041).
    pub(crate) fn outcome(&self, ty: &Ty) -> BasicTypeEnum<'ctx> {
        match self.value(ty) {
            Some(value) => self
                .context
                .struct_type(&[value, self.bit.into()], false)
                .into(),
            None => self.bit.into(),
        }
    }

    /// Returns the type of a value of `ty`, or `None` for a type that takes no storage.
    pub(crate) fn value(&self, ty: &Ty) -> Option<BasicTypeEnum<'ctx>> {
        match ty {
            Ty::Int => Some(self.word.into()),
            Ty::Str => Some(self.str.into()),
            Ty::Bool => Some(self.bit.into()),
            Ty::Float => Some(self.double.into()),
            Ty::None => None,
            Ty::Union(_) => Some(self.union.into()),
        }
    }

    /// Returns the type of a function that takes `parameters` in C's calling convention,
    /// each aggregate as its fields, and returns `returns`, or no value.
    pub(crate) fn function(
        &self,
        parameters: &[Ty],
        returns: Option<BasicTypeEnum<'ctx>>,
    ) -> FunctionType<'ctx> {
        let fields: Vec<BasicMetadataTypeEnum<'ctx>> = parameters
            .iter()
            .filter_map(|ty| self.value(ty))
            .flat_map(fields)
            .map(BasicMetadataTypeEnum::from)
            .collect();
        match returns {
            Some(returns) => returns.fn_type(&fields, false),
            None => self.void.fn_type(&fields, false),
        }
    }

    /// Returns the type of a function of the program that takes values of `parameters`
    /// and returns `returns`: each value whole, as LLVM passes an aggregate of two words
    /// in two registers.
    pub(crate) fn values_function(
        &self,
        parameters: &[Ty],
        returns: BasicTypeEnum<'ctx>,
    ) -> FunctionType<'ctx> {
        let parameters: Vec<BasicMetadataTypeEnum<'ctx>> = parameters
            .iter()
            .filter_map(|ty| self.value(ty))
            .map(BasicMetadataTypeEnum::from)
            .collect();
        returns.fn_type(&parameters, false)
    }

    /// Returns the type of an object's header: its reference count and its kind.
    fn header(&self) -> [BasicTypeEnum<'ctx>; 2] {
        [self.half.into(), self.half.into()]
    }

    /// Returns the type of a big integer of `limbs` limbs: its header, its signed length,
    /// its capacity, then its limbs.
    pub(crate) fn big_int(&self, limbs: u32) -> StructType<'ctx> {
        let [count, kind] = self.header();
        let fields = [
            count,
            kind,
            self.half.into(),
            self.half.into(),
            self.word.array_type(limbs).into(),
        ];
        self.context.struct_type(&fields, false)
    }

    /// Returns the type of a text of `bytes` bytes: its header, its length in bytes and in
    /// code points, whether it is all ASCII, then its bytes.
    pub(crate) fn text(&self, bytes: u32) -> StructType<'ctx> {
        let [count, kind] = self.header();
        let fields = [
            count,
            kind,
            self.word.into(),
            self.word.into(),
            self.word.into(),
            self.byte.array_type(bytes).into(),
        ];
        self.context.struct_type(&fields, false)
    }
}

/// Returns the fields of `ty`, which C's calling convention passes one by one: an
/// aggregate's, or `ty` itself. A `str` goes in two registers, as the runtime takes it.
fn fields(ty: BasicTypeEnum<'_>) -> Vec<BasicTypeEnum<'_>> {
    match ty {
        BasicTypeEnum::StructType(aggregate) => aggregate.get_field_types(),
        other => vec![other],
    }
}

/// Returns the alignment of an object of `size` bytes compiled into a program, as the
/// runtime's allocator aligns one (ADR-0037): to its slot of 16, 32 or 64 bytes, so it
/// lies within one cache line, and a larger one to a line.
pub(crate) fn alignment(size: u64) -> u32 {
    let slot = size.next_power_of_two().clamp(16, 64);
    u32::try_from(slot).expect("64 or less")
}

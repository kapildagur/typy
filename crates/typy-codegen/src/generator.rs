//! The state of a compilation: LLVM's module and builder, the types, and the LLVM value
//! of each TyIR value of the function being generated.

use std::collections::HashMap;

use inkwell::attributes::{Attribute, AttributeLoc};
use inkwell::basic_block::BasicBlock;
use inkwell::builder::Builder;
use inkwell::context::Context;
use inkwell::module::{Linkage, Module};
use inkwell::targets::{TargetData, TargetMachine};
use inkwell::types::{BasicTypeEnum, FunctionType};
use inkwell::values::{
    BasicMetadataValueEnum, BasicValueEnum, FunctionValue, GlobalValue, IntValue, PointerValue,
    StructValue,
};
use typy_ir::{Ty, Value};

use crate::layout::{self, Types};
use crate::options::Mode;
use crate::runtime::{self, Signature};

/// What an instruction's `expect` says: the generator places the builder in a block
/// before it builds, with operands of the types the instruction takes, so LLVM's builder
/// refuses nothing.
pub(crate) const BUILT: &str = "the builder is in a block and the operands are well typed";

/// The name of LLVM's module, which its text and the object file's symbols show.
const MODULE: &str = "__main__";

/// A compilation of one TyIR module, whose source has the path `source`.
pub(crate) struct Generator<'ctx> {
    pub(crate) context: &'ctx Context,
    pub(crate) module: Module<'ctx>,
    pub(crate) builder: Builder<'ctx>,
    pub(crate) types: Types<'ctx>,
    pub(crate) source: String,
    data: TargetData,
    mode: Mode,
    constants: usize,
    values: HashMap<Value, BasicValueEnum<'ctx>>,
    globals: HashMap<String, Storage<'ctx>>,
    texts: HashMap<Vec<u8>, PointerValue<'ctx>>,
}

/// The storage of a module variable: two internal LLVM globals, its value and whether
/// it is set, each zero until the program sets them.
#[derive(Debug, Clone)]
pub(crate) struct Storage<'ctx> {
    pub(crate) value: GlobalValue<'ctx>,
    pub(crate) value_type: BasicTypeEnum<'ctx>,
    pub(crate) set: GlobalValue<'ctx>,
    pub(crate) ty: Ty,
}

impl<'ctx> Generator<'ctx> {
    /// Returns a compilation in `context` for `machine` in `mode`.
    pub(crate) fn new(context: &'ctx Context, machine: &TargetMachine, mode: Mode) -> Self {
        let module = context.create_module(MODULE);
        let data = machine.get_target_data();
        module.set_triple(&machine.get_triple());
        module.set_data_layout(&data.get_data_layout());
        Self {
            context,
            module,
            builder: context.create_builder(),
            types: Types::new(context),
            source: String::new(),
            data,
            mode,
            constants: 0,
            values: HashMap::new(),
            globals: HashMap::new(),
            texts: HashMap::new(),
        }
    }

    /// Adds the storage of the module variable `name`, of `ty`, a type that takes
    /// storage, as TyIR's verifier checks.
    pub(crate) fn add_global(&mut self, name: &str, ty: &Ty) {
        let value_type = self.types.value(ty).expect("a global's type takes storage");
        let value = self
            .module
            .add_global(value_type, None, &format!("typy.global.{name}"));
        value.set_linkage(Linkage::Internal);
        value.set_initializer(&value_type.const_zero());
        let flag = self.types.bit;
        let set = self
            .module
            .add_global(flag, None, &format!("typy.global.{name}.set"));
        set.set_linkage(Linkage::Internal);
        set.set_initializer(&flag.const_zero());
        let storage = Storage {
            value,
            value_type,
            set,
            ty: ty.clone(),
        };
        self.globals.insert(name.to_owned(), storage);
    }

    /// Returns the storage of the module variable `name`, which TyIR's verifier checks
    /// the module has.
    pub(crate) fn storage(&self, name: &str) -> Storage<'ctx> {
        self.globals[name].clone()
    }

    /// Adds the function `name` of type `ty`, in a section of its own so the linker drops
    /// it when no one calls it, and marked for size in `ReleaseSmall`, as `-Oz` asks.
    pub(crate) fn add_function(
        &self,
        name: &str,
        ty: FunctionType<'ctx>,
        linkage: Option<Linkage>,
    ) -> FunctionValue<'ctx> {
        let function = self.module.add_function(name, ty, linkage);
        function.set_section(Some(&format!(".text.{name}")));
        if self.mode == Mode::ReleaseSmall {
            for attribute in ["optsize", "minsize"] {
                let kind = Attribute::get_named_enum_kind_id(attribute);
                let attribute = self.context.create_enum_attribute(kind, 0);
                function.add_attribute(AttributeLoc::Function, attribute);
            }
        }
        function
    }

    /// Starts the body of `function`: its entry block, and no TyIR value yet.
    pub(crate) fn start(&mut self, function: FunctionValue<'ctx>) {
        self.values.clear();
        let entry = self.context.append_basic_block(function, "entry");
        self.builder.position_at_end(entry);
    }

    /// Returns a new block named `name` at the end of the function being generated.
    pub(crate) fn block(&self, name: &str) -> BasicBlock<'ctx> {
        let function = self
            .builder
            .get_insert_block()
            .and_then(BasicBlock::get_parent)
            .expect(BUILT);
        self.context.append_basic_block(function, name)
    }

    /// Returns the address of a new slot of `ty` in the frame of the function being
    /// generated, made at the start of its entry block, so each call of the function
    /// makes it once, however often a loop reaches its use. The entry block holds the
    /// guard of the stack, so it is never empty.
    pub(crate) fn slot(&self, ty: BasicTypeEnum<'ctx>) -> PointerValue<'ctx> {
        let first = self
            .builder
            .get_insert_block()
            .and_then(BasicBlock::get_parent)
            .and_then(FunctionValue::get_first_basic_block)
            .and_then(BasicBlock::get_first_instruction)
            .expect("the entry block of a function starts with the guard of the stack");
        let builder = self.context.create_builder();
        builder.position_before(&first);
        builder.build_alloca(ty, "slot").expect(BUILT)
    }

    /// Returns the LLVM value of `value`, which TyIR defines before it uses it.
    pub(crate) fn value(&self, value: Value) -> BasicValueEnum<'ctx> {
        self.values[&value]
    }

    /// Records `llvm` as the LLVM value of `value`.
    pub(crate) fn define(&mut self, value: Value, llvm: BasicValueEnum<'ctx>) {
        self.values.insert(value, llvm);
    }

    /// Calls the runtime's function `signature` with `arguments`, each aggregate passed as
    /// its fields, and returns its result, if it returns one.
    pub(crate) fn call(
        &self,
        signature: &Signature,
        arguments: &[BasicValueEnum<'ctx>],
    ) -> Option<BasicValueEnum<'ctx>> {
        let function = runtime::declare(&self.module, &self.types, signature);
        let mut fields: Vec<BasicMetadataValueEnum<'ctx>> = Vec::new();
        for &argument in arguments {
            match argument {
                BasicValueEnum::StructValue(aggregate) => {
                    fields.extend(
                        self.fields(aggregate)
                            .into_iter()
                            .map(BasicMetadataValueEnum::from),
                    );
                }
                other => fields.push(other.into()),
            }
        }
        self.builder
            .build_call(function, &fields, "")
            .expect(BUILT)
            .try_as_basic_value()
            .basic()
    }

    /// Returns the fields of `aggregate`, in order, as many as its type has: a value's own
    /// count is that of the operands of the instruction that made it.
    pub(crate) fn fields(&self, aggregate: StructValue<'ctx>) -> Vec<BasicValueEnum<'ctx>> {
        (0..aggregate.get_type().count_fields())
            .map(|index| {
                self.builder
                    .build_extract_value(aggregate, index, "")
                    .expect(BUILT)
            })
            .collect()
    }

    /// Returns the address of a private constant of the program that holds `value`,
    /// named `typy.` and `kind` and a number.
    pub(crate) fn constant(
        &mut self,
        kind: &str,
        value: BasicValueEnum<'ctx>,
    ) -> PointerValue<'ctx> {
        let name = format!("typy.{kind}.{}", self.constants);
        self.constants += 1;
        let global = self.module.add_global(value.get_type(), None, &name);
        global.set_initializer(&value);
        global.set_constant(true);
        global.set_linkage(Linkage::Private);
        global.set_unnamed_addr(true);
        global.as_pointer_value()
    }

    /// Returns the address and the length of a constant of the program that holds the
    /// bytes `bytes`, one for each text however often it is asked for.
    pub(crate) fn text(&mut self, bytes: &[u8]) -> (PointerValue<'ctx>, u64) {
        let length = bytes.len() as u64;
        if let Some(&address) = self.texts.get(bytes) {
            return (address, length);
        }
        let value = self.context.const_string(bytes, false);
        let address = self.constant("text", value.into());
        self.texts.insert(bytes.to_vec(), address);
        (address, length)
    }

    /// Returns the word of `object`, a new immortal object compiled into the program and
    /// never written: its address, plus `tag`. The object is aligned as the runtime's
    /// allocator aligns one of its size, 16 bytes or more, so the tag is the address's
    /// lowest bits.
    pub(crate) fn object(&mut self, object: StructValue<'ctx>, tag: u64) -> IntValue<'ctx> {
        let name = format!("typy.object.{}", self.constants);
        self.constants += 1;
        let ty = object.get_type();
        let global = self.module.add_global(ty, None, &name);
        global.set_initializer(&object);
        global.set_constant(true);
        global.set_linkage(Linkage::Private);
        global.set_unnamed_addr(true);
        global.set_alignment(layout::alignment(self.data.get_abi_size(&ty)));
        // LLVM 19 has no constant `or`, so the tag is added to the aligned address.
        let address = global.as_pointer_value().const_to_int(self.types.word);
        address.const_add(self.types.word.const_int(tag, false))
    }
}

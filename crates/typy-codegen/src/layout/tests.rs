use inkwell::context::Context;
use inkwell::targets::TargetData;
use inkwell::types::StructType;
use typy_ir::Ty;

use super::{Types, alignment};
use crate::options::Mode;
use crate::target;

/// Returns the layout of data on the host.
fn data() -> TargetData {
    target::machine(Mode::Debug).get_target_data()
}

/// Returns the offset of each field of `ty`, then its size.
fn offsets(data: &TargetData, ty: StructType<'_>) -> (Vec<u64>, u64) {
    let offsets = (0..ty.count_fields())
        .map(|field| data.offset_of_element(&ty, field).expect("a field"))
        .collect();
    (offsets, data.get_abi_size(&ty))
}

#[test]
fn a_str_is_two_words_of_16_bytes() {
    let context = Context::create();
    let types = Types::new(&context);
    assert_eq!(offsets(&data(), types.str), (vec![0, 8], 16));
}

#[test]
fn a_big_integer_is_laid_out_as_the_runtime_lays_it_out() {
    let context = Context::create();
    let types = Types::new(&context);
    // The header's count and kind, the length and the capacity, then the limbs.
    for (limbs, size) in [(1, 24), (4, 48)] {
        assert_eq!(
            offsets(&data(), types.big_int(limbs)),
            (vec![0, 4, 8, 12, 16], size)
        );
    }
}

#[test]
fn a_text_is_laid_out_as_the_runtime_lays_it_out() {
    let context = Context::create();
    let types = Types::new(&context);
    // The header's count and kind, the lengths in bytes and in code points, the ASCII
    // flag, then the bytes.
    for (bytes, size) in [(16, 48), (100, 136)] {
        assert_eq!(
            offsets(&data(), types.text(bytes)),
            (vec![0, 4, 8, 16, 24, 32], size)
        );
    }
}

#[test]
fn an_object_is_aligned_to_its_slot_or_to_a_cache_line() {
    for (size, expected) in [
        (1, 16),
        (16, 16),
        (17, 32),
        (32, 32),
        (33, 64),
        (64, 64),
        (65, 64),
        (4096, 64),
    ] {
        assert_eq!(alignment(size), expected, "{size}");
    }
}

#[test]
fn a_parameter_is_passed_as_its_words_and_none_as_nothing() {
    let context = Context::create();
    let types = Types::new(&context);
    let ty = types.function(&[Ty::Str, Ty::Int, Ty::None], None);
    assert_eq!(ty.print_to_string().to_string(), "void (i64, i64, i64)");
}

#[test]
fn a_function_returns_the_type_of_its_value_or_nothing() {
    let context = Context::create();
    let types = Types::new(&context);
    for (returns, expected) in [
        (Ty::Int, "i64 ()"),
        (Ty::Str, "{ i64, i64 } ()"),
        (Ty::None, "void ()"),
    ] {
        let ty = types.function(&[], types.value(&returns));
        assert_eq!(ty.print_to_string().to_string(), expected);
    }
}

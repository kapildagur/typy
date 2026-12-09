use super::{KIND, Str, Text, size, typy_str_release, typy_str_retain};
use crate::alloc::live;
use crate::alloc::{allocate, deallocate};
use crate::object::{Header, IMMORTAL};
use crate::tests::serial;

#[test]
fn a_text_of_15_bytes_or_fewer_is_held_inline_and_a_longer_one_on_the_heap() {
    let _state = serial();
    let before = live();
    let short = Str::from_ascii(b"fifteen bytes!!");
    assert!(short.is_inline());
    assert_eq!(short.bytes(), b"fifteen bytes!!");
    assert_eq!(live(), before);
    typy_str_release(short);
    let long = Str::from_ascii(b"sixteen bytes!!!");
    assert!(!long.is_inline());
    assert_eq!(long.bytes(), b"sixteen bytes!!!");
    assert_eq!(live(), before + 1);
    typy_str_release(long);
    assert_eq!(live(), before);
    assert_eq!(Str::from_ascii(b"").bytes(), b"");
}

#[test]
fn a_str_takes_16_bytes() {
    assert_eq!(size_of::<Str>(), 16);
}

#[test]
fn an_immortal_text_is_never_freed() {
    let _state = serial();
    let bytes = b"a constant longer than fifteen bytes";
    let pointer = allocate(size(bytes.len())).cast::<Text>();
    // SAFETY: the allocation holds a text of these bytes, laid out as the code generator
    // lays out one it compiles in.
    unsafe {
        pointer.write(Text {
            header: Header {
                count: IMMORTAL,
                kind: KIND,
            },
            length: bytes.len(),
            characters: bytes.len(),
            ascii: 1,
            bytes: [],
        });
        let start = std::ptr::addr_of_mut!((*pointer).bytes).cast::<u8>();
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), start, bytes.len());
    }
    let constant = Str {
        words: [pointer as u64, bytes.len() as u64],
    };
    typy_str_release(constant);
    assert_eq!(constant.bytes(), bytes);
    // SAFETY: the allocation is the test's, and no `str` refers to it any more.
    unsafe { deallocate(pointer.cast::<u64>(), size(bytes.len())) };
}

#[test]
fn a_retained_text_is_freed_at_its_last_release_and_an_inline_one_holds_nothing() {
    let _state = serial();
    let before = live();
    let long = Str::from_ascii(b"sixteen bytes!!!");
    typy_str_retain(long);
    typy_str_release(long);
    assert_eq!(live(), before + 1);
    typy_str_release(long);
    assert_eq!(live(), before);
    typy_str_retain(Str::from_ascii(b"short"));
    assert_eq!(live(), before);
}

#[test]
fn the_length_of_a_text_is_its_code_points_as_an_inline_int() {
    let _state = serial();
    let texts = [
        (Str::of(b"", 0, true), 0),
        (Str::from_ascii(b"fifteen bytes!!"), 15),
        (Str::of("caf\u{e9}".as_bytes(), 4, false), 4),
        (
            Str::of("a longer text, caf\u{e9}".as_bytes(), 19, false),
            19,
        ),
    ];
    for (text, characters) in texts {
        assert_eq!(super::typy_str_len(text), crate::int::inline(characters));
        typy_str_release(text);
    }
}

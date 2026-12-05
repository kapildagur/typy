use super::{Code, Family};

#[test]
fn a_code_is_written_ty_and_four_digits() {
    assert_eq!(Code::SYNTAX_ERROR.to_string(), "TY0001");
    assert_eq!(Code::SYNTAX_WARNING.to_string(), "TY0101");
    assert_eq!(Code::MISSING_ANNOTATION.to_string(), "TY2003");
    assert_eq!(Code::INTERNAL.to_string(), "TY9000");
    assert_eq!(Code::MISSING_ANNOTATION.number(), 2003);
}

#[test]
fn the_first_digit_names_the_family() {
    let families = [
        (Code::RECURSION_ERROR, Family::CPython),
        (Code::SYNTAX_WARNING, Family::CPython),
        (Code::SOURCE_NAME, Family::Names),
        (Code::OUTPUT_UNWRITABLE, Family::Names),
        (Code::UNKNOWN_TYPE, Family::Types),
        (Code::PLANNED, Family::Planned),
        (Code::MISSING_LINKER, Family::Installation),
        (Code::INTERNAL, Family::Internal),
    ];
    for (code, family) in families {
        assert_eq!(code.family(), family, "{code}");
    }
}

#[test]
fn the_registry_holds_each_code_once_in_order_with_a_summary() {
    let codes: Vec<Code> = Code::all().collect();
    assert!(codes.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(codes.iter().all(|code| !code.summary().is_empty()));
    assert_eq!(Code::TAB_ERROR.summary(), "CPython's TabError");
}

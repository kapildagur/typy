use super::{Number, decode_number};
use crate::diagnostics::{DiagnosticKind, Severity};
use crate::numbers::Integer;
use crate::source::Span;

/// Returns the value of `text`, which must decode without a diagnostic.
fn value(text: &str) -> Number {
    let (number, diagnostics) = decode_number(text, 0).into_parts();
    assert!(diagnostics.is_empty(), "{text}: {diagnostics:?}");
    number
}

#[test]
fn an_integer_in_each_form_has_its_value() {
    for (text, expected) in [
        ("0", 0),
        ("00_0", 0),
        ("1_000", 1000),
        ("0x_Ff", 255),
        ("0O17", 15),
        ("0b_1_0", 2),
    ] {
        assert_eq!(
            value(text),
            Number::Integer(Integer::from(expected)),
            "{text}"
        );
    }
}

#[test]
fn a_float_is_rounded_as_cpython_rounds_it() {
    for (text, expected) in [
        ("1.5", 1.5),
        (".5", 0.5),
        ("1.", 1.0),
        ("1e3", 1000.0),
        ("1E-3", 0.001),
        ("1.e5", 100_000.0),
        ("1_0.2_5e1_0", 10.25e10),
        ("0.1", 0.1),
        ("1e400", f64::INFINITY),
        ("1e-400", 0.0),
    ] {
        assert_eq!(value(text), Number::Float(expected), "{text}");
    }
}

#[test]
fn an_imaginary_literal_gives_its_imaginary_part() {
    for (text, expected) in [("1j", 1.0), ("1.5J", 1.5), ("1_0e1j", 100.0), ("0j", 0.0)] {
        assert_eq!(value(text), Number::Imaginary(expected), "{text}");
    }
}

#[test]
fn a_decimal_integer_of_more_than_4300_digits_is_refused_at_the_literal() {
    let text = "1".repeat(4301);
    let decoded = decode_number(&text, 7);
    assert_eq!(decoded.value(), &Number::Integer(Integer::from(0)));
    let [diagnostic] = decoded.diagnostics() else {
        panic!("one diagnostic, found {:?}", decoded.diagnostics());
    };
    assert_eq!(
        diagnostic.kind(),
        DiagnosticKind::IntegerTooLong { digits: 4301 }
    );
    assert_eq!(diagnostic.span(), Span::new(7, 7 + 4301));
    assert_eq!(diagnostic.severity(), Severity::Error);
    assert!(diagnostic.message().starts_with(
        "Exceeds the limit (4300 digits) for integer string conversion: value has 4301 digits;"
    ));
}

#[test]
fn the_limit_counts_decimal_digits_without_underscores_or_leading_zeros() {
    for text in [
        "1".repeat(4300),
        format!("1_{}", "1".repeat(4299)),
        "0".repeat(5000),
        format!("0x{}", "f".repeat(5000)),
        format!("{}.5", "1".repeat(5000)),
        format!("{}j", "1".repeat(5000)),
    ] {
        assert!(
            decode_number(&text, 0).diagnostics().is_empty(),
            "{}",
            text.len()
        );
    }
}

#[test]
fn text_that_is_no_literal_gives_a_value_and_no_panic() {
    for text in ["", "\u{e9}", "\u{20ac}", "0x", "j", "abc", "1.2.3"] {
        let _ = decode_number(text, 0);
    }
}

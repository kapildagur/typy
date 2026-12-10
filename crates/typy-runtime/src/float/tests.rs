use super::divide::typy_float_truediv;
use super::{Decimal, shortest};
use crate::exception::tests::reported;
use crate::tests::serial;

#[test]
fn the_shortest_decimal_is_the_closest_and_a_tie_takes_the_even_digit() {
    let cases = [
        (0.0, 0, 0),
        (-0.0, 0, 0),
        (1.0, 1, 0),
        (0.1, 1, -1),
        (0.3, 3, -1),
        (4.35, 435, -2),
        (123_456.0, 123_456, 0),
        (5e-324, 5, -324),
        (2.5e-300, 25, -301),
        (2.225_073_858_507_201_4e-308, 22_250_738_585_072_014, -324),
        (1.797_693_134_862_315_7e308, 17_976_931_348_623_157, 292),
        (1e21, 1, 21),
        (1e23, 1, 23),
        (9_007_199_254_740_992.0, 9_007_199_254_740_992, 0),
        (-118_860_293_375_883.62, 11_886_029_337_588_362, -2),
        (1_993_382_510_735_221.2, 19_933_825_107_352_212, -1),
    ];
    for (value, digits, exponent) in cases {
        assert_eq!(shortest(value), Decimal { digits, exponent }, "{value:e}");
    }
}

#[test]
fn a_division_by_zero_of_either_sign_raises_zero_division_error() {
    let _state = serial();
    let mut result = 0.0;
    assert!(!typy_float_truediv(1.5, 0.5, &mut result));
    assert!((result - 3.0).abs() < f64::EPSILON);
    for divisor in [0.0, -0.0] {
        assert!(typy_float_truediv(1.5, divisor, &mut result));
        assert_eq!(reported(), "ZeroDivisionError: division by zero\n");
    }
}

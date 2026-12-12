use super::{floor, fmod};

/// Returns the doubles a xorshift generator gives from `seed`, of every exponent, sign
/// and fraction, NaNs and infinities among them.
fn doubles(seed: u64, count: usize) -> impl Iterator<Item = f64> {
    let mut state = seed;
    (0..count).map(move |_| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        f64::from_bits(state)
    })
}

/// Returns whether `value` and `expected` have the same bits, or are both a NaN.
fn same(value: f64, expected: f64) -> bool {
    value.to_bits() == expected.to_bits() || (value.is_nan() && expected.is_nan())
}

#[test]
fn floor_is_the_c_library_s_on_whole_fractional_zero_and_special_values() {
    let cases = [
        0.0,
        -0.0,
        0.3,
        -0.3,
        1.0,
        -1.0,
        2.5,
        -2.5,
        5e-324,
        -5e-324,
        4_503_599_627_370_495.5,
        -4_503_599_627_370_495.5,
        9_007_199_254_740_993.0,
        1e300,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
    ];
    for value in cases.into_iter().chain(doubles(1, 10_000)) {
        assert!(same(floor(value), value.floor()), "floor({value:e})");
    }
    // Values near whole ones, whose fraction is a few bits.
    for value in doubles(2, 10_000).map(|value| (value % 1e6).round() + 0.25) {
        assert!(same(floor(value), value.floor()), "floor({value:e})");
    }
}

#[test]
fn fmod_is_the_c_library_s_exactly() {
    let special = [
        0.0,
        -0.0,
        1.0,
        -1.0,
        0.1,
        3.0,
        5e-324,
        2.225_073_858_507_201e-308,
        1e308,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
    ];
    for left in special {
        for right in special {
            assert!(
                same(fmod(left, right), left % right),
                "fmod({left:e}, {right:e})"
            );
        }
    }
    let lefts = doubles(3, 20_000);
    for (left, right) in lefts.zip(doubles(4, 20_000)) {
        assert!(
            same(fmod(left, right), left % right),
            "fmod({left:e}, {right:e})"
        );
    }
    // Operands of close exponents, as most programs divide.
    let near = |value: f64| value % 1e3;
    for (left, right) in doubles(5, 20_000)
        .map(near)
        .zip(doubles(6, 20_000).map(near))
    {
        assert!(
            same(fmod(left, right), left % right),
            "fmod({left:e}, {right:e})"
        );
    }
}

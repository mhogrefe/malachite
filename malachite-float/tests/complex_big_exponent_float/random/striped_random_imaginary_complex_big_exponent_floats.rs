// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use itertools::Itertools;
use malachite_base::random::EXAMPLE_SEED;
use malachite_base::strings::ToDebugString;
use malachite_float::complex_big_exponent_float::random::*;

fn striped_random_imaginary_complex_big_exponent_floats_helper(
    mean_exponent_bits_numerator: u64,
    mean_exponent_bits_denominator: u64,
    mean_stripe_numerator: u64,
    mean_stripe_denominator: u64,
    mean_precision_numerator: u64,
    mean_precision_denominator: u64,
    mean_special_p_numerator: u64,
    mean_special_p_denominator: u64,
    expected_values: &[&str],
) {
    assert_eq!(
        striped_random_imaginary_complex_big_exponent_floats(
            EXAMPLE_SEED,
            mean_exponent_bits_numerator,
            mean_exponent_bits_denominator,
            mean_stripe_numerator,
            mean_stripe_denominator,
            mean_precision_numerator,
            mean_precision_denominator,
            mean_special_p_numerator,
            mean_special_p_denominator,
        )
        .take(20)
        .inspect(|z| assert!(z.is_valid()))
        .map(|z| z.to_debug_string())
        .collect_vec(),
        expected_values
    );
}

#[test]
fn test_striped_random_imaginary_complex_big_exponent_floats() {
    // mean exponent bits = 1, mean stripe = 2, mean precision = 2, mean special p = 1/10
    striped_random_imaginary_complex_big_exponent_floats_helper(
        1,
        1,
        2,
        1,
        2,
        1,
        1,
        10,
        &[
            "-0x1.0i",
            "0x2.0i",
            "0x1.0i",
            "NaN*i",
            "0x1.0i",
            "0x0.8i",
            "0x1.8i",
            "-0x8.0E+3i",
            "0x0.2i",
            "0x2.0i",
            "0x2.0i",
            "0x0.0",
            "-0x1.0i",
            "Infinity*i",
            "-0x1.0i",
            "0x1.8i",
            "-0x1.0i",
            "NaN*i",
            "0x2.0i",
            "-0x1.0i",
        ],
    );
    // mean exponent bits = 4, mean stripe = 4, mean precision = 4, mean special p = 1/10
    striped_random_imaginary_complex_big_exponent_floats_helper(
        4,
        1,
        4,
        1,
        4,
        1,
        1,
        10,
        &[
            "-0x2.0i",
            "0x2.0i",
            "0xc.0E+2i",
            "NaN*i",
            "0x8.0E+15i",
            "0xe.0E+2i",
            "0x1.f8ci",
            "-0x3.cE-8i",
            "0x3.8i",
            "0x0.8i",
            "0x8.0E+7i",
            "0x0.0",
            "-0x5.0E-8i",
            "Infinity*i",
            "-0x0.21i",
            "0x1.4E+2i",
            "-0x4.0i",
            "NaN*i",
            "0x0.4i",
            "-0x1.0E+191i",
        ],
    );
    // mean exponent bits = 16, mean stripe = 16, mean precision = 32, mean special p = 1/4
    striped_random_imaginary_complex_big_exponent_floats_helper(
        16,
        1,
        16,
        1,
        32,
        1,
        1,
        4,
        &[
            "NaN*i",
            "-0x3.ffffei",
            "0x2.007ff8E-128i",
            "Infinity*i",
            "0x0.0",
            "0xf.fffcE+294911i",
            "NaN*i",
            "0xf.fffffeE+35i",
            "Infinity*i",
            "-Infinity*i",
            "0x0.0",
            "NaN*i",
            "0x0.0",
            "0x8.00003efc7fffffffffcE+8453895i",
            "0x0.0",
            "0x0.800fff8i",
            "-0x1.1ffcE-32768i",
            "0x0.4i",
            "0x8.0ff8000ei",
            "0x0.0",
        ],
    );
}

#[test]
#[should_panic]
fn striped_random_imaginary_complex_big_exponent_floats_fail_1() {
    let _ =
        striped_random_imaginary_complex_big_exponent_floats(EXAMPLE_SEED, 1, 1, 2, 1, 0, 1, 1, 10);
}

#[test]
#[should_panic]
fn striped_random_imaginary_complex_big_exponent_floats_fail_2() {
    let _ =
        striped_random_imaginary_complex_big_exponent_floats(EXAMPLE_SEED, 1, 1, 2, 1, 1, 0, 1, 10);
}

#[test]
#[should_panic]
fn striped_random_imaginary_complex_big_exponent_floats_fail_3() {
    let _ =
        striped_random_imaginary_complex_big_exponent_floats(EXAMPLE_SEED, 1, 0, 2, 1, 2, 1, 1, 10);
}

#[test]
#[should_panic]
fn striped_random_imaginary_complex_big_exponent_floats_fail_4() {
    let _ =
        striped_random_imaginary_complex_big_exponent_floats(EXAMPLE_SEED, 1, 1, 1, 1, 2, 1, 1, 10);
}

#[test]
#[should_panic]
fn striped_random_imaginary_complex_big_exponent_floats_fail_5() {
    let _ = striped_random_imaginary_complex_big_exponent_floats(
        EXAMPLE_SEED,
        1,
        1,
        2,
        1,
        2,
        1,
        11,
        10,
    );
}

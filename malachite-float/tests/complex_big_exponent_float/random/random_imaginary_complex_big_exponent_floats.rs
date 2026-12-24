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

fn random_imaginary_complex_big_exponent_floats_helper(
    mean_exponent_bits_numerator: u64,
    mean_exponent_bits_denominator: u64,
    mean_precision_numerator: u64,
    mean_precision_denominator: u64,
    mean_special_p_numerator: u64,
    mean_special_p_denominator: u64,
    expected_values: &[&str],
) {
    assert_eq!(
        random_imaginary_complex_big_exponent_floats(
            EXAMPLE_SEED,
            mean_exponent_bits_numerator,
            mean_exponent_bits_denominator,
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
fn test_random_imaginary_complex_big_exponent_floats() {
    // mean exponent bits = 1, mean precision = 2, mean special p = 1/10
    random_imaginary_complex_big_exponent_floats_helper(
        1,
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
            "-0x8.0E+2i",
            "0x0.2i",
            "0x2.0i",
            "0x2.0i",
            "0x0.0",
            "-0x1.0i",
            "Infinity*i",
            "-0x1.0i",
            "0x1.0i",
            "-0x1.8i",
            "NaN*i",
            "0x2.0i",
            "-0x1.0i",
        ],
    );
    // mean exponent bits = 4, mean precision = 4, mean special p = 1/10
    random_imaginary_complex_big_exponent_floats_helper(
        4,
        1,
        4,
        1,
        1,
        10,
        &[
            "-0x2.0i",
            "0x3.0i",
            "0x8.0E+2i",
            "NaN*i",
            "0x3.0E+10i",
            "0x4.0E+2i",
            "0x1.1eci",
            "-0x1.aE-6i",
            "0x3.8i",
            "0x0.8i",
            "0x2.0E+6i",
            "0x0.0",
            "-0x0.00006i",
            "Infinity*i",
            "-0x0.56i",
            "0x8.0E+3i",
            "-0xe.0i",
            "NaN*i",
            "0x0.4i",
            "-0x4.0E+224i",
        ],
    );
    // mean exponent bits = 16, mean precision = 32, mean special p = 1/4
    random_imaginary_complex_big_exponent_floats_helper(
        16,
        1,
        32,
        1,
        1,
        4,
        &[
            "NaN*i",
            "-0x3.26b34i",
            "0x3.05fc18e8E-77i",
            "Infinity*i",
            "0x0.0",
            "0xc.5af8E+429174i",
            "NaN*i",
            "0x2.3f2ebddE+34i",
            "Infinity*i",
            "-Infinity*i",
            "0x0.0",
            "NaN*i",
            "0x0.0",
            "0x7.8f73cbd8a19f03bd168E+15727884i",
            "0x0.0",
            "0x0.c4085e8i",
            "-0x2.42f8E-56284i",
            "0x0.2i",
            "0x8.f3c99505c24928i",
            "0x0.0",
        ],
    );
}

#[test]
#[should_panic]
fn random_imaginary_complex_big_exponent_floats_fail_1() {
    let _ = random_imaginary_complex_big_exponent_floats(EXAMPLE_SEED, 1, 1, 0, 1, 1, 10);
}

#[test]
#[should_panic]
fn random_imaginary_complex_big_exponent_floats_fail_2() {
    let _ = random_imaginary_complex_big_exponent_floats(EXAMPLE_SEED, 1, 1, 1, 0, 1, 10);
}

#[test]
#[should_panic]
fn random_imaginary_complex_big_exponent_floats_fail_3() {
    let _ = random_imaginary_complex_big_exponent_floats(EXAMPLE_SEED, 1, 0, 2, 1, 1, 10);
}

#[test]
#[should_panic]
fn random_imaginary_complex_big_exponent_floats_fail_4() {
    let _ = random_imaginary_complex_big_exponent_floats(EXAMPLE_SEED, 1, 1, 2, 1, 11, 10);
}

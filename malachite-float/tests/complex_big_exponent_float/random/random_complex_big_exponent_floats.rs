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
use malachite_float::complex_big_exponent_float::random::random_complex_big_exponent_floats;

fn random_complex_big_exponent_floats_helper(
    mean_exponent_bits_numerator: u64,
    mean_exponent_bits_denominator: u64,
    mean_precision_numerator: u64,
    mean_precision_denominator: u64,
    mean_special_p_numerator: u64,
    mean_special_p_denominator: u64,
    expected_values: &[&str],
) {
    assert_eq!(
        random_complex_big_exponent_floats(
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
fn test_random_complex_big_exponent_floats() {
    // mean exponent bits = 1, mean precision = 2, mean special p = 1/10
    random_complex_big_exponent_floats_helper(
        1,
        1,
        2,
        1,
        1,
        10,
        &[
            "0x2.0-0x1.0i",
            "NaN+0x1.0i",
            "0x0.8+0x1.0i",
            "-0x8.0E+2+0x1.8i",
            "0x2.0+0x0.2i",
            "0x2.0i",
            "Infinity-0x1.0i",
            "0x1.0-0x1.0i",
            "NaN-0x1.8i",
            "-0x1.0+0x2.0i",
            "-0x1.0-0x0.8i",
            "-0x7.0-0x0.08i",
            "0x5.0E-153-0x1.0i",
            "-0x1.a-0x8.0E+1i",
            "Infinity+0x0.8i",
            "0x1.0+0x0.ci",
            "-0x0.4-Infinity*i",
            "0x2.0+0x1.8i",
            "-0x4.0+0x1.9i",
            "0x8.0E+7-0x2.0i",
        ],
    );
    // mean exponent bits = 4, mean precision = 4, mean special p = 1/10
    random_complex_big_exponent_floats_helper(
        4,
        1,
        4,
        1,
        1,
        10,
        &[
            "0x3.0-0x2.0i",
            "NaN+0x8.0E+2i",
            "0x4.0E+2+0x3.0E+10i",
            "-0x1.aE-6+0x1.1eci",
            "0x0.8+0x3.8i",
            "0x2.0E+6i",
            "Infinity-0x0.00006i",
            "0x8.0E+3-0x0.56i",
            "NaN-0xe.0i",
            "-0x4.0E+224+0x0.4i",
            "-0x0.04-0x4.0i",
            "-0x1.0-0x4.0E+2i",
            "0x1.2-0x1.0i",
            "-0x2.0-0x8.0E+111i",
            "Infinity+0x2.fi",
            "0x4.0E-11+0x3.8E-967i",
            "-0x1.cb7c-Infinity*i",
            "0x3.8+0x16.ci",
            "-0x4.8E+6+0x0.18i",
            "0x1.0-0x0.ci",
        ],
    );
    // mean exponent bits = 16, mean precision = 32, mean special p = 1/4
    random_complex_big_exponent_floats_helper(
        16,
        1,
        32,
        1,
        1,
        4,
        &[
            "-0x3.26b34+NaN*i",
            "Infinity+0x3.05fc18e8E-77i",
            "0xc.5af8E+429174",
            "0x2.3f2ebddE+34+NaN*i",
            "-Infinity+Infinity*i",
            "NaN",
            "0x7.8f73cbd8a19f03bd168E+15727884",
            "0x0.c4085e8",
            "0x0.2-0x2.42f8E-56284i",
            "0x8.f3c99505c24928i",
            "0x7.5cf116bc625ef1eabE-101i",
            "-0x4.0E+4118936i",
            "0xa.7a7b3e1bb6a9e7804ef8a26a3bacE-24-0x2.8da4d502acE-116i",
            "0x2.95b00cb3a36c841e-0x6.426119E+13517i",
            "-0x1.93beE-5438i",
            "0x0.0",
            "-0x6c.f388+Infinity*i",
            "Infinity+Infinity*i",
            "-0xb.8edbbcE+111-0x4.24E-213176812691i",
            "-0x6.16c04f8585bce21573878a763414E+81i",
        ],
    );
}

#[test]
#[should_panic]
fn random_complex_big_exponent_floats_fail_1() {
    let _ = random_complex_big_exponent_floats(EXAMPLE_SEED, 1, 1, 0, 1, 1, 10);
}

#[test]
#[should_panic]
fn random_complex_big_exponent_floats_fail_2() {
    let _ = random_complex_big_exponent_floats(EXAMPLE_SEED, 1, 1, 1, 0, 1, 10);
}

#[test]
#[should_panic]
fn random_complex_big_exponent_floats_fail_3() {
    let _ = random_complex_big_exponent_floats(EXAMPLE_SEED, 1, 0, 2, 1, 1, 10);
}

#[test]
#[should_panic]
fn random_complex_big_exponent_floats_fail_4() {
    let _ = random_complex_big_exponent_floats(EXAMPLE_SEED, 1, 1, 2, 1, 11, 10);
}

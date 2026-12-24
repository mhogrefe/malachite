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
use malachite_float::complex_big_exponent_float::random::random_finite_complex_big_exponent_floats;

fn random_finite_complex_big_exponent_floats_helper(
    mean_exponent_bits_numerator: u64,
    mean_exponent_bits_denominator: u64,
    mean_precision_numerator: u64,
    mean_precision_denominator: u64,
    mean_special_p_numerator: u64,
    mean_special_p_denominator: u64,
    expected_values: &[&str],
) {
    assert_eq!(
        random_finite_complex_big_exponent_floats(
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
fn test_random_finite_complex_big_exponent_floats() {
    // mean exponent bits = 1, mean precision = 2, mean special p = 1/10
    random_finite_complex_big_exponent_floats_helper(
        1,
        1,
        2,
        1,
        1,
        10,
        &[
            "0x0.0008+0x0.ci",
            "0x0.2i",
            "-0x0.8-0x1.2i",
            "-0x1.0-0x1.8i",
            "0x0.8+0x0.ai",
            "-0x0.ad-0x0.ci",
            "-0x5.0i",
            "-0x0.02-0x0.98i",
            "-0x1.8i",
            "-0x0.8+0x3.0E+1i",
            "0x1.0E+3-0x6.0i",
            "0x0.4+0x8.0i",
            "0x1.0-0x4.0i",
            "0x0.8-0x1.0i",
            "0x4.0i",
            "-0x0.8-0x0.ci",
            "0x0.4",
            "-0x2.0-0x1.0i",
            "0x0.4-0x2.0i",
            "-0x0.8-0x1.0E-12i",
        ],
    );
    // mean exponent bits = 4, mean precision = 4, mean special p = 1/10
    random_finite_complex_big_exponent_floats_helper(
        4,
        1,
        4,
        1,
        1,
        10,
        &[
            "0x8.0+0x0.03eb8538i",
            "0x8.0i",
            "-0xd.8E-24-0x2.8i",
            "-0x5.b98E+293-0x0.0003eci",
            "0x4.6E-11+0x0.6i",
            "-0x0.0368-0xc.8E+110i",
            "-0xa.0E-9298i",
            "-0x0.01-0x0.0a98i",
            "-0x0.ei",
            "-0x0.4+0x0.03bi",
            "0x1.0-0x3.2i",
            "0x3.0+0x0.8i",
            "0x0.b8-0x0.04i",
            "0xa.0E+1-0x6.8E+7i",
            "0x4.0i",
            "-0x1.0E-23-0x1.ai",
            "0x1.da",
            "-0x8.0E+4-0x1.39ecfE+52i",
            "0x4.0-0x2.0E+6i",
            "-0xd.6-0x0.000018i",
        ],
    );
    // mean exponent bits = 16, mean precision = 32, mean special p = 1/4
    random_finite_complex_big_exponent_floats_helper(
        16,
        1,
        32,
        1,
        1,
        4,
        &[
            "0x2.b47fd70a7E-254",
            "0x3.04E+34913873327i",
            "-0x3.c582E+10+0xb.a51b17298i",
            "-0x8.088f1c6456E-24",
            "0x0.0",
            "-0x2.1efbE-6702i",
            "0x4.cE-100-0x5.c282f70551daad89fc6e6E+7190129445i",
            "-0xa.898acda8bd177611220784951d5d68E+174+0x4.c01fa422819E-491i",
            "-0x8.0E-17490-0x2.cE-1115835i",
            "-0x1.927ea48c8e2dfcdd8E-96-0x0.0f390a3a8eeaf0c90ei",
            "0x2.0E-49-0x1.d104fdabd1E-937490409i",
            "-0x1.6E+254019-0x0.0000146di",
            "0x5.0f5dE-6+0x5.1cE+65i",
            "-0xe.c4E+465274306463210+0x0.6a0d81cac8i",
            "-0x3.af5E-57+0x4.60aE-95989761463172i",
            "0x1.0E+3+0x1.dac6dE+45i",
            "-0x1.c16cd55fa3eE+52",
            "0x0.0",
            "0x8.01b8E-7-0x0.003164i",
            "-0x12a3.06a08-0x4.e495d77336b78b1ea23d14E-53249i",
        ],
    );
}

#[test]
#[should_panic]
fn random_finite_complex_big_exponent_floats_fail_1() {
    let _ = random_finite_complex_big_exponent_floats(EXAMPLE_SEED, 1, 1, 0, 1, 1, 10);
}

#[test]
#[should_panic]
fn random_finite_complex_big_exponent_floats_fail_2() {
    let _ = random_finite_complex_big_exponent_floats(EXAMPLE_SEED, 1, 1, 1, 0, 1, 10);
}

#[test]
#[should_panic]
fn random_finite_complex_big_exponent_floats_fail_3() {
    let _ = random_finite_complex_big_exponent_floats(EXAMPLE_SEED, 1, 0, 2, 1, 1, 10);
}

#[test]
#[should_panic]
fn random_finite_complex_big_exponent_floats_fail_4() {
    let _ = random_finite_complex_big_exponent_floats(EXAMPLE_SEED, 1, 1, 2, 1, 11, 10);
}

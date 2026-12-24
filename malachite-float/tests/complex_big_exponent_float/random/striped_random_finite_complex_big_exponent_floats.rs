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

fn striped_random_finite_complex_big_exponent_floats_helper(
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
        striped_random_finite_complex_big_exponent_floats(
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
fn test_striped_random_finite_complex_big_exponent_floats() {
    // mean exponent bits = 1, mean stripe = 2, mean precision = 2, mean special p = 1/10
    striped_random_finite_complex_big_exponent_floats_helper(
        1,
        1,
        2,
        1,
        2,
        1,
        1,
        10,
        &[
            "0x0.00028+0x0.ci",
            "0x0.2i",
            "-0x0.c-0x1.4i",
            "-0x1.0-0x1.0i",
            "0x0.8+0x0.ci",
            "-0x0.95-0x0.ci",
            "-0x7.0i",
            "-0x0.04-0x0.e8i",
            "-0x1.8i",
            "-0x0.8+0x2.0E+1i",
            "0x4.0E+2-0x4.0i",
            "0x0.4+0x8.0i",
            "0x1.0-0x8.0i",
            "0x0.8-0x1.8i",
            "0xc.0i",
            "-0x0.8-0x0.8i",
            "0x0.4",
            "-0x2.0-0x1.8i",
            "0x0.4-0x2.8i",
            "-0x0.8-0x4.0E-9i",
        ],
    );
    // mean exponent bits = 4, mean stripe = 4, mean precision = 4, mean special p = 1/10
    striped_random_finite_complex_big_exponent_floats_helper(
        4,
        1,
        4,
        1,
        4,
        1,
        1,
        10,
        &[
            "0xe.0+0x0.03bf8bb8i",
            "0x8.0i",
            "-0x2.1E-17-0x2.0i",
            "-0x1.cf8E+508-0x0.0198i",
            "0x7.fE-14+0x0.2i",
            "-0x0.178-0x1.fE+120i",
            "-0x3.8E-13064i",
            "-0x0.01-0x0.03fei",
            "-0x0.ei",
            "-0x0.4+0x0.03ei",
            "0x1.0-0x3.8i",
            "0x2.0+0x0.8i",
            "0x0.d-0x0.1i",
            "0x38.0-0x4.4E+7i",
            "0xc.0i",
            "-0x1.0E-27-0x1.4i",
            "0x1.e",
            "-0x1.0E+4-0x1.f0eff2E+32i",
            "0x4.0-0x1.cE+4i",
            "-0x4.0-0x0.0000ci",
        ],
    );
    // mean exponent bits = 16, mean stripe = 16, mean precision = 32, mean special p = 1/4
    striped_random_finite_complex_big_exponent_floats_helper(
        16,
        1,
        16,
        1,
        32,
        1,
        1,
        4,
        &[
            "0x3.ffffffffE-256",
            "0x8.7cE+68585259015i",
            "-0x8.0E+15+0x8.0003ff82i",
            "-0x2.7fffff007fcE-32",
            "0x0.0",
            "-0x1.fffeE-8064i",
            "0x2.0E-128-0x1.000000000000fffffffffeE+4297063432i",
            "-0x1.1000fffc7f007fffffffffffffffff8E+128+0x1.ffff81fffffcE-448i",
            "-0x2.0E-16960-0x1.8E-2096128i",
            "-0x1.c0000000001E-64-0x0.0ff80300000007e00ei",
            "0x3.8E-40-0x1.0003ffffffcE-805044224i",
            "-0x8.0E+261127-0x0.0001i",
            "0x3.fE-8+0x8.0E+127i",
            "-0x1.fE+285873023221760+0x0.7ffffffff8i",
            "-0x2.001cE-64+0x1.f8E-140737354137600i",
            "0x1.8E+2+0x8.01E+63i",
            "-0x1.000fbfE+32",
            "0x0.0",
            "0x0.000177f-0x0.017ff8i",
            "-0xc03f.ff-0x1.7fffffff8000001ff00fff8E-32768i",
        ],
    );
}

#[test]
#[should_panic]
fn striped_random_finite_complex_big_exponent_floats_fail_1() {
    let _ =
        striped_random_finite_complex_big_exponent_floats(EXAMPLE_SEED, 1, 1, 2, 1, 0, 1, 1, 10);
}

#[test]
#[should_panic]
fn striped_random_finite_complex_big_exponent_floats_fail_2() {
    let _ =
        striped_random_finite_complex_big_exponent_floats(EXAMPLE_SEED, 1, 1, 2, 1, 1, 0, 1, 10);
}

#[test]
#[should_panic]
fn striped_random_finite_complex_big_exponent_floats_fail_3() {
    let _ =
        striped_random_finite_complex_big_exponent_floats(EXAMPLE_SEED, 1, 0, 2, 1, 2, 1, 1, 10);
}

#[test]
#[should_panic]
fn striped_random_finite_complex_big_exponent_floats_fail_4() {
    let _ =
        striped_random_finite_complex_big_exponent_floats(EXAMPLE_SEED, 1, 1, 1, 1, 2, 1, 1, 10);
}

#[test]
#[should_panic]
fn striped_random_finite_complex_big_exponent_floats_fail_5() {
    let _ =
        striped_random_finite_complex_big_exponent_floats(EXAMPLE_SEED, 1, 1, 2, 1, 2, 1, 11, 10);
}

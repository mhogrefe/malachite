// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use itertools::Itertools;
use malachite_base::random::EXAMPLE_SEED;
use malachite_float::ComparableComplexFloat;
use malachite_float::complex_float::random::striped_random_real_complex_floats;

fn striped_random_real_complex_floats_helper(
    mean_sci_exponent_abs_numerator: u64,
    mean_sci_exponent_abs_denominator: u64,
    mean_stripe_numerator: u64,
    mean_stripe_denominator: u64,
    mean_precision_numerator: u64,
    mean_precision_denominator: u64,
    mean_special_p_numerator: u64,
    mean_special_p_denominator: u64,
    expected_values: &[&str],
) {
    assert_eq!(
        striped_random_real_complex_floats(
            EXAMPLE_SEED,
            mean_sci_exponent_abs_numerator,
            mean_sci_exponent_abs_denominator,
            mean_stripe_numerator,
            mean_stripe_denominator,
            mean_precision_numerator,
            mean_precision_denominator,
            mean_special_p_numerator,
            mean_special_p_denominator,
        )
        .take(20)
        .inspect(|z| assert!(z.is_valid()))
        .map(|z| ComparableComplexFloat(z).to_string())
        .collect_vec(),
        expected_values
    );
}

#[test]
fn test_striped_random_real_complex_floats() {
    // mean sci exponent = 1, mean stripe = 8, mean precision = 2, mean special p = 1/10
    striped_random_real_complex_floats_helper(
        1,
        1,
        8,
        1,
        2,
        1,
        1,
        10,
        &[
            "1.0#1", "0.25#1", "0.0", "NaN", "-0.25#1", "-1.0#2", "-1.0#1", "-1.5#2", "2.0#1",
            "0.25#1", "-1.0#3", "-0.25#2", "-2.0#1", "Infinity", "-0.50#1", "-1.5#2", "-0.25#2",
            "NaN", "0.50#1", "-0.0",
        ],
    );
    // mean sci exponent = 1, mean stripe = 16, mean precision = 32, mean special p = 1/10
    striped_random_real_complex_floats_helper(
        1,
        1,
        16,
        1,
        32,
        1,
        1,
        10,
        &[
            "1.9999990#21",
            "0.25024408102#31",
            "0.0",
            "NaN",
            "-0.4999981#18",
            "-1.9999999851#31",
            "-1.000000469284714199602597#78",
            "-1.00048822#25",
            "2.24988#15",
            "0.25#1",
            "-1.0077972416183911264#61",
            "-0.49999624397742082475992#72",
            "-3.0#2",
            "Infinity",
            "-0.50000190734772#40",
            "-1.03027343750000017344524264676614830#114",
            "-0.4999847412#27",
            "NaN",
            "0.999999999985448084772#66",
            "-0.0",
        ],
    );
    // mean sci exponent = 32, mean stripe = 8, mean precision = 4, mean special p = 1/4
    striped_random_real_complex_floats_helper(
        32,
        1,
        8,
        1,
        4,
        1,
        1,
        4,
        &[
            "NaN",
            "5.2e5#1",
            "2.7e11#2",
            "Infinity",
            "9.8e4#2",
            "-1.6e57#3",
            "NaN",
            "-0.11#3",
            "Infinity",
            "-Infinity",
            "-0.0",
            "NaN",
            "-11.992#11",
            "5.24e-10#4",
            "0.0",
            "-0.0",
            "-9.4e8#3",
            "-0.0",
            "-0.062#1",
            "-3.6e-15#2",
        ],
    );
}

#[test]
#[should_panic]
fn striped_random_real_complex_floats_fail_1() {
    let _ = striped_random_real_complex_floats(EXAMPLE_SEED, 1, 0, 2, 1, 2, 1, 1, 10);
}

#[test]
#[should_panic]
fn striped_random_real_complex_floats_fail_2() {
    let _ = striped_random_real_complex_floats(EXAMPLE_SEED, 0, 1, 2, 1, 2, 1, 1, 10);
}

#[test]
#[should_panic]
fn striped_random_real_complex_floats_fail_3() {
    let _ = striped_random_real_complex_floats(EXAMPLE_SEED, 1, 1, 2, 1, 1, 0, 1, 10);
}

#[test]
#[should_panic]
fn striped_random_real_complex_floats_fail_4() {
    let _ = striped_random_real_complex_floats(EXAMPLE_SEED, 1, 1, 2, 1, 1, 1, 1, 10);
}

#[test]
#[should_panic]
fn striped_random_real_complex_floats_fail_5() {
    let _ = striped_random_real_complex_floats(EXAMPLE_SEED, 1, 1, 2, 3, 2, 1, 1, 10);
}

#[test]
#[should_panic]
fn striped_random_real_complex_floats_fail_6() {
    let _ = striped_random_real_complex_floats(EXAMPLE_SEED, 1, 1, 1, 0, 2, 1, 1, 10);
}

#[test]
#[should_panic]
fn striped_random_real_complex_floats_fail_7() {
    let _ = striped_random_real_complex_floats(EXAMPLE_SEED, 1, 1, 2, 1, 2, 1, 1, 0);
}

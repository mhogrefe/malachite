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
use malachite_float::complex_float::random::striped_random_complex_floats;

fn striped_random_complex_floats_helper(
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
        striped_random_complex_floats(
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
fn test_striped_random_complex_floats() {
    // mean sci exponent = 1, mean stripe = 8, mean precision = 2, mean special p = 1/10
    striped_random_complex_floats_helper(
        1,
        1,
        8,
        1,
        2,
        1,
        1,
        10,
        &[
            "0.25#1+1.0#1i",
            "NaN",
            "-1.0#2-0.25#1i",
            "-1.5#2-1.0#1i",
            "0.25#1+2.0#1i",
            "-0.25#2-1.0#3i",
            "Infinity-2.0#1i",
            "-1.5#2-0.50#1i",
            "NaN-0.25#2i",
            "-0.0+0.50#1i",
            "0.50#1-0.12#2i",
            "6.0#2+6.0#2i",
            "16.0#1-1.8#3i",
            "1.5#2-1.8#3i",
            "Infinity+1.75#5i",
            "-48.0#2-0.50#1i",
            "6.0#2-Infinity*i",
            "-1.0#2-0.50#1i",
            "1.94#5-0.12#1i",
            "-0.0-1.0#1i",
        ],
    );
    // mean sci exponent = 1, mean stripe = 16, mean precision = 32, mean special p = 1/10
    striped_random_complex_floats_helper(
        1,
        1,
        16,
        1,
        32,
        1,
        1,
        10,
        &[
            "0.25024408102#31+1.9999990#21i",
            "NaN",
            "-1.9999999851#31-0.4999981#18i",
            "-1.00048822#25-1.000000469284714199602597#78i",
            "0.25#1+2.24988#15i",
            "-0.49999624397742082475992#72-1.0077972416183911264#61i",
            "Infinity-3.0#2i",
            "-1.03027343750000017344524264676614830#114-0.50000190734772#40i",
            "NaN-0.4999847412#27i",
            "-0.0+0.999999999985448084772#66i",
            "0.52929688#22-0.218750#16i",
            "4.031249970#28+4.109#9i",
            "31.50002861024404410186#69-1.00097656249999994459684562471443523#114i",
            "1.996109#17-1.94#5i",
            "Infinity+1.4922485342285653972527#70i",
            "-32.0000072112#36-0.500972747918695#46i",
            "4.1231689380929#42-Infinity*i",
            "-1.99999952#24-0.994133934406804087303#64i",
            "1.9980#10-0.125#4i",
            "-0.0-1.9998779#20i",
        ],
    );
    // mean sci exponent = 32, mean stripe = 8, mean precision = 4, mean special p = 1/4
    striped_random_complex_floats_helper(
        32,
        1,
        8,
        1,
        4,
        1,
        1,
        4,
        &[
            "5.2e5#1+NaN*i",
            "Infinity+2.7e11#2i",
            "-1.6e57#3+9.8e4#2i",
            "-0.11#3+NaN*i",
            "-Infinity+Infinity*i",
            "NaN-0.0i",
            "5.24e-10#4-11.992#11i",
            "-0.0",
            "-0.0-9.4e8#3i",
            "-3.6e-15#2-0.062#1i",
            "8.26e6#6-6.6e-37#3i",
            "-9.3e-10#3-2.0e15#3i",
            "2.0#2+0.00049#1i",
            "-4.8e-7#1+32.0#1i",
            "-0.0+0.0039#1i",
            "4.7e-10#1",
            "-0.0+Infinity*i",
            "Infinity+Infinity*i",
            "-0.000015#2i",
            "-2.1e9#1-2.00e-11#4i",
        ],
    );
}

#[test]
#[should_panic]
fn striped_random_complex_floats_fail_1() {
    let _ = striped_random_complex_floats(EXAMPLE_SEED, 1, 0, 2, 1, 2, 1, 1, 10);
}

#[test]
#[should_panic]
fn striped_random_complex_floats_fail_2() {
    let _ = striped_random_complex_floats(EXAMPLE_SEED, 0, 1, 2, 1, 2, 1, 1, 10);
}

#[test]
#[should_panic]
fn striped_random_complex_floats_fail_3() {
    let _ = striped_random_complex_floats(EXAMPLE_SEED, 1, 1, 2, 1, 1, 0, 1, 10);
}

#[test]
#[should_panic]
fn striped_random_complex_floats_fail_4() {
    let _ = striped_random_complex_floats(EXAMPLE_SEED, 1, 1, 2, 1, 1, 1, 1, 10);
}

#[test]
#[should_panic]
fn striped_random_complex_floats_fail_5() {
    let _ = striped_random_complex_floats(EXAMPLE_SEED, 1, 1, 2, 3, 2, 1, 1, 10);
}

#[test]
#[should_panic]
fn striped_random_complex_floats_fail_6() {
    let _ = striped_random_complex_floats(EXAMPLE_SEED, 1, 1, 1, 0, 2, 1, 1, 10);
}

#[test]
#[should_panic]
fn striped_random_complex_floats_fail_7() {
    let _ = striped_random_complex_floats(EXAMPLE_SEED, 1, 1, 2, 1, 2, 1, 1, 0);
}

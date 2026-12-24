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
use malachite_float::complex_float::random::striped_random_finite_complex_floats;

fn striped_random_finite_complex_floats_helper(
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
        striped_random_finite_complex_floats(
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
fn test_striped_random_finite_complex_floats() {
    // mean sci exponent = 1, mean stripe = 8, mean precision = 2, mean special p = 1/10
    striped_random_finite_complex_floats_helper(
        1,
        1,
        8,
        1,
        2,
        1,
        1,
        10,
        &[
            "-1.2#3-3.0#3i",
            "1.12#5-2.0#2i",
            "1.0#3-1.5#2i",
            "-0.25#3-2.0#1i",
            "0.75#2-1.0#1i",
            "0.2617#9",
            "-0.594#5-1.2#3i",
            "-6.0#2+8.0#1i",
            "-0.25#1-2.0#2i",
            "-0.50#2-0.50#2i",
            "1.0#1+2.0#1i",
            "-0.50#1-0.062#1i",
            "-1.0#1+1.5#2i",
            "0.12#2-3.0#2i",
            "-0.50#2+0.062#1i",
            "1.0#1-6.0#2i",
            "1.0#1-1.8#3i",
            "-8.0#1+0.25#2i",
            "-1.00#4+0.75#2i",
            "-28.0#3+1.000#7i",
        ],
    );
    // mean sci exponent = 1, mean stripe = 16, mean precision = 32, mean special p = 1/10
    striped_random_finite_complex_floats_helper(
        1,
        1,
        16,
        1,
        32,
        1,
        1,
        10,
        &[
            "-1.0605#10-3.999999999767#39i",
            "1.000000#18-2.000015251455#39i",
            "1.999969#19-1.24999997025577#44i",
            "-0.250#6-2.000000000000007105427357588#89i",
            "0.53125762898662376443326138542033731919#122-1.999992489814744#47i",
            "0.375#4",
            "-0.9980497360229509673987#67-1.0#1i",
            "-4.0002441406241#43+14.00000000000045474735#69i",
            "-0.25000#13-3.5000#10i",
            "-0.5000#9-0.500#5i",
            "1.999999999971#38+3.9375000#20i",
            "-0.984375#14-0.12109#11i",
            "-1.0004883#22+1.00021#16i",
            "0.125030033290386#45-3.0#2i",
            "-0.7342529#17+0.0937424#14i",
            "1.5019530058#30-5.9999999995343387196176550520#90i",
            "1.0019531249993161#51-1.999992#18i",
            "-15.992187604308128#52+0.38#3i",
            "-1.9998779#23+0.98535156442085281014442361#80i",
            "-16.000121625138490347864#73+1.0#2i",
        ],
    );
    // mean sci exponent = 32, mean stripe = 8, mean precision = 4, mean special p = 1/4
    striped_random_finite_complex_floats_helper(
        32,
        1,
        8,
        1,
        4,
        1,
        1,
        4,
        &[
            "-1.8e-11#3-4295.78418#24i",
            "1.8e-12#1-0.0i",
            "-3.07e3#4i",
            "-0.492#6-0.0i",
            "2.274e-13#9-0.0i",
            "0.50#2+2.91038e-11#15i",
            "-0.0-4160.0#7i",
            "-0.0+1.85e-6#5i",
            "-0.0-30.50#8i",
            "-1.645e4#9-9.6e-48#3i",
            "4.1e-10#3+1.7e-18#1i",
            "-0.0-3.52e13#6i",
            "-0.0",
            "5.42e-20#5-8.6e9#3i",
            "-0.500#4+0.12#1i",
            "1.1e-16#2-0.0i",
            "1.5e20#1-0.0i",
            "-4.53e24#5",
            "-1.31e5#5+3.54e47#5i",
            "-12.0#2",
        ],
    );
}

#[test]
#[should_panic]
fn striped_random_finite_complex_floats_fail_1() {
    let _ = striped_random_finite_complex_floats(EXAMPLE_SEED, 1, 0, 2, 1, 2, 1, 1, 10);
}

#[test]
#[should_panic]
fn striped_random_finite_complex_floats_fail_2() {
    let _ = striped_random_finite_complex_floats(EXAMPLE_SEED, 0, 1, 2, 1, 2, 1, 1, 10);
}

#[test]
#[should_panic]
fn striped_random_finite_complex_floats_fail_3() {
    let _ = striped_random_finite_complex_floats(EXAMPLE_SEED, 1, 1, 2, 1, 1, 0, 1, 10);
}

#[test]
#[should_panic]
fn striped_random_finite_complex_floats_fail_4() {
    let _ = striped_random_finite_complex_floats(EXAMPLE_SEED, 1, 1, 2, 1, 1, 1, 1, 10);
}

#[test]
#[should_panic]
fn striped_random_finite_complex_floats_fail_5() {
    let _ = striped_random_finite_complex_floats(EXAMPLE_SEED, 1, 1, 2, 3, 2, 1, 1, 10);
}

#[test]
#[should_panic]
fn striped_random_finite_complex_floats_fail_6() {
    let _ = striped_random_finite_complex_floats(EXAMPLE_SEED, 1, 1, 1, 0, 2, 1, 1, 10);
}

#[test]
#[should_panic]
fn striped_random_finite_complex_floats_fail_7() {
    let _ = striped_random_finite_complex_floats(EXAMPLE_SEED, 1, 1, 2, 1, 2, 1, 1, 0);
}

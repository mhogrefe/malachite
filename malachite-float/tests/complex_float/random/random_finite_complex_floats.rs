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
use malachite_float::complex_float::random::random_finite_complex_floats;

fn random_finite_complex_floats_helper(
    mean_sci_exponent_abs_numerator: u64,
    mean_sci_exponent_abs_denominator: u64,
    mean_precision_numerator: u64,
    mean_precision_denominator: u64,
    mean_special_p_numerator: u64,
    mean_special_p_denominator: u64,
    expected_values: &[&str],
) {
    assert_eq!(
        random_finite_complex_floats(
            EXAMPLE_SEED,
            mean_sci_exponent_abs_numerator,
            mean_sci_exponent_abs_denominator,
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
fn test_random_finite_complex_floats() {
    // mean sci exponent = 1, mean precision = 2, mean special p = 1/10
    random_finite_complex_floats_helper(
        1,
        1,
        2,
        1,
        1,
        10,
        &[
            "-1.0#3-3.0#3i",
            "1.12#5-2.0#2i",
            "1.5#3-1.0#2i",
            "-0.31#3-2.0#1i",
            "0.75#2-1.0#1i",
            "0.3379#9",
            "-0.594#5-1.2#3i",
            "-6.0#2+8.0#1i",
            "-0.25#1-3.0#2i",
            "-0.50#2-0.75#2i",
            "1.0#1+2.0#1i",
            "-0.50#1-0.062#1i",
            "-1.0#1+1.0#2i",
            "0.19#2-2.0#2i",
            "-0.50#2+0.062#1i",
            "1.0#1-4.0#2i",
            "1.0#1-1.0#3i",
            "-8.0#1+0.25#2i",
            "-1.00#4+0.75#2i",
            "-20.0#3+1.719#7i",
        ],
    );
    // mean sci exponent = 1, mean precision = 32, mean special p = 1/10
    random_finite_complex_floats_helper(
        1,
        1,
        32,
        1,
        1,
        10,
        &[
            "-1.5078#10-2.705075683640#39i",
            "1.885757#18-2.911236154468#39i",
            "1.060509#19-1.00417921239091#44i",
            "-0.297#6-2.879905433081991855258419425#89i",
            "0.65857963882064562115535360451055865159#122-1.187620701414190#47i",
            "0.344#4",
            "-0.9514257705147281608249#67-1.0#1i",
            "-7.2659296205420#43+12.57795932247375923665#69i",
            "-0.31915#13-2.0000#10i",
            "-0.6387#9-0.688#5i",
            "1.657074401883#38+2.5300064#20i",
            "-0.547180#14-0.11536#11i",
            "-1.8545961#22+1.84241#16i",
            "0.219445864659505#45-2.0#2i",
            "-0.5004196#17+0.0964661#14i",
            "1.1648012418#30-4.8929114013942280203515048427#90i",
            "1.7176624664660221#51-1.429565#18i",
            "-8.3312910195403518#52+0.31#3i",
            "-1.0041411#23+0.85966615881055338057965668#80i",
            "-16.500904352378958011436#73+1.5#2i",
        ],
    );
    // mean sci exponent = 32, mean precision = 4, mean special p = 1/4
    random_finite_complex_floats_helper(
        32,
        1,
        4,
        1,
        1,
        4,
        &[
            "-1.5e-11#3-8028.16309#24i",
            "1.8e-12#1-0.0i",
            "-2.56e3#4i",
            "-0.422#6-0.0i",
            "4.459e-13#9-0.0i",
            "0.75#2+4.16520e-11#15i",
            "-0.0-4480.0#7i",
            "-0.0+1.49e-6#5i",
            "-0.0-27.25#8i",
            "-2.170e4#9-6.8e-48#3i",
            "4.1e-10#3+1.7e-18#1i",
            "-0.0-6.49e13#6i",
            "-0.0",
            "8.47e-20#5-8.6e9#3i",
            "-0.500#4+0.12#1i",
            "1.7e-16#2-0.0i",
            "1.5e20#1-0.0i",
            "-3.48e24#5",
            "-1.64e5#5+2.97e47#5i",
            "-8.0#2",
        ],
    );
}

#[test]
#[should_panic]
fn random_finite_complex_floats_fail_1() {
    let _ = random_finite_complex_floats(EXAMPLE_SEED, 1, 0, 2, 1, 1, 10);
}

#[test]
#[should_panic]
fn random_finite_complex_floats_fail_2() {
    let _ = random_finite_complex_floats(EXAMPLE_SEED, 0, 1, 2, 1, 1, 10);
}

#[test]
#[should_panic]
fn random_finite_complex_floats_fail_3() {
    let _ = random_finite_complex_floats(EXAMPLE_SEED, 1, 1, 1, 0, 1, 10);
}

#[test]
#[should_panic]
fn random_finite_complex_floats_fail_4() {
    let _ = random_finite_complex_floats(EXAMPLE_SEED, 1, 1, 1, 1, 1, 10);
}

#[test]
#[should_panic]
fn random_finite_complex_floats_fail_5() {
    let _ = random_finite_complex_floats(EXAMPLE_SEED, 1, 1, 2, 1, 1, 0);
}

#[test]
#[should_panic]
fn random_finite_complex_floats_fail_6() {
    let _ = random_finite_complex_floats(EXAMPLE_SEED, 1, 1, 2, 1, 2, 1);
}

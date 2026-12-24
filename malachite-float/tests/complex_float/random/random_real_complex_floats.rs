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
use malachite_float::complex_float::random::random_real_complex_floats;

fn random_real_complex_floats_helper(
    mean_sci_exponent_abs_numerator: u64,
    mean_sci_exponent_abs_denominator: u64,
    mean_precision_numerator: u64,
    mean_precision_denominator: u64,
    mean_special_p_numerator: u64,
    mean_special_p_denominator: u64,
    expected_values: &[&str],
) {
    assert_eq!(
        random_real_complex_floats(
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
fn test_random_real_complex_floats() {
    // mean sci exponent = 1, mean precision = 2, mean special p = 1/10
    random_real_complex_floats_helper(
        1,
        1,
        2,
        1,
        1,
        10,
        &[
            "1.0#1", "0.25#1", "0.0", "NaN", "-0.25#1", "-1.0#2", "-1.0#1", "-1.5#2", "2.0#1",
            "0.25#1", "-1.0#3", "-0.25#2", "-2.0#1", "Infinity", "-0.50#1", "-1.0#2", "-0.38#2",
            "NaN", "0.50#1", "-0.0",
        ],
    );
    // mean sci exponent = 1, mean precision = 32, mean special p = 1/10
    random_real_complex_floats_helper(
        1,
        1,
        32,
        1,
        1,
        10,
        &[
            "1.5755863#21",
            "0.37792224367#31",
            "0.0",
            "NaN",
            "-0.3861046#18",
            "-1.1234034840#31",
            "-1.890090165230872378469231#78",
            "-1.53150541#25",
            "2.26160#15",
            "0.25#1",
            "-1.1190368311293111409#61",
            "-0.46019085770799227241563#72",
            "-2.0#2",
            "Infinity",
            "-0.63832409695442#40",
            "-1.30980537912440282624152756519094257#114",
            "-0.3912058808#27",
            "NaN",
            "0.646179388489013920423#66",
            "-0.0",
        ],
    );
    // mean sci exponent = 32, mean precision = 4, mean special p = 1/4
    random_real_complex_floats_helper(
        32,
        1,
        4,
        1,
        1,
        4,
        &[
            "NaN",
            "5.2e5#1",
            "4.1e11#2",
            "Infinity",
            "6.6e4#2",
            "-2.4e57#3",
            "NaN",
            "-0.062#3",
            "Infinity",
            "-Infinity",
            "-0.0",
            "NaN",
            "-8.9609#11",
            "7.57e-10#4",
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
fn random_real_complex_floats_fail_1() {
    let _ = random_real_complex_floats(EXAMPLE_SEED, 1, 0, 2, 1, 1, 10);
}

#[test]
#[should_panic]
fn random_real_complex_floats_fail_2() {
    let _ = random_real_complex_floats(EXAMPLE_SEED, 0, 1, 2, 1, 1, 10);
}

#[test]
#[should_panic]
fn random_real_complex_floats_fail_3() {
    let _ = random_real_complex_floats(EXAMPLE_SEED, 1, 1, 1, 0, 1, 10);
}

#[test]
#[should_panic]
fn random_real_complex_floats_fail_4() {
    let _ = random_real_complex_floats(EXAMPLE_SEED, 1, 1, 1, 1, 1, 10);
}

#[test]
#[should_panic]
fn random_real_complex_floats_fail_5() {
    let _ = random_real_complex_floats(EXAMPLE_SEED, 1, 1, 2, 1, 1, 0);
}

#[test]
#[should_panic]
fn random_real_complex_floats_fail_6() {
    let _ = random_real_complex_floats(EXAMPLE_SEED, 1, 1, 2, 1, 2, 1);
}

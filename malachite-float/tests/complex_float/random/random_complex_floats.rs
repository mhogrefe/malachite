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
use malachite_float::complex_float::random::random_complex_floats;

fn random_complex_floats_helper(
    mean_sci_exponent_abs_numerator: u64,
    mean_sci_exponent_abs_denominator: u64,
    mean_precision_numerator: u64,
    mean_precision_denominator: u64,
    mean_special_p_numerator: u64,
    mean_special_p_denominator: u64,
    expected_values: &[&str],
) {
    assert_eq!(
        random_complex_floats(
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
fn test_random_complex_floats() {
    // mean sci exponent = 1, mean precision = 2, mean special p = 1/10
    random_complex_floats_helper(
        1,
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
            "-1.0#2-0.50#1i",
            "NaN-0.38#2i",
            "-0.0+0.50#1i",
            "0.50#1-0.12#2i",
            "4.0#2+4.0#2i",
            "16.0#1-1.8#3i",
            "1.0#2-1.2#3i",
            "Infinity+1.62#5i",
            "-48.0#2-0.50#1i",
            "4.0#2-Infinity*i",
            "-1.5#2-0.50#1i",
            "1.56#5-0.12#1i",
            "-0.0-1.0#1i",
        ],
    );
    // mean sci exponent = 1, mean precision = 32, mean special p = 1/10
    random_complex_floats_helper(
        1,
        1,
        32,
        1,
        1,
        10,
        &[
            "0.37792224367#31+1.5755863#21i",
            "NaN",
            "-1.1234034840#31-0.3861046#18i",
            "-1.53150541#25-1.890090165230872378469231#78i",
            "0.25#1+2.26160#15i",
            "-0.46019085770799227241563#72-1.1190368311293111409#61i",
            "Infinity-2.0#2i",
            "-1.30980537912440282624152756519094257#114-0.63832409695442#40i",
            "NaN-0.3912058808#27i",
            "-0.0+0.646179388489013920423#66i",
            "0.85118198#22-0.197140#16i",
            "5.779020190#28+4.141#9i",
            "24.36395495680376104838#69-1.52221798183876167621859268888397930#114i",
            "1.417404#17-1.50#5i",
            "Infinity+1.2956295324261065581624#70i",
            "-49.0139203733#36-0.958010440583294#46i",
            "4.0778829465562#42-Infinity*i",
            "-1.92337596#24-0.883568456529897706562#64i",
            "1.7207#10-0.234#4i",
            "-0.0-1.7795620#20i",
        ],
    );
    // mean sci exponent = 32, mean precision = 4, mean special p = 1/4
    random_complex_floats_helper(
        32,
        1,
        4,
        1,
        1,
        4,
        &[
            "5.2e5#1+NaN*i",
            "Infinity+4.1e11#2i",
            "-2.4e57#3+6.6e4#2i",
            "-0.062#3+NaN*i",
            "-Infinity+Infinity*i",
            "NaN-0.0i",
            "7.57e-10#4-8.9609#11i",
            "-0.0",
            "-0.0-9.4e8#3i",
            "-3.6e-15#2-0.062#1i",
            "5.64e6#6-5.6e-37#3i",
            "-1.6e-9#3-1.1e15#3i",
            "2.0#2+0.00049#1i",
            "-4.8e-7#1+32.0#1i",
            "-0.0+0.0039#1i",
            "4.7e-10#1",
            "-0.0+Infinity*i",
            "Infinity+Infinity*i",
            "-0.000015#2i",
            "-2.1e9#1-1.64e-11#4i",
        ],
    );
}

#[test]
#[should_panic]
fn random_complex_floats_fail_1() {
    let _ = random_complex_floats(EXAMPLE_SEED, 1, 0, 2, 1, 1, 10);
}

#[test]
#[should_panic]
fn random_complex_floats_fail_2() {
    let _ = random_complex_floats(EXAMPLE_SEED, 0, 1, 2, 1, 1, 10);
}

#[test]
#[should_panic]
fn random_complex_floats_fail_3() {
    let _ = random_complex_floats(EXAMPLE_SEED, 1, 1, 1, 0, 1, 10);
}

#[test]
#[should_panic]
fn random_complex_floats_fail_4() {
    let _ = random_complex_floats(EXAMPLE_SEED, 1, 1, 1, 1, 1, 10);
}

#[test]
#[should_panic]
fn random_complex_floats_fail_5() {
    let _ = random_complex_floats(EXAMPLE_SEED, 1, 1, 2, 1, 1, 0);
}

#[test]
#[should_panic]
fn random_complex_floats_fail_6() {
    let _ = random_complex_floats(EXAMPLE_SEED, 1, 1, 2, 1, 2, 1);
}

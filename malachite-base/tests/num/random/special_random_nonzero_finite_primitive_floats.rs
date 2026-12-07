// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::float::NiceFloat;
use malachite_base::num::random::special_random_nonzero_finite_primitive_floats;
use malachite_base::random::EXAMPLE_SEED;
use malachite_base::test_util::num::random::special_random_primitive_floats_helper_helper;
use malachite_base::test_util::stats::moments::{CheckedToF64, MomentStats};
use std::panic::catch_unwind;

fn special_random_nonzero_finite_primitive_floats_helper<T: CheckedToF64 + PrimitiveFloat>(
    mean_exponent_numerator: u64,
    mean_exponent_denominator: u64,
    mean_precision_numerator: u64,
    mean_precision_denominator: u64,
    expected_values: &[T],
    expected_common_values: &[(T, usize)],
    expected_median: (T, Option<T>),
    expected_moment_stats: MomentStats,
) {
    special_random_primitive_floats_helper_helper(
        special_random_nonzero_finite_primitive_floats::<T>(
            EXAMPLE_SEED,
            mean_exponent_numerator,
            mean_exponent_denominator,
            mean_precision_numerator,
            mean_precision_denominator,
        ),
        expected_values,
        expected_common_values,
        expected_median,
        expected_moment_stats,
    );
}

#[test]
fn test_special_random_nonzero_finite_primitive_floats() {
    // f32, mean abs of exponent = 1/64, mean precision = 65/64
    let values = &[
        -1.5, -1.0, -1.0, 1.0, -1.0, 1.0, -1.0, -1.0, -1.0, 1.0, 1.0, 1.0, -1.0, -1.0, 1.0, -1.0,
        -1.0, -1.0, -1.0, -1.0, 1.0, 1.0, -1.0, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, -1.0, -1.0, 1.0,
        -1.0, 1.0, 1.0, -1.5, 1.0, -1.0, 1.0, -1.0, 1.0, 1.0, 1.5, -1.0, 1.0, 1.0, -1.0, 1.0, 1.0,
        1.0,
    ];
    let common_values = &[
        (1.0, 477973),
        (-1.0, 476861),
        (-2.0, 7466),
        (-0.5, 7392),
        (2.0, 7349),
        (0.5, 7324),
        (-1.5, 7282),
        (1.5, 7235),
        (-0.25, 126),
        (3.0, 122),
        (4.0, 118),
        (0.25, 116),
        (-0.75, 107),
        (0.75, 101),
        (-3.0, 99),
        (-4.0, 91),
        (-1.25, 62),
        (1.75, 55),
        (-1.75, 49),
        (1.25, 46),
    ];
    let sample_median = (0.5, None);
    let sample_moment_stats = MomentStats {
        mean: NiceFloat(0.0009386249999999756),
        standard_deviation: NiceFloat(1.0279475625168306),
        skewness: NiceFloat(-0.0008146861861482558),
        excess_kurtosis: NiceFloat(-1.78820811548667),
    };
    special_random_nonzero_finite_primitive_floats_helper::<f32>(
        1,
        64,
        65,
        64,
        values,
        common_values,
        sample_median,
        sample_moment_stats,
    );

    // f32, mean abs of exponent = 1, mean precision = 2
    let values = &[
        -10.0, -1.0, -0.75, 6.0, -3.0, 1.0, -2.0, -0.5, -0.5, 2.0, 48.0, 0.5, -1.0, -3.0, 0.5625,
        -1.0, -0.125, -1.0, -0.03125, -1.0, 1.375, 1.75, -0.75, -1.0, 1.75, -0.25, -0.75, 3.0, 1.0,
        -12.0, -1.0, 1.0, -0.25, 0.265625, 3.0, -4.0, 4.0, -1.0, 0.125, -1.5, 3.0, 4.0, 8.0,
        -0.875, 1.0, 1.0, -0.625, 0.125, 0.15625, 1.0,
    ];
    let common_values = &[
        (1.0, 84112),
        (-1.0, 83842),
        (0.5, 41826),
        (2.0, 41787),
        (-0.5, 41782),
        (1.5, 41648),
        (-2.0, 41413),
        (-1.5, 41198),
        (-4.0, 21098),
        (0.25, 21016),
        (-0.25, 20935),
        (-3.0, 20916),
        (-0.75, 20882),
        (3.0, 20750),
        (0.75, 20698),
        (4.0, 20587),
        (-6.0, 10594),
        (0.125, 10556),
        (-0.375, 10484),
        (0.375, 10464),
    ];
    let sample_median = (0.001953125, None);
    let sample_moment_stats = MomentStats {
        mean: NiceFloat(-0.9921142521964245),
        standard_deviation: NiceFloat(1938.2451428340603),
        skewness: NiceFloat(-466.9702810805258),
        excess_kurtosis: NiceFloat(471591.81572034495),
    };
    special_random_nonzero_finite_primitive_floats_helper::<f32>(
        1,
        1,
        2,
        1,
        values,
        common_values,
        sample_median,
        sample_moment_stats,
    );

    // f32, mean abs of exponent = 10, mean precision = 10
    let values = &[
        -78912.0,
        -0.0178833,
        -14021632.0,
        0.013671875,
        -0.023071289,
        2.8330078,
        -2.890625,
        -0.6640625,
        -8192.0,
        11.894531,
        0.0234375,
        448.0,
        -1111.4375,
        -0.00058486965,
        49152.0,
        -5.224347e-5,
        -31.131233,
        -116.0,
        -736.0,
        -408.0,
        6895108000.0,
        0.0052490234,
        -20.0,
        -0.3125,
        9874.0,
        -0.1807077,
        -41871.08,
        0.00390625,
        15368.0,
        -3.5762787e-6,
        -0.20703125,
        1.1444092e-5,
        -0.0010986328,
        11.125,
        5.698204e-5,
        -1.0,
        0.28125,
        -152.0,
        0.01953125,
        -78.0,
        0.234375,
        0.027404785,
        12.0,
        -0.0018157959,
        3.0,
        6.802237e19,
        -0.00012207031,
        8827.0,
        1.1197005e-13,
        0.21191406,
    ];
    let common_values = &[
        (1.0, 2575),
        (-1.0, 2570),
        (-2.0, 2430),
        (1.5, 2345),
        (2.0, 2335),
        (-0.5, 2335),
        (0.5, 2328),
        (-1.5, 2320),
        (-4.0, 2174),
        (-0.25, 2170),
        (-3.0, 2150),
        (4.0, 2125),
        (0.75, 2103),
        (3.0, 2078),
        (-0.75, 2036),
        (8.0, 2019),
        (0.25, 2008),
        (6.0, 1990),
        (-8.0, 1985),
        (0.125, 1951),
    ];
    let sample_median = (1.395433e-20, Some(1.4030638e-20));
    let sample_moment_stats = MomentStats {
        mean: NiceFloat(1.4364127303392912e32),
        standard_deviation: NiceFloat(2.1935411627686867e35),
        skewness: NiceFloat(897.9145337278932),
        excess_kurtosis: NiceFloat(886860.6890120519),
    };
    special_random_nonzero_finite_primitive_floats_helper::<f32>(
        10,
        1,
        10,
        1,
        values,
        common_values,
        sample_median,
        sample_moment_stats,
    );

    // f64, mean abs of exponent = 1/64, mean precision = 65/64
    let values = &[
        -1.5, -1.0, -1.0, 1.0, -1.0, 1.0, -1.0, -1.0, -1.0, 1.0, 1.0, 1.0, -1.0, -1.0, 1.0, -1.0,
        -1.0, -1.0, -1.0, -1.0, 1.0, 1.0, -1.0, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, -1.0, -1.0, 1.0,
        -1.0, 1.0, 1.0, -1.5, 1.0, -1.0, 1.0, -1.0, 1.0, 1.0, 1.5, -1.0, 1.0, 1.0, -1.0, 1.0, 1.0,
        1.0,
    ];
    let common_values = &[
        (1.0, 477973),
        (-1.0, 476861),
        (-2.0, 7466),
        (-0.5, 7392),
        (2.0, 7349),
        (0.5, 7324),
        (-1.5, 7282),
        (1.5, 7235),
        (-0.25, 126),
        (3.0, 122),
        (4.0, 118),
        (0.25, 116),
        (-0.75, 107),
        (0.75, 101),
        (-3.0, 99),
        (-4.0, 91),
        (-1.25, 62),
        (1.75, 55),
        (-1.75, 49),
        (1.25, 46),
    ];
    let sample_median = (0.5, None);
    let sample_moment_stats = MomentStats {
        mean: NiceFloat(0.0009386249999999756),
        standard_deviation: NiceFloat(1.0279475625168306),
        skewness: NiceFloat(-0.0008146861861482558),
        excess_kurtosis: NiceFloat(-1.78820811548667),
    };
    special_random_nonzero_finite_primitive_floats_helper::<f64>(
        1,
        64,
        65,
        64,
        values,
        common_values,
        sample_median,
        sample_moment_stats,
    );

    // f64, mean abs of exponent = 1, mean precision = 2
    let values = &[
        -10.0, -1.0, -0.75, 6.0, -3.0, 1.0, -2.0, -0.5, -0.5, 2.0, 48.0, 0.5, -1.0, -3.0, 0.5625,
        -1.0, -0.125, -1.0, -0.03125, -1.0, 1.375, 1.75, -0.75, -1.0, 1.75, -0.25, -0.75, 3.0, 1.0,
        -12.0, -1.0, 1.0, -0.25, 0.265625, 3.0, -4.0, 4.0, -1.0, 0.125, -1.5, 3.0, 4.0, 8.0,
        -0.875, 1.0, 1.0, -0.625, 0.125, 0.15625, 1.0,
    ];
    let common_values = &[
        (1.0, 84112),
        (-1.0, 83842),
        (0.5, 41826),
        (2.0, 41787),
        (-0.5, 41782),
        (1.5, 41648),
        (-2.0, 41413),
        (-1.5, 41198),
        (-4.0, 21098),
        (0.25, 21016),
        (-0.25, 20935),
        (-3.0, 20916),
        (-0.75, 20882),
        (3.0, 20750),
        (0.75, 20698),
        (4.0, 20587),
        (-6.0, 10594),
        (0.125, 10556),
        (-0.375, 10484),
        (0.375, 10464),
    ];
    let sample_median = (0.001953125, None);
    let sample_moment_stats = MomentStats {
        mean: NiceFloat(-0.9921142521964245),
        standard_deviation: NiceFloat(1938.2451428340603),
        skewness: NiceFloat(-466.9702810805258),
        excess_kurtosis: NiceFloat(471591.81572034495),
    };
    special_random_nonzero_finite_primitive_floats_helper::<f64>(
        1,
        1,
        2,
        1,
        values,
        common_values,
        sample_median,
        sample_moment_stats,
    );

    // f64, mean abs of exponent = 10, mean precision = 10
    let values = &[
        -78912.0,
        -0.01788330078125,
        -14021632.0,
        0.013671875,
        -0.0230712890625,
        2.8330078125,
        -2.890625,
        -0.6640625,
        -8192.0,
        11.89453125,
        0.0234375,
        448.0,
        -1111.4375,
        -0.0005848696455359459,
        49152.0,
        -5.224347114562988e-5,
        -31.13123321533203,
        -116.0,
        -736.0,
        -408.0,
        6895108096.0,
        0.0052490234375,
        -20.0,
        -0.3125,
        9874.0,
        -0.18070769309997559,
        -41871.078125,
        0.00390625,
        15368.0,
        -3.5762786865234375e-6,
        -0.20703125,
        1.1444091796875e-5,
        -0.0010986328125,
        11.125,
        5.698204040527344e-5,
        -1.0,
        0.28125,
        -152.0,
        0.01953125,
        -78.0,
        0.234375,
        0.02740478515625,
        12.0,
        -0.0018157958984375,
        3.0,
        6.802236877180397e19,
        -0.0001220703125,
        8827.0,
        1.1197005101533028e-13,
        0.2119140625,
    ];
    let common_values = &[
        (-1.0, 2410),
        (1.0, 2363),
        (-2.0, 2208),
        (2.0, 2179),
        (-0.5, 2179),
        (0.5, 2171),
        (1.5, 2141),
        (-1.5, 2141),
        (4.0, 2036),
        (-0.25, 1982),
        (-3.0, 1975),
        (-4.0, 1959),
        (0.75, 1938),
        (-0.75, 1931),
        (3.0, 1899),
        (8.0, 1879),
        (0.25, 1857),
        (0.125, 1813),
        (6.0, 1797),
        (-8.0, 1786),
    ];
    let sample_median = (1.9862674458929577e-20, Some(1.9944978929878603e-20));
    let sample_moment_stats = MomentStats {
        mean: NiceFloat(4.0921993561524197e43),
        standard_deviation: NiceFloat(4.0922045845350854e46),
        skewness: NiceFloat(999.9984999969371),
        excess_kurtosis: NiceFloat(999994.999997741),
    };
    special_random_nonzero_finite_primitive_floats_helper::<f64>(
        10,
        1,
        10,
        1,
        values,
        common_values,
        sample_median,
        sample_moment_stats,
    );
}

fn special_random_nonzero_finite_primitive_floats_fail_helper<T: PrimitiveFloat>() {
    assert_panic!(special_random_nonzero_finite_primitive_floats::<T>(
        EXAMPLE_SEED,
        0,
        1,
        10,
        1
    ));
    assert_panic!(special_random_nonzero_finite_primitive_floats::<T>(
        EXAMPLE_SEED,
        1,
        0,
        10,
        1
    ));
    assert_panic!(special_random_nonzero_finite_primitive_floats::<T>(
        EXAMPLE_SEED,
        10,
        1,
        1,
        1
    ));
    assert_panic!(special_random_nonzero_finite_primitive_floats::<T>(
        EXAMPLE_SEED,
        10,
        1,
        1,
        0
    ));
}

#[test]
fn special_random_nonzero_finite_primitive_floats_fail() {
    apply_fn_to_primitive_floats!(special_random_nonzero_finite_primitive_floats_fail_helper);
}

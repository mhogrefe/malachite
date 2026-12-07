// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::float::NiceFloat;
use malachite_base::num::random::special_random_finite_primitive_floats;
use malachite_base::random::EXAMPLE_SEED;
use malachite_base::test_util::num::random::special_random_primitive_floats_helper_helper;
use malachite_base::test_util::stats::moments::{CheckedToF64, MomentStats};
use std::panic::catch_unwind;

fn special_random_finite_primitive_floats_helper<T: CheckedToF64 + PrimitiveFloat>(
    mean_exponent_numerator: u64,
    mean_exponent_denominator: u64,
    mean_precision_numerator: u64,
    mean_precision_denominator: u64,
    mean_zero_p_numerator: u64,
    mean_zero_p_denominator: u64,
    expected_values: &[T],
    expected_common_values: &[(T, usize)],
    expected_median: (T, Option<T>),
    expected_moment_stats: MomentStats,
) {
    special_random_primitive_floats_helper_helper(
        special_random_finite_primitive_floats::<T>(
            EXAMPLE_SEED,
            mean_exponent_numerator,
            mean_exponent_denominator,
            mean_precision_numerator,
            mean_precision_denominator,
            mean_zero_p_numerator,
            mean_zero_p_denominator,
        ),
        expected_values,
        expected_common_values,
        expected_median,
        expected_moment_stats,
    );
}

#[test]
fn test_special_random_finite_primitive_floats() {
    // f32, mean abs of exponent = 1/64, mean precision = 65/64, mean zero P = 1/4
    let values = &[
        0.0, 1.0, 1.0, -0.0, 1.0, -1.0, 0.0, -1.0, 0.0, -0.0, -1.0, -0.0, -1.0, 1.0, 1.0, -1.0,
        -1.0, -1.0, -1.0, -1.0, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, 1.0, -1.0, 1.0, -1.0, 1.0, 1.5,
        0.0, -1.0, -0.0, 0.0, -1.0, 1.0, -1.0, -1.0, -1.0, 0.0, 1.0, -1.0, -1.0, -1.0, -0.0, 0.0,
        0.0, 1.0,
    ];
    let common_values = &[
        (1.0, 358281),
        (-1.0, 357664),
        (0.0, 125637),
        (-0.0, 124572),
        (0.5, 5558),
        (-0.5, 5519),
        (-2.0, 5500),
        (1.5, 5489),
        (-1.5, 5460),
        (2.0, 5416),
        (0.75, 108),
        (0.25, 101),
        (3.0, 100),
        (-0.75, 86),
        (-3.0, 84),
        (-0.25, 83),
        (4.0, 80),
        (-4.0, 80),
        (1.25, 44),
        (-1.75, 42),
    ];
    let sample_median = (0.0, None);
    let sample_moment_stats = MomentStats {
        mean: NiceFloat(0.0005715000000000316),
        standard_deviation: NiceFloat(0.8899035216337153),
        skewness: NiceFloat(-0.0021986236318237156),
        excess_kurtosis: NiceFloat(-1.3866524143226229),
    };
    special_random_finite_primitive_floats_helper::<f32>(
        1,
        64,
        65,
        64,
        1,
        4,
        values,
        common_values,
        sample_median,
        sample_moment_stats,
    );

    // f32, mean abs of exponent = 1, mean precision = 2, mean zero P = 1/10
    let values = &[
        3.0, 1.0, 2.0, 0.0, -1.25, -1.0, -1.0, -3.5, 0.25, 1.0, -0.5, -0.25, -1.5, -0.0, -0.75,
        -10.0, -6.5, 0.0, 2.0, -0.375, -0.875, 0.75, 2.5, 1.0, -0.0625, 0.75, -1.0, 1.0, 2.0, 0.0,
        -0.21875, -0.0625, -0.0, 0.625, -6.75, -1.5, -1.75, 1.5, -0.25, -14.0, -0.5, 1.75, -1.0,
        24.0, -1.0, 0.75, -0.0, -14.0, 1.0, 3.0,
    ];
    let common_values = &[
        (1.0, 74895),
        (-1.0, 74863),
        (0.0, 50351),
        (-0.0, 49873),
        (-1.5, 37939),
        (1.5, 37916),
        (0.5, 37741),
        (-2.0, 37574),
        (2.0, 37155),
        (-0.5, 36913),
        (-0.75, 19073),
        (-4.0, 18930),
        (0.25, 18889),
        (3.0, 18837),
        (-0.25, 18740),
        (4.0, 18699),
        (-3.0, 18698),
        (0.75, 18669),
        (0.125, 9530),
        (0.375, 9511),
    ];
    let sample_median = (0.0, None);
    let sample_moment_stats = MomentStats {
        mean: NiceFloat(-3.0397985235781038),
        standard_deviation: NiceFloat(2143.762387899809),
        skewness: NiceFloat(-719.3053114810191),
        excess_kurtosis: NiceFloat(574053.7514438748),
    };
    special_random_finite_primitive_floats_helper::<f32>(
        1,
        1,
        2,
        1,
        1,
        10,
        values,
        common_values,
        sample_median,
        sample_moment_stats,
    );

    // f32, mean abs of exponent = 10, mean precision = 10, mean zero P = 1/100
    let values = &[
        3.3737054,
        1.891749e-8,
        0.078125,
        -864.0,
        -0.0006371286,
        -1.75,
        -1.9073486e-6,
        327680.0,
        0.00025701523,
        -5.25,
        -0.09375,
        -1.375,
        -3481272300.0,
        -0.0703125,
        -0.1484375,
        0.028167725,
        -6.521528e-6,
        -96.0,
        2592.0,
        12058624.0,
        29.75,
        -1.0625,
        376.10938,
        -3.5117188,
        5368709000.0,
        41.5625,
        -1536.0,
        -5.340576e-5,
        156.74219,
        -0.00031431857,
        -74.0,
        -23040.0,
        0.0036621094,
        -0.3125,
        -786432.0,
        -1.4609375,
        0.21777344,
        -1.0004442e-10,
        0.12109375,
        -804.68945,
        0.84375,
        -2.7043486,
        768.0,
        0.24584961,
        5.4995117,
        3.8146973e-6,
        -10.203125,
        -1.4156103e-5,
        -0.5625,
        -7696.0,
    ];
    let common_values = &[
        (0.0, 5098),
        (-0.0, 4891),
        (1.0, 2603),
        (-1.0, 2517),
        (2.0, 2323),
        (1.5, 2317),
        (-0.5, 2307),
        (-1.5, 2302),
        (0.5, 2298),
        (-2.0, 2279),
        (-3.0, 2164),
        (-4.0, 2131),
        (0.75, 2123),
        (4.0, 2115),
        (0.25, 2113),
        (3.0, 2111),
        (-0.25, 2104),
        (-0.75, 2026),
        (-8.0, 1986),
        (-6.0, 1945),
    ];
    let sample_median = (0.0, None);
    let sample_moment_stats = MomentStats {
        mean: NiceFloat(-7.197877735626238e31),
        standard_deviation: NiceFloat(6.371806604607427e34),
        skewness: NiceFloat(-974.5562434953365),
        excess_kurtosis: NiceFloat(963177.7008515175),
    };
    special_random_finite_primitive_floats_helper::<f32>(
        10,
        1,
        10,
        1,
        1,
        100,
        values,
        common_values,
        sample_median,
        sample_moment_stats,
    );

    // f64, mean abs of exponent = 1/64, mean precision = 65/64, mean zero P = 1/4
    let values = &[
        0.0, 1.0, 1.0, -0.0, 1.0, -1.0, 0.0, -1.0, 0.0, -0.0, -1.0, -0.0, -1.0, 1.0, 1.0, -1.0,
        -1.0, -1.0, -1.0, -1.0, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, 1.0, -1.0, 1.0, -1.0, 1.0, 1.5,
        0.0, -1.0, -0.0, 0.0, -1.0, 1.0, -1.0, -1.0, -1.0, 0.0, 1.0, -1.0, -1.0, -1.0, -0.0, 0.0,
        0.0, 1.0,
    ];
    let common_values = &[
        (1.0, 358281),
        (-1.0, 357664),
        (0.0, 125637),
        (-0.0, 124572),
        (0.5, 5558),
        (-0.5, 5519),
        (-2.0, 5500),
        (1.5, 5489),
        (-1.5, 5460),
        (2.0, 5416),
        (0.75, 108),
        (0.25, 101),
        (3.0, 100),
        (-0.75, 86),
        (-3.0, 84),
        (-0.25, 83),
        (4.0, 80),
        (-4.0, 80),
        (1.25, 44),
        (-1.75, 42),
    ];
    let sample_median = (0.0, None);
    let sample_moment_stats = MomentStats {
        mean: NiceFloat(0.0005715000000000316),
        standard_deviation: NiceFloat(0.8899035216337153),
        skewness: NiceFloat(-0.0021986236318237156),
        excess_kurtosis: NiceFloat(-1.3866524143226229),
    };
    special_random_finite_primitive_floats_helper::<f64>(
        1,
        64,
        65,
        64,
        1,
        4,
        values,
        common_values,
        sample_median,
        sample_moment_stats,
    );

    // f64, mean abs of exponent = 1, mean precision = 2, mean zero P = 1/10
    let values = &[
        3.0, 1.0, 2.0, 0.0, -1.25, -1.0, -1.0, -3.5, 0.25, 1.0, -0.5, -0.25, -1.5, -0.0, -0.75,
        -10.0, -6.5, 0.0, 2.0, -0.375, -0.875, 0.75, 2.5, 1.0, -0.0625, 0.75, -1.0, 1.0, 2.0, 0.0,
        -0.21875, -0.0625, -0.0, 0.625, -6.75, -1.5, -1.75, 1.5, -0.25, -14.0, -0.5, 1.75, -1.0,
        24.0, -1.0, 0.75, -0.0, -14.0, 1.0, 3.0,
    ];
    let common_values = &[
        (1.0, 74895),
        (-1.0, 74863),
        (0.0, 50351),
        (-0.0, 49873),
        (-1.5, 37939),
        (1.5, 37916),
        (0.5, 37741),
        (-2.0, 37574),
        (2.0, 37155),
        (-0.5, 36913),
        (-0.75, 19073),
        (-4.0, 18930),
        (0.25, 18889),
        (3.0, 18837),
        (-0.25, 18740),
        (4.0, 18699),
        (-3.0, 18698),
        (0.75, 18669),
        (0.125, 9530),
        (0.375, 9511),
    ];
    let sample_median = (0.0, None);
    let sample_moment_stats = MomentStats {
        mean: NiceFloat(-3.0397985235781038),
        standard_deviation: NiceFloat(2143.762387899809),
        skewness: NiceFloat(-719.3053114810191),
        excess_kurtosis: NiceFloat(574053.7514438748),
    };
    special_random_finite_primitive_floats_helper::<f64>(
        1,
        1,
        2,
        1,
        1,
        10,
        values,
        common_values,
        sample_median,
        sample_moment_stats,
    );

    // f64, mean abs of exponent = 10, mean precision = 10, mean zero P = 1/100
    let values = &[
        3.3737053871154785,
        1.8917489796876907e-8,
        0.078125,
        -864.0,
        -0.0006371285999193788,
        -1.75,
        -1.9073486328125e-6,
        327680.0,
        0.0002570152282714844,
        -5.25,
        -0.09375,
        -1.375,
        -3481272320.0,
        -0.0703125,
        -0.1484375,
        0.028167724609375,
        -6.521528121083975e-6,
        -64.77676582336426,
        3040.0,
        9961472.0,
        28.25,
        -1.0625,
        446.609375,
        -2.22265625,
        5368709120.0,
        57.4375,
        -1536.0,
        -3.814697265625e-5,
        226.2890625,
        -0.00045673269778490067,
        -118.0,
        -19968.0,
        0.002197265625,
        -0.4375,
        -786432.0,
        -1.5859375,
        0.1962890625,
        -1.0732037480920553e-10,
        0.06640625,
        -858.158203125,
        0.6374511551111937,
        -2.484583854675293,
        768.0,
        0.197998046875,
        7.91552734375,
        3.814697265625e-6,
        -13.640625,
        -1.4096498489379883e-5,
        -0.6875,
        -7888.0,
    ];
    let common_values = &[
        (0.0, 5098),
        (-0.0, 4891),
        (-1.0, 2380),
        (1.0, 2333),
        (2.0, 2170),
        (0.5, 2127),
        (-1.5, 2127),
        (1.5, 2118),
        (-2.0, 2114),
        (-0.5, 2105),
        (3.0, 2028),
        (-0.25, 2006),
        (4.0, 1972),
        (-4.0, 1940),
        (0.75, 1936),
        (-3.0, 1926),
        (0.25, 1888),
        (-0.75, 1882),
        (-8.0, 1827),
        (-6.0, 1814),
    ];
    let sample_median = (0.0, None);
    let sample_moment_stats = MomentStats {
        mean: NiceFloat(-7.810837064739949e36),
        standard_deviation: NiceFloat(7.780292995479851e39),
        skewness: NiceFloat(-999.9689002432915),
        excess_kurtosis: NiceFloat(999955.4195976383),
    };
    special_random_finite_primitive_floats_helper::<f64>(
        10,
        1,
        10,
        1,
        1,
        100,
        values,
        common_values,
        sample_median,
        sample_moment_stats,
    );
}

fn special_random_finite_primitive_floats_fail_helper<T: PrimitiveFloat>() {
    assert_panic!(special_random_finite_primitive_floats::<T>(
        EXAMPLE_SEED,
        0,
        1,
        10,
        1,
        1,
        10
    ));
    assert_panic!(special_random_finite_primitive_floats::<T>(
        EXAMPLE_SEED,
        1,
        0,
        10,
        1,
        1,
        10
    ));
    assert_panic!(special_random_finite_primitive_floats::<T>(
        EXAMPLE_SEED,
        10,
        1,
        1,
        1,
        1,
        10
    ));
    assert_panic!(special_random_finite_primitive_floats::<T>(
        EXAMPLE_SEED,
        10,
        1,
        1,
        0,
        1,
        10
    ));
    assert_panic!(special_random_finite_primitive_floats::<T>(
        EXAMPLE_SEED,
        10,
        1,
        10,
        1,
        1,
        0
    ));
    assert_panic!(special_random_finite_primitive_floats::<T>(
        EXAMPLE_SEED,
        10,
        1,
        10,
        1,
        2,
        1
    ));
}

#[test]
fn special_random_finite_primitive_floats_fail() {
    apply_fn_to_primitive_floats!(special_random_finite_primitive_floats_fail_helper);
}

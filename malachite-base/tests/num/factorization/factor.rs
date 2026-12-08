// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use itertools::Itertools;
use malachite_base::num::arithmetic::traits::PowerOf2;
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::num::exhaustive::exhaustive_positive_primitive_ints;
use malachite_base::num::factorization::traits::Factor;
use malachite_base::test_util::generators::unsigned_gen_var_1;
use malachite_base::test_util::num::factorization::factor::factor_naive;
use std::panic::catch_unwind;

fn factor_helper<T: PrimitiveUnsigned>() {
    let test = |n: u64, out: &[(u64, u8)]| {
        if let Ok(n) = T::try_from(n) {
            let factors = n
                .factor()
                .into_iter()
                .map(|(f, e)| {
                    let f: u64 = f.wrapping_into();
                    (f, e)
                })
                .collect_vec();
            assert_eq!(factors, out);

            let factors_alt = factor_naive(n)
                .into_iter()
                .map(|(f, e)| {
                    let f: u64 = f.wrapping_into();
                    (f, e)
                })
                .collect_vec();
            assert_eq!(factors_alt, out);
        }
    };
    // - x == 1 in factor_by_trial_division
    test(1, &[]);
    // - x.even() in factor_by_trial_division
    // - x == 1 after removing 2s in factor_by_trial_division
    test(2, &[(2, 1)]);
    // - x is a small odd prime in factor_by_trial_division
    test(3, &[(3, 1)]);
    test(4, &[(2, 2)]);
    test(5, &[(5, 1)]);
    test(6, &[(2, 1), (3, 1)]);
    test(7, &[(7, 1)]);
    test(8, &[(2, 3)]);
    // - x is divisible by the trial prime in remove_odd_trial_prime
    // - x is divisible by the square of the trial prime in remove_odd_trial_prime
    // - x == 1 in remove_odd_trial_prime
    // - factorization complete after removing 3s in factor_by_trial_division
    test(9, &[(3, 2)]);
    test(10, &[(2, 1), (5, 1)]);

    // - x is a small odd prime in remove_odd_trial_prime
    test(u64::power_of_2(4) - 1, &[(3, 1), (5, 1)]);
    test(u64::power_of_2(5) - 1, &[(31, 1)]);
    test(u64::power_of_2(6) - 1, &[(3, 2), (7, 1)]);
    test(u64::power_of_2(7) - 1, &[(127, 1)]);
    // - factorization complete in the first trial loop in factor_by_trial_division
    test(u64::power_of_2(8) - 1, &[(3, 1), (5, 1), (17, 1)]);
    test(u64::power_of_2(9) - 1, &[(7, 1), (73, 1)]);
    test(u64::power_of_2(10) - 1, &[(3, 1), (11, 1), (31, 1)]);
    test(u64::power_of_2(11) - 1, &[(23, 1), (89, 1)]);
    test(u64::power_of_2(12) - 1, &[(3, 2), (5, 1), (7, 1), (13, 1)]);
    test(u64::power_of_2(13) - 1, &[(8191, 1)]);
    test(u64::power_of_2(14) - 1, &[(3, 1), (43, 1), (127, 1)]);
    test(u64::power_of_2(15) - 1, &[(7, 1), (31, 1), (151, 1)]);
    test(
        u64::power_of_2(16) - 1,
        &[(3, 1), (5, 1), (17, 1), (257, 1)],
    );
    // - x is prime after the first trial loop in factor_by_trial_division
    test(u64::power_of_2(17) - 1, &[(131071, 1)]);
    test(u64::power_of_2(18) - 1, &[(3, 3), (7, 1), (19, 1), (73, 1)]);
    test(u64::power_of_2(19) - 1, &[(524287, 1)]);
    test(
        u64::power_of_2(20) - 1,
        &[(3, 1), (5, 2), (11, 1), (31, 1), (41, 1)],
    );
    test(u64::power_of_2(21) - 1, &[(7, 2), (127, 1), (337, 1)]);
    test(
        u64::power_of_2(22) - 1,
        &[(3, 1), (23, 1), (89, 1), (683, 1)],
    );
    test(u64::power_of_2(23) - 1, &[(47, 1), (178481, 1)]);
    test(
        u64::power_of_2(24) - 1,
        &[(3, 2), (5, 1), (7, 1), (13, 1), (17, 1), (241, 1)],
    );
    // - factorization complete in the second trial loop in factor_by_trial_division
    test(u64::power_of_2(25) - 1, &[(31, 1), (601, 1), (1801, 1)]);
    test(u64::power_of_2(26) - 1, &[(3, 1), (2731, 1), (8191, 1)]);
    test(u64::power_of_2(27) - 1, &[(7, 1), (73, 1), (262657, 1)]);
    test(
        u64::power_of_2(28) - 1,
        &[(3, 1), (5, 1), (29, 1), (43, 1), (113, 1), (127, 1)],
    );
    test(u64::power_of_2(29) - 1, &[(233, 1), (1103, 1), (2089, 1)]);
    test(
        u64::power_of_2(30) - 1,
        &[(3, 2), (7, 1), (11, 1), (31, 1), (151, 1), (331, 1)],
    );
    test(u64::power_of_2(31) - 1, &[(2147483647, 1)]);
    // - x <= p * p in the first trial loop in factor_by_trial_division
    test(
        u64::power_of_2(32) - 1,
        &[(3, 1), (5, 1), (17, 1), (257, 1), (65537, 1)],
    );
    test(
        u64::power_of_2(33) - 1,
        &[(7, 1), (23, 1), (89, 1), (599479, 1)],
    );
    // - x <= p * p in the second trial loop in factor_by_trial_division
    test(u64::power_of_2(34) - 1, &[(3, 1), (43691, 1), (131071, 1)]);
    test(
        u64::power_of_2(35) - 1,
        &[(31, 1), (71, 1), (127, 1), (122921, 1)],
    );
    test(
        u64::power_of_2(36) - 1,
        &[(3, 3), (5, 1), (7, 1), (13, 1), (19, 1), (37, 1), (73, 1), (109, 1)],
    );
    test(u64::power_of_2(37) - 1, &[(223, 1), (616318177, 1)]);
    // - in factor_power23_u64
    // - t == 0 third time in factor_power23_u64
    // - in factor_one_line_u64
    // - mmod is a square in factor_one_line_u64
    // - factor != 1 in factor_one_line_u64
    // - in factor_composite_after_trial_u64
    // - n < FACTOR_ONE_LINE_MAX in factor_composite_after_trial_u64
    // - the one-line method finds a factor in factor_composite_after_trial_u64
    // - in factor_after_trial_u64
    // - factor >= cutoff in factor_after_trial_u64
    // - factor is composite in factor_after_trial_u64
    // - factor < cutoff in factor_after_trial_u64
    test(u64::power_of_2(38) - 1, &[(3, 1), (174763, 1), (524287, 1)]);
    test(
        u64::power_of_2(39) - 1,
        &[(7, 1), (79, 1), (8191, 1), (121369, 1)],
    );
    test(
        u64::power_of_2(40) - 1,
        &[(3, 1), (5, 2), (11, 1), (17, 1), (31, 1), (41, 1), (61681, 1)],
    );
    test(u64::power_of_2(41) - 1, &[(13367, 1), (164511353, 1)]);
    test(
        u64::power_of_2(42) - 1,
        &[(3, 2), (7, 2), (43, 1), (127, 1), (337, 1), (5419, 1)],
    );
    test(
        u64::power_of_2(43) - 1,
        &[(431, 1), (9719, 1), (2099863, 1)],
    );
    test(
        u64::power_of_2(44) - 1,
        &[(3, 1), (5, 1), (23, 1), (89, 1), (397, 1), (683, 1), (2113, 1)],
    );
    test(
        u64::power_of_2(45) - 1,
        &[(7, 1), (31, 1), (73, 1), (151, 1), (631, 1), (23311, 1)],
    );
    // - t == 0 first time in factor_power23_u64
    // - in pollard_brent_single_helper
    // - !j in pollard_brent_single_helper
    // - in u64_factor_pollard_brent_single
    // - ctx.norm >= 2 in u64_factor_pollard_brent_single
    // - 1 < factor < n in u64_factor_pollard_brent_single
    // - n > FACTOR_POLLARD_BRENT_MIN and rho finds a factor in factor_composite_after_trial_u64
    test(
        u64::power_of_2(46) - 1,
        &[(3, 1), (47, 1), (178481, 1), (2796203, 1)],
    );
    test(
        u64::power_of_2(47) - 1,
        &[(2351, 1), (4513, 1), (13264529, 1)],
    );
    test(
        u64::power_of_2(48) - 1,
        &[(3, 2), (5, 1), (7, 1), (13, 1), (17, 1), (97, 1), (241, 1), (257, 1), (673, 1)],
    );
    test(u64::power_of_2(49) - 1, &[(127, 1), (4432676798593, 1)]);
    test(
        u64::power_of_2(50) - 1,
        &[(3, 1), (11, 1), (31, 1), (251, 1), (601, 1), (1801, 1), (4051, 1)],
    );
    test(
        u64::power_of_2(51) - 1,
        &[(7, 1), (103, 1), (2143, 1), (11119, 1), (131071, 1)],
    );
    test(
        u64::power_of_2(52) - 1,
        &[(3, 1), (5, 1), (53, 1), (157, 1), (1613, 1), (2731, 1), (8191, 1)],
    );
    test(
        u64::power_of_2(53) - 1,
        &[(6361, 1), (69431, 1), (20394401, 1)],
    );
    // - t == 0 second time in factor_power23_u64
    test(
        u64::power_of_2(54) - 1,
        &[(3, 4), (7, 1), (19, 1), (73, 1), (87211, 1), (262657, 1)],
    );
    test(
        u64::power_of_2(55) - 1,
        &[(23, 1), (31, 1), (89, 1), (881, 1), (3191, 1), (201961, 1)],
    );
    test(
        u64::power_of_2(56) - 1,
        &[(3, 1), (5, 1), (17, 1), (29, 1), (43, 1), (113, 1), (127, 1), (15790321, 1)],
    );
    test(
        u64::power_of_2(57) - 1,
        &[(7, 1), (32377, 1), (524287, 1), (1212847, 1)],
    );
    test(
        u64::power_of_2(58) - 1,
        &[(3, 1), (59, 1), (233, 1), (1103, 1), (2089, 1), (3033169, 1)],
    );
    // - factor < cutoff or factor is prime, after the power check, in factor_after_trial_u64
    test(u64::power_of_2(59) - 1, &[(179951, 1), (3203431780337, 1)]);
    test(
        u64::power_of_2(60) - 1,
        &[
            (3, 2),
            (5, 2),
            (7, 1),
            (11, 1),
            (13, 1),
            (31, 1),
            (41, 1),
            (61, 1),
            (151, 1),
            (331, 1),
            (1321, 1),
        ],
    );
    test(u64::power_of_2(61) - 1, &[(2305843009213693951, 1)]);
    // - t.odd() in factor_power23_u64
    test(
        u64::power_of_2(62) - 1,
        &[(3, 1), (715827883, 1), (2147483647, 1)],
    );
    test(
        u64::power_of_2(63) - 1,
        &[(7, 2), (73, 1), (127, 1), (337, 1), (92737, 1), (649657, 1)],
    );
    test(
        u64::MAX,
        &[(3, 1), (5, 1), (17, 1), (257, 1), (641, 1), (65537, 1), (6700417, 1)],
    );

    test(u64::power_of_2(4) + 1, &[(17, 1)]);
    test(u64::power_of_2(5) + 1, &[(3, 1), (11, 1)]);
    test(u64::power_of_2(6) + 1, &[(5, 1), (13, 1)]);
    test(u64::power_of_2(7) + 1, &[(3, 1), (43, 1)]);
    test(u64::power_of_2(8) + 1, &[(257, 1)]);
    test(u64::power_of_2(9) + 1, &[(3, 3), (19, 1)]);
    test(u64::power_of_2(10) + 1, &[(5, 2), (41, 1)]);
    test(u64::power_of_2(11) + 1, &[(3, 1), (683, 1)]);
    test(u64::power_of_2(12) + 1, &[(17, 1), (241, 1)]);
    test(u64::power_of_2(13) + 1, &[(3, 1), (2731, 1)]);
    test(u64::power_of_2(14) + 1, &[(5, 1), (29, 1), (113, 1)]);
    test(u64::power_of_2(15) + 1, &[(3, 2), (11, 1), (331, 1)]);
    test(u64::power_of_2(16) + 1, &[(65537, 1)]);
    test(u64::power_of_2(17) + 1, &[(3, 1), (43691, 1)]);
    test(
        u64::power_of_2(18) + 1,
        &[(5, 1), (13, 1), (37, 1), (109, 1)],
    );
    test(u64::power_of_2(19) + 1, &[(3, 1), (174763, 1)]);
    test(u64::power_of_2(20) + 1, &[(17, 1), (61681, 1)]);
    test(u64::power_of_2(21) + 1, &[(3, 2), (43, 1), (5419, 1)]);
    test(u64::power_of_2(22) + 1, &[(5, 1), (397, 1), (2113, 1)]);
    test(u64::power_of_2(23) + 1, &[(3, 1), (2796203, 1)]);
    test(u64::power_of_2(24) + 1, &[(97, 1), (257, 1), (673, 1)]);
    test(
        u64::power_of_2(25) + 1,
        &[(3, 1), (11, 1), (251, 1), (4051, 1)],
    );
    test(
        u64::power_of_2(26) + 1,
        &[(5, 1), (53, 1), (157, 1), (1613, 1)],
    );
    test(u64::power_of_2(27) + 1, &[(3, 4), (19, 1), (87211, 1)]);
    test(u64::power_of_2(28) + 1, &[(17, 1), (15790321, 1)]);
    test(u64::power_of_2(29) + 1, &[(3, 1), (59, 1), (3033169, 1)]);
    test(
        u64::power_of_2(30) + 1,
        &[(5, 2), (13, 1), (41, 1), (61, 1), (1321, 1)],
    );
    test(u64::power_of_2(31) + 1, &[(3, 1), (715827883, 1)]);
    test(u64::power_of_2(32) + 1, &[(641, 1), (6700417, 1)]);
    test(
        u64::power_of_2(33) + 1,
        &[(3, 2), (67, 1), (683, 1), (20857, 1)],
    );
    test(
        u64::power_of_2(34) + 1,
        &[(5, 1), (137, 1), (953, 1), (26317, 1)],
    );
    test(
        u64::power_of_2(35) + 1,
        &[(3, 1), (11, 1), (43, 1), (281, 1), (86171, 1)],
    );
    test(
        u64::power_of_2(36) + 1,
        &[(17, 1), (241, 1), (433, 1), (38737, 1)],
    );
    test(u64::power_of_2(37) + 1, &[(3, 1), (1777, 1), (25781083, 1)]);
    test(
        u64::power_of_2(38) + 1,
        &[(5, 1), (229, 1), (457, 1), (525313, 1)],
    );
    test(u64::power_of_2(39) + 1, &[(3, 2), (2731, 1), (22366891, 1)]);
    test(u64::power_of_2(40) + 1, &[(257, 1), (4278255361, 1)]);
    test(u64::power_of_2(41) + 1, &[(3, 1), (83, 1), (8831418697, 1)]);
    test(
        u64::power_of_2(42) + 1,
        &[(5, 1), (13, 1), (29, 1), (113, 1), (1429, 1), (14449, 1)],
    );
    test(u64::power_of_2(43) + 1, &[(3, 1), (2932031007403, 1)]);
    test(
        u64::power_of_2(44) + 1,
        &[(17, 1), (353, 1), (2931542417, 1)],
    );
    test(
        u64::power_of_2(45) + 1,
        &[(3, 3), (11, 1), (19, 1), (331, 1), (18837001, 1)],
    );
    test(
        u64::power_of_2(46) + 1,
        &[(5, 1), (277, 1), (1013, 1), (1657, 1), (30269, 1)],
    );
    test(
        u64::power_of_2(47) + 1,
        &[(3, 1), (283, 1), (165768537521, 1)],
    );
    test(
        u64::power_of_2(48) + 1,
        &[(193, 1), (65537, 1), (22253377, 1)],
    );
    test(
        u64::power_of_2(49) + 1,
        &[(3, 1), (43, 1), (4363953127297, 1)],
    );
    test(
        u64::power_of_2(50) + 1,
        &[(5, 3), (41, 1), (101, 1), (8101, 1), (268501, 1)],
    );
    test(
        u64::power_of_2(51) + 1,
        &[(3, 2), (307, 1), (2857, 1), (6529, 1), (43691, 1)],
    );
    test(
        u64::power_of_2(52) + 1,
        &[(17, 1), (858001, 1), (308761441, 1)],
    );
    test(
        u64::power_of_2(53) + 1,
        &[(3, 1), (107, 1), (28059810762433, 1)],
    );
    test(
        u64::power_of_2(54) + 1,
        &[(5, 1), (13, 1), (37, 1), (109, 1), (246241, 1), (279073, 1)],
    );
    test(
        u64::power_of_2(55) + 1,
        &[(3, 1), (11, 2), (683, 1), (2971, 1), (48912491, 1)],
    );
    // - n is prime in factor_after_trial_u64
    test(
        u64::power_of_2(56) + 1,
        &[(257, 1), (5153, 1), (54410972897, 1)],
    );
    test(
        u64::power_of_2(57) + 1,
        &[(3, 2), (571, 1), (174763, 1), (160465489, 1)],
    );
    test(
        u64::power_of_2(58) + 1,
        &[(5, 1), (107367629, 1), (536903681, 1)],
    );
    test(
        u64::power_of_2(59) + 1,
        &[(3, 1), (2833, 1), (37171, 1), (1824726041, 1)],
    );
    test(
        u64::power_of_2(60) + 1,
        &[(17, 1), (241, 1), (61681, 1), (4562284561, 1)],
    );
    test(u64::power_of_2(61) + 1, &[(3, 1), (768614336404564651, 1)]);
    test(
        u64::power_of_2(62) + 1,
        &[(5, 1), (5581, 1), (8681, 1), (49477, 1), (384773, 1)],
    );
    test(
        u64::power_of_2(63) + 1,
        &[(3, 3), (19, 1), (43, 1), (5419, 1), (77158673929, 1)],
    );

    test(99, &[(3, 2), (11, 1)]);
    test(999, &[(3, 3), (37, 1)]);
    test(9999, &[(3, 2), (11, 1), (101, 1)]);
    test(99999, &[(3, 2), (41, 1), (271, 1)]);
    test(999999, &[(3, 3), (7, 1), (11, 1), (13, 1), (37, 1)]);
    test(9999999, &[(3, 2), (239, 1), (4649, 1)]);
    test(99999999, &[(3, 2), (11, 1), (73, 1), (101, 1), (137, 1)]);
    test(999999999, &[(3, 4), (37, 1), (333667, 1)]);
    test(9999999999, &[(3, 2), (11, 1), (41, 1), (271, 1), (9091, 1)]);
    test(99999999999, &[(3, 2), (21649, 1), (513239, 1)]);
    test(
        999999999999,
        &[(3, 3), (7, 1), (11, 1), (13, 1), (37, 1), (101, 1), (9901, 1)],
    );
    test(9999999999999, &[(3, 2), (53, 1), (79, 1), (265371653, 1)]);
    test(
        99999999999999,
        &[(3, 2), (11, 1), (239, 1), (4649, 1), (909091, 1)],
    );
    test(
        999999999999999,
        &[(3, 3), (31, 1), (37, 1), (41, 1), (271, 1), (2906161, 1)],
    );
    test(
        9999999999999999,
        &[(3, 2), (11, 1), (17, 1), (73, 1), (101, 1), (137, 1), (5882353, 1)],
    );
    test(99999999999999999, &[(3, 2), (2071723, 1), (5363222357, 1)]);
    test(
        999999999999999999,
        &[(3, 4), (7, 1), (11, 1), (13, 1), (19, 1), (37, 1), (52579, 1), (333667, 1)],
    );
    test(9999999999999999999, &[(3, 2), (1111111111111111111, 1)]);

    test(11, &[(11, 1)]);
    test(101, &[(101, 1)]);
    test(1001, &[(7, 1), (11, 1), (13, 1)]);
    test(10001, &[(73, 1), (137, 1)]);
    test(100001, &[(11, 1), (9091, 1)]);
    test(1000001, &[(101, 1), (9901, 1)]);
    test(10000001, &[(11, 1), (909091, 1)]);
    test(100000001, &[(17, 1), (5882353, 1)]);
    test(1000000001, &[(7, 1), (11, 1), (13, 1), (19, 1), (52579, 1)]);
    test(10000000001, &[(101, 1), (3541, 1), (27961, 1)]);
    test(100000000001, &[(11, 2), (23, 1), (4093, 1), (8779, 1)]);
    test(1000000000001, &[(73, 1), (137, 1), (99990001, 1)]);
    test(10000000000001, &[(11, 1), (859, 1), (1058313049, 1)]);
    test(
        100000000000001,
        &[(29, 1), (101, 1), (281, 1), (121499449, 1)],
    );
    test(
        1000000000000001,
        &[(7, 1), (11, 1), (13, 1), (211, 1), (241, 1), (2161, 1), (9091, 1)],
    );
    test(
        10000000000000001,
        &[(353, 1), (449, 1), (641, 1), (1409, 1), (69857, 1)],
    );
    test(
        100000000000000001,
        &[(11, 1), (103, 1), (4013, 1), (21993833369, 1)],
    );
    test(
        1000000000000000001,
        &[(101, 1), (9901, 1), (999999000001, 1)],
    );
    test(10000000000000000001, &[(11, 1), (909090909090909091, 1)]);

    test(13 * 13, &[(13, 2)]);
    test(251 * 251, &[(251, 2)]);
    test(65521 * 65521, &[(65521, 2)]);
    // - n is a square in factor_power23_u64
    // - factor is a square or cube in factor_after_trial_u64
    test(4294967291 * 4294967291, &[(4294967291, 2)]);

    test(2624473402, &[(2, 1), (36107, 1), (36343, 1)]);
    test(
        9255318658858690055,
        &[(5, 1), (11, 1), (151, 1), (1114427291855351, 1)],
    );
    test(
        17556177092145474537,
        &[(3, 4), (37, 1), (1663, 1), (125399, 1), (28090333, 1)],
    );
    test(
        9037524565425377627,
        &[(63793, 1), (3293177, 1), (43019107, 1)],
    );
    test(2989205357, &[(53783, 1), (55579, 1)]);
    test(3703249699, &[(33107, 1), (111857, 1)]);
    test(3763227521, &[(38317, 1), (98213, 1)]);
    test(2574439811, &[(40961, 1), (62851, 1)]);
    test(3819439849, &[(56659, 1), (67411, 1)]);
    // - ctx.norm < 2 in u64_factor_pollard_brent_single
    test(
        13303824785927286386,
        &[(2, 1), (41681503, 1), (159589072231, 1)],
    );
    test(10520651756201345771, &[(3995749, 1), (2632961118479, 1)]);
    // - iter > max_iters in pollard_brent_single_helper
    test(3090502153497041509, &[(1036310063, 1), (2982217643, 1)]);
    test(
        9489796947312579142,
        &[(2, 1), (7, 2), (2968261, 1), (32623365239, 1)],
    );
    test(
        11309902016914315274,
        &[(2, 1), (1662217, 1), (3402053407261, 1)],
    );
    test(764502619, &[(27509, 1), (27791, 1)]);
    test(568345381095148801, &[(27457, 4)]);
    test(20699471212993, &[(27457, 3)]);
    test(
        17600775324697324735,
        &[(5, 1), (6862897, 1), (512925527651, 1)],
    );
    test(7716102188277442009, &[(155049901, 1), (49765282909, 1)]);
    test(
        11711972945807393444,
        &[(2, 2), (17, 1), (16481, 1), (2530543, 1), (4129751, 1)],
    );
    // - factor == n in pollard_brent_single_helper
    test(
        5117728824117767206,
        &[(2, 1), (255121, 1), (1219831, 1), (8222453, 1)],
    );

    // FLINT 3.7.0-dev dispatcher: corners of trial division, rho, one-line, and SQUFOF
    test(4294967291, &[(4294967291, 1)]);
    test(4293001441, &[(65521, 2)]);
    test(4292870399, &[(65519, 1), (65521, 1)]);
    test(4294967295, &[(3, 1), (5, 1), (17, 1), (257, 1), (65537, 1)]);
    test(4295098369, &[(65537, 2)]);
    // - t & 2 != 0 in factor_power23_u64
    // - n == y.pow(3) in factor_power23_u64
    test(281487861809153, &[(65537, 3)]);
    test(18446744073709551557, &[(18446744073709551557, 1)]);
    test(
        18446744073709551615,
        &[(3, 1), (5, 1), (17, 1), (257, 1), (641, 1), (65537, 1), (6700417, 1)],
    );
    test(18446744030759878681, &[(4294967291, 2)]);
    test(281479271350267, &[(65537, 1), (4294967291, 1)]);
    test(274877906945, &[(5, 1), (229, 1), (457, 1), (525313, 1)]);
    test(
        1125899906842625,
        &[(5, 3), (41, 1), (101, 1), (8101, 1), (268501, 1)],
    );
    test(
        4611686018427387905,
        &[(5, 1), (5581, 1), (8681, 1), (49477, 1), (384773, 1)],
    );
    test(12157665459056928801, &[(3, 40)]);
    test(281522223382549, &[(65537, 1), (65539, 1), (65543, 1)]);
    test(6775432907, &[(78919, 1), (85853, 1)]);
    test(127151700271, &[(343411, 1), (370261, 1)]);
    test(379121894339, &[(552971, 1), (685609, 1)]);
    test(414117412802273, &[(18511811, 1), (22370443, 1)]);
    test(51056552875336189, &[(212138149, 1), (240675961, 1)]);
    test(7368561922778760883, &[(2702567591, 1), (2726504213, 1)]);
    test(104528044123, &[(123269, 1), (847967, 1)]);
    test(172945732056384389, &[(283009, 1), (728843, 1), (838447, 1)]);
    test(15985676583308561, &[(206047, 2), (376529, 1)]);
    test(3327553183, &[(51257, 1), (64919, 1)]);

    // FLINT 3.7.0-dev dispatcher: rho fails, and the one-line method, or SQUFOF, finds a factor
    // - factor == 1 || factor == n in u64_factor_pollard_brent_single
    test(734381324917, &[(568709, 1), (1291313, 1)]);
    // - in ll_factor_squfof_u64
    // - n_hi == 0 in ll_factor_squfof_u64
    // - q <= l in ll_factor_squfof_u64
    // - q <= l && q.odd() && q <= l2 in ll_factor_squfof_u64
    // - i.odd() in ll_factor_squfof_u64
    // - q is not a square in ll_factor_squfof_u64
    // - r != q for every q in qarr in ll_factor_squfof_u64
    // - sqrt_hi == 0 in ll_factor_squfof_u64
    // - p == pnext in ll_factor_squfof_u64
    // - !finished_loop && q.odd() in ll_factor_squfof_u64
    // - in u64_factor_squfof
    // - factor != 0 at the start of a pass in u64_factor_squfof
    // - iin >= inn in factor_one_line_u64
    // - SQUFOF is reached in factor_composite_after_trial_u64
    test(37349772859409, &[(3063491, 1), (12191899, 1)]);
    // - in limbs_sqrt_rem_to_out_u64
    // - n_hi != 0 in ll_factor_squfof_u64
    // - qupto == 0 in ll_factor_squfof_u64
    // - finished_loop first time in ll_factor_squfof_u64
    // - !finished_loop && q.even() in ll_factor_squfof_u64
    // - factor != 0 after a pass with a multiplier in u64_factor_squfof
    test(13796584479930371767, &[(3425672027, 1), (4027409621, 1)]);

    // primorials
    test(210, &[(2, 1), (3, 1), (5, 1), (7, 1)]);
    test(30030, &[(2, 1), (3, 1), (5, 1), (7, 1), (11, 1), (13, 1)]);
    test(
        223092870,
        &[(2, 1), (3, 1), (5, 1), (7, 1), (11, 1), (13, 1), (17, 1), (19, 1), (23, 1)],
    );
    test(
        614889782588491410,
        &[
            (2, 1),
            (3, 1),
            (5, 1),
            (7, 1),
            (11, 1),
            (13, 1),
            (17, 1),
            (19, 1),
            (23, 1),
            (29, 1),
            (31, 1),
            (37, 1),
            (41, 1),
            (43, 1),
            (47, 1),
        ],
    );
}

#[test]
fn test_factor_u128() {
    let test = |n: u128, out: &[(u128, u8)]| {
        assert_eq!(n.factor().into_iter().collect_vec(), out);
    };
    // - in factor_u128
    // - zeros != 0 in factor_u128
    test(18446744073709551616, &[(2, 64)]);
    // - in u128_factor_pollard_brent
    // - g != 1 in u128_factor_pollard_brent
    // - in u128_trial_divide
    // - in insert_u64_factorization
    // - in factor_no_trial_u128
    // - n < 2^64 in factor_no_trial_u128
    // - t != 1 in factor_no_trial_u128
    // - u128_trial_divide finds no prime in factor_u128
    test(18446744073709551617, &[(274177, 1), (67280421310721, 1)]);
    // - in limbs_sqrt_rem_to_out_u64
    // - shift != 0 in limbs_sqrt_rem_to_out_u64
    // - in ll_factor_squfof_u64
    // - n_hi != 0 in ll_factor_squfof_u64
    // - i.odd() in ll_factor_squfof_u64
    // - q is not a square in ll_factor_squfof_u64
    // - qupto == 0 in ll_factor_squfof_u64
    // - sqrt_hi == 0 in ll_factor_squfof_u64
    // - p == pnext in ll_factor_squfof_u64
    // - q.even() in ll_factor_squfof_u64
    // - in ll_factor_squfof
    // - factor != 0 in ll_factor_squfof
    // - f.is_none() && bits <= 72 in factor_no_trial_u128
    // - g != 0 in factor_no_trial_u128
    // - u128_trial_divide finds a prime in factor_u128
    test(
        340282366920938463463374607431768211455,
        &[
            (3, 1),
            (5, 1),
            (17, 1),
            (257, 1),
            (641, 1),
            (65537, 1),
            (274177, 1),
            (6700417, 1),
            (67280421310721, 1),
        ],
    );
    // - n.is_prime() in factor_no_trial_u128
    test(
        340282366920938463463374607431768211297,
        &[(340282366920938463463374607431768211297, 1)],
    );
    // - let Some((root, e)) = n.express_as_power() in factor_no_trial_u128
    test(
        340282366920938461286658806734041124249,
        &[(18446744073709551557, 2)],
    );
    // - x != 1 in factor_u128
    test(55340232221128654848, &[(2, 64), (3, 1)]);
    // - rho, ECM, and SQUFOF find no factor in factor_no_trial_u128
    test(
        973989791079828514274211104329,
        &[(957991572518753, 1), (1016699748745193, 1)],
    );
    test(
        637766240339394885958633045541573,
        &[(21104052797098723, 1), (30220083624272951, 1)],
    );
    // - in ll_xz_mul
    // - k.get_bit(i) in ll_xz_mul
    // - !(k.get_bit(i)) in ll_xz_mul
    // - in ll_gcd_factor
    // - in ll_ecm_curve
    // - let Some(inverse) = den_ordinary.mod_inverse(n) in ll_ecm_curve
    // - !trow[j] in ll_ecm_curve
    // - in u128_factor_ecm
    // - p <= b1 in u128_factor_ecm
    // - j <= maxj && j.odd() in u128_factor_ecm
    // - f.is_none() && bits >= 118 in factor_no_trial_u128
    test(
        175274418355280231534055268190182261,
        &[(398543358783703649, 1), (439787577668317589, 1)],
    );
    test(
        193434157622206251566810029741581937417,
        &[(10533270660228016693, 1), (18364111571971979269, 1)],
    );
    // - finished_loop in ll_factor_squfof_u64
    // - factor != 0 in ll_factor_squfof
    test(41887161308582902469, &[(5883284989, 1), (7119689321, 1)]);
    // - q <= l in ll_factor_squfof_u64
    // - q.even() in ll_factor_squfof_u64
    // - q <= l2 in ll_factor_squfof_u64
    // - r == q in ll_factor_squfof_u64
    // - q.odd() in ll_factor_squfof_u64
    // - rem == 0 in ll_factor_squfof
    // - factor == 1 || (factor == n_lo && n_hi == 0) in ll_factor_squfof
    test(47486627144492645609, &[(5750962739, 1), (8257161331, 1)]);
    // - done in ll_factor_squfof_u64
    test(32066508139407970693, &[(4427302967, 1), (7242898979, 1)]);
    test(
        3118920135946504376033,
        &[(53474258423, 1), (58325636071, 1)],
    );
    test(
        682544566610555042328223,
        &[(809583991771, 1), (843080611213, 1)],
    );
    test(
        687896324690648116158802793,
        &[(19776137078869, 1), (34784160422597, 1)],
    );
    test(997634602772412905041370267051404081, &[(999210911761, 3)]);
    test(20075910089537198531, &[(20075910089537198531, 1)]);
    test(
        99961566744686570838239870663078383537,
        &[
            (73, 1),
            (163, 1),
            (937, 1),
            (1777, 1),
            (2111, 1),
            (2239, 1),
            (3559, 1),
            (9743, 1),
            (25469, 1),
            (33961, 1),
            (35591, 1),
        ],
    );
    test(
        623539112475968746831404446774706131,
        &[(1017346513, 1), (976908463229, 1), (627394818411103, 1)],
    );
    test(
        87902647347543503206953955165689655747,
        &[(923789, 1), (95154464220231571502750038337423, 1)],
    );
    test(
        96369440513878075088511406814023007321,
        &[(832286407, 1), (115788795423494252848600718303, 1)],
    );
    test(
        82063933032267013487348839608510130081,
        &[(630807148717, 1), (130093536826868594048468293, 1)],
    );
    test(
        71723569908056531447699316254813166031,
        &[(701995186104449, 1), (102171028132071648893519, 1)],
    );
    test(
        134351473349708985578604307872871789625,
        &[(5, 3), (17, 1), (59, 1), (21611, 1), (8980030723903, 1), (5521776212770283, 1)],
    );
    // - v == 0 in ll_gcd_factor
    // - let Some(f) = ll_gcd_factor(z, n) in ll_ecm_curve
    // - let Some(f) = ll_ecm_curve(sigma, b1, &ctx, &tab, mmin, mmax) in u128_factor_ecm
    test(
        412026933821764081765881991896665519,
        &[(769106473, 1), (830140387949, 1), (645338531132947, 1)],
    );
    // - n < 2^64 in factor_u128
    test(
        2432902008176640000,
        &[(2, 18), (3, 8), (5, 4), (7, 2), (11, 1), (13, 1), (17, 1), (19, 1)],
    );
}

#[test]
fn test_factor() {
    factor_helper::<u8>();
    factor_helper::<u16>();
    factor_helper::<u32>();
    factor_helper::<u64>();
    factor_helper::<usize>();
}

fn factor_fail_helper<T: PrimitiveUnsigned>() {
    assert_panic!(T::ZERO.factor());
}

#[test]
pub fn factor_fail() {
    factor_fail_helper::<u8>();
    factor_fail_helper::<u16>();
    factor_fail_helper::<u32>();
    factor_fail_helper::<u64>();
    factor_fail_helper::<usize>();
    factor_fail_helper::<u128>();
}

fn factor_properties_helper_helper<T: PrimitiveUnsigned>(n: T, test_naive: bool) {
    let factors = n.factor().into_iter().collect_vec();
    if test_naive {
        assert_eq!(factor_naive(n), factors);
    }
    for &(p, e) in &factors {
        assert!(p.is_prime());
        assert_ne!(e, 0);
    }
    assert_eq!(
        T::product(factors.into_iter().map(|(p, e)| p.pow(u64::from(e)))),
        n
    );
}

fn factor_properties_helper_1<T: PrimitiveUnsigned>() {
    if T::WIDTH < u32::WIDTH {
        for n in exhaustive_positive_primitive_ints::<T>() {
            factor_properties_helper_helper(n, true);
        }
    } else {
        for n in exhaustive_positive_primitive_ints::<T>().take(10_000_000) {
            factor_properties_helper_helper(n, true);
        }
        unsigned_gen_var_1::<T>().test_properties(|n| {
            factor_properties_helper_helper(n, false);
        });
    }
}

#[test]
fn factor_properties() {
    factor_properties_helper_1::<u8>();
    factor_properties_helper_1::<u16>();
    factor_properties_helper_1::<u32>();
    factor_properties_helper_1::<u64>();
    factor_properties_helper_1::<usize>();
}

#[test]
fn factor_properties_u128() {
    unsigned_gen_var_1::<u128>().test_properties(|n| {
        factor_properties_helper_helper(n, false);
    });
}

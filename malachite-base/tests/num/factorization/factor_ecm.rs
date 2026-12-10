// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::Parity;
use malachite_base::num::factorization::factor::{FlintRandomState, u128_factor_ecm};
use malachite_base::num::factorization::factor_ecm::u64_factor_ecm;
use malachite_base::test_util::generators::unsigned_gen_var_1;

#[test]
fn test_u128_factor_ecm() {
    let test = |n: u128, curves: u64, b1: u64, b2: u64, out: Option<u128>| {
        assert_eq!(
            u128_factor_ecm(n, curves, b1, b2, &mut FlintRandomState::new()),
            out
        );
    };
    // - in u128_factor_ecm
    // - n < 2^64 || n.even() || b1 < 2 in u128_factor_ecm
    test(18446744073709551557, 1, 1000, 100000, None);
    // - in ll_ecm_curve
    // - den_ordinary == 0 in ll_ecm_curve
    // - p <= b1 in u128_factor_ecm
    // - j <= maxj && j.odd() in u128_factor_ecm
    test(224500216545807389411683788173881, 1, 1000, 100000, None);
    // - in ll_xz_mul
    // - bit i of k is 1 in ll_xz_mul
    // - bit i of k is 0 in ll_xz_mul
    // - in ll_gcd_factor
    // - den_ordinary is invertible in ll_ecm_curve
    // - q <= b1 / p in ll_ecm_curve
    // - !trow[j] in ll_ecm_curve
    test(224500216545807389411683788173881, 4, 1000, 100000, None);
    // - k == 0 in ll_xz_mul
    // - k == 1 in ll_xz_mul
    // - v == 0 in ll_gcd_factor
    // - i < mmin || i > mmax in u128_factor_ecm
    test(224500216545807389411683788173881, 2, 50, 30, None);
    // - den_ordinary is not invertible in ll_ecm_curve
    // - a curve finds a factor in u128_factor_ecm
    test(
        14983331529730442583904127269819883,
        1,
        1000,
        100000,
        Some(14983331289997141),
    );
    // - z == 0 after stage 1 in ll_ecm_curve
    test(320460058359035439845, 1, 1000, 100000, None);
    // - stage 1 finds a factor in ll_ecm_curve
    test(41887161308582902469, 4, 1000, 100000, Some(5883284989));
}

#[test]
fn u128_factor_ecm_properties() {
    unsigned_gen_var_1::<u128>().test_properties(|n| {
        let result = u128_factor_ecm(n, 1, 1000, 100000, &mut FlintRandomState::new());
        if n >> 64 == 0 || n.even() {
            assert_eq!(result, None);
        }
        if let Some(f) = result {
            assert!(1 < f && f < n);
            assert_eq!(n % f, 0);
        }
    });
}

#[test]
fn test_u64_factor_ecm() {
    // each call uses a newly initialized state
    let test = |n: u64, curves: u64, b1: u64, b2: u64, out: Option<(u64, u8)>| {
        assert_eq!(
            u64_factor_ecm(&mut FlintRandomState::new(), n, curves, b1, b2),
            out
        );
    };
    // - gcd(j, p) == 1 in EcmStageIiTables::new
    // - invertible in EcmWord::select_curve
    // - z2 == 0 in EcmWord::add_points
    // - z0 == 0 in EcmWord::double
    // - z1 == 0 in EcmWord::add_points
    // - bit of k is 1 in EcmWord::ladder
    // - k == 1 in EcmWord::ladder
    // - prime table entry in EcmWord::stage_ii
    test(9, 1, 10, 100, None);
    // - sum reduced by n in EcmWord::add
    // - sig + 7 < n in u64_factor_ecm
    test(9, 4, 100, 10000, None);
    // - gcd == n in EcmWord::select_curve
    test(9, 8, 1000, 10000, None);
    test(15, 1, 10, 100, None);
    // - nontrivial gcd in EcmWord::select_curve
    // - found while selecting curve in u64_factor_ecm
    test(15, 4, 100, 10000, Some((3, 0)));
    test(15, 8, 1000, 10000, Some((3, 0)));
    test(21, 1, 10, 100, Some((3, 0)));
    test(21, 4, 100, 10000, Some((3, 0)));
    test(21, 8, 1000, 10000, Some((3, 0)));
    test(91, 1, 10, 100, Some((7, 0)));
    test(91, 4, 100, 10000, Some((7, 0)));
    test(91, 8, 1000, 10000, Some((7, 0)));
    test(1000036000099, 1, 10, 100, None);
    // - found in stage II in u64_factor_ecm
    test(1000036000099, 4, 100, 10000, Some((1000033, 2)));
    // - factor found in EcmWord::stage_i
    // - found in stage I in u64_factor_ecm
    test(1000036000099, 8, 1000, 10000, Some((1000033, 1)));
    test(1000000006000000007, 1, 10, 100, Some((8927, 2)));
    test(1000000006000000007, 4, 100, 10000, Some((79, 1)));
    test(1000000006000000007, 8, 1000, 10000, Some((79, 1)));
    test(18446182223267758051, 1, 10, 100, None);
    test(18446182223267758051, 4, 100, 10000, Some((97510331, 2)));
    test(18446182223267758051, 8, 1000, 10000, Some((97510331, 1)));
    test(18446744073709551557, 1, 10, 100, None);
    test(18446744073709551557, 4, 100, 10000, None);
    test(18446744073709551557, 8, 1000, 10000, None);
    test(18446744030759878681, 1, 10, 100, None);
    test(18446744030759878681, 4, 100, 10000, None);
    test(18446744030759878681, 8, 1000, 10000, None);
    test(4611686014132420609, 1, 10, 100, None);
    test(4611686014132420609, 4, 100, 10000, Some((2147483647, 2)));
    test(4611686014132420609, 8, 1000, 10000, Some((2147483647, 2)));
    test(91, 1, 1, 100, Some((7, 0)));
    test(91, 2, 2, 10000, Some((7, 0)));
    test(91, 3, 5, 100, Some((7, 0)));
    // - k == 0 in EcmWord::ladder
    // - z0 == 0 in EcmWord::add_points
    test(1000036000099, 1, 1, 100, None);
    test(1000036000099, 2, 2, 10000, None);
    test(1000036000099, 3, 5, 100, None);
    test(1000000006000000007, 1, 1, 100, Some((79, 2)));
    test(1000000006000000007, 2, 2, 10000, None);
    test(1000000006000000007, 3, 5, 100, Some((8927, 2)));
    test(18446182223267758051, 1, 1, 100, None);
    test(18446182223267758051, 2, 2, 10000, None);
    test(18446182223267758051, 3, 5, 100, None);
    // - operands not reduced in EcmWord::mul
    test(1, 1, 10, 100, None);
    test(1, 4, 100, 10000, None);
    test(2, 1, 10, 100, None);
    test(2, 4, 100, 10000, None);
    test(3, 1, 10, 100, None);
    test(3, 4, 100, 10000, None);
    test(4, 1, 10, 100, None);
    test(4, 4, 100, 10000, None);
}

#[test]
fn u64_factor_ecm_properties() {
    unsigned_gen_var_1::<u64>().test_properties(|n| {
        let result = u64_factor_ecm(&mut FlintRandomState::new(), n, 4, 100, 10000);
        if let Some((f, stage)) = result {
            assert!(f > 1);
            assert!(f < n);
            assert_eq!(n % f, 0);
            assert!(stage <= 2);
        }
        assert_eq!(
            u64_factor_ecm(&mut FlintRandomState::new(), n, 4, 100, 10000),
            result
        );
    });
}

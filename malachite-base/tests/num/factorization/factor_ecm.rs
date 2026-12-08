// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::Parity;
use malachite_base::num::factorization::factor::{FlintRandomState, u128_factor_ecm};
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

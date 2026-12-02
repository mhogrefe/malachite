// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::traits::Zero;
use malachite_base::num::modular::traits::{Mod, ModAdd, ModInverse, ModMul, ModPow, ModSub};
use malachite_base::oracle_row;
use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::ecpp::curve_from_j::curve_from_j;
use malachite_nz::test_util::generators::ecpp_curve_from_j_gen;
use std::str::FromStr;

#[test]
fn test_curve_from_j() {
    // values from the demo, checked against FLINT by the oracle
    let test = |j: &str, n: &str, out: &str| {
        let j = Natural::from_str(j).unwrap();
        let n = Natural::from_str(n).unwrap();
        let result = curve_from_j(&j, &n);
        oracle_row!(
            "flint",
            "ecpp_curve_from_j",
            "ecpp_curve_from_j({j}, {n}) = {result:?}"
        );
        assert_eq!(format!("{result:?}"), out);
    };
    // - 1728 - j invertible
    test("2340", "3499", "Some((606, 404))");
    test("4", "11", "Some((7, 1))");
    test("1", "5", "Some((4, 1))");
    // - j = 0
    test("0", "115631", "Some((0, 0))");
    test("0", "13", "Some((0, 0))");
    test("0", "5", "Some((0, 0))");
    // - j = 1728 mod n: 1728 - j not invertible
    test("1728", "14143", "None");
    test("37", "89", "None");
    test("3", "5", "None");
}

#[test]
fn curve_from_j_properties() {
    ecpp_curve_from_j_gen().test_properties(|(j, n)| {
        let result = curve_from_j(&j, &n);
        let t = Natural::from(1728u32).mod_op(&n).mod_sub(&j, &n);
        assert_eq!(result.is_some(), t != 0u32);
        if let Some((a, b)) = result {
            assert!(a < n);
            assert!(b < n);
            // a = 3k, b = 2k
            assert_eq!((&a).mod_add(&a, &n), (&b).mod_add(&b, &n).mod_add(&b, &n));
            // j(E) = 1728 4a^3 / (4a^3 + 27b^2), for a nonsingular curve
            let a3 = (&a)
                .mod_pow(&Natural::from(3u32), &n)
                .mod_mul(Natural::from(4u32), &n);
            let disc = (&b)
                .mod_mul(&b, &n)
                .mod_mul(Natural::from(27u32).mod_op(&n), &n)
                .mod_add(&a3, &n);
            if disc != 0u32 {
                let jj = a3
                    .mod_mul(Natural::from(1728u32).mod_op(&n), &n)
                    .mod_mul(disc.mod_inverse(&n).unwrap(), &n);
                assert_eq!(jj, j);
            } else {
                assert_eq!(j, Natural::ZERO);
            }
        }
    });
}

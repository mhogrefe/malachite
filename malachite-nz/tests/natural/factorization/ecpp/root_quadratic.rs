// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::modular::traits::{ModAdd, ModMul, ModNeg, ModSquare};
use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::ecpp::rng::EcppRng;
use malachite_nz::natural::factorization::ecpp::root_quadratic::root_quadratic;
use malachite_nz::test_util::generators::ecpp_cbrt_mod_gen;
use std::str::FromStr;

#[test]
fn test_root_quadratic() {
    // values from Python
    let test = |c1: &str, c0: &str, n: &str, out: &str| {
        let c1 = Natural::from_str(c1).unwrap();
        let c0 = Natural::from_str(c0).unwrap();
        let n = Natural::from_str(n).unwrap();
        assert_eq!(format!("{:?}", root_quadratic(&c1, &c0, &n)), out);
    };
    // - the discriminant is a square
    test("0", "0", "5", "Some(0)");
    test("0", "1", "5", "Some(3)");
    test("0", "4", "5", "Some(1)");
    test("3", "2", "7", "Some(6)");
    test("2", "1", "7", "Some(6)");
    test("1", "1", "7", "Some(4)");
    test("0", "6", "7", "Some(1)");
    test(
        "18446744073709551626",
        "2",
        "18446744073709551629",
        "Some(2)",
    );
    // - the discriminant is not a square
    test("5", "7", "18446744073709551629", "None");
    test(
        "123456789123456789",
        "987654321987654321",
        "340282366920938463463374607431768211507",
        "None",
    );
    test(
        "1",
        "1",
        "340282366920938463463374607431768211507",
        "Some(172828779363113839002394085820068966165)",
    );
}

#[test]
fn root_quadratic_properties() {
    ecpp_cbrt_mod_gen().test_properties(|(r1, n, seed)| {
        let mut rng = EcppRng::new(seed);
        let r2 = rng.random_mod(&n);
        let c1 = rng.random_mod(&n);
        let c0 = rng.random_mod(&n);
        if let Some(x) = root_quadratic(&c1, &c0, &n) {
            assert!(x < n);
            assert_eq!(
                (&x).mod_square(&n)
                    .mod_add((&c1).mod_mul(&x, &n), &n)
                    .mod_add(&c0, &n),
                0u32
            );
        }
        // (x - r1)(x - r2) always has a root, r1 or r2
        let c1 = (&r1).mod_add(&r2, &n).mod_neg(&n);
        let c0 = (&r1).mod_mul(&r2, &n);
        let x = root_quadratic(&c1, &c0, &n).unwrap();
        assert!(x == r1 || x == r2);
    });
}

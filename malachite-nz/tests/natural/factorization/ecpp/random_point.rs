// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::modular::traits::{ModAdd, ModMul, ModSquare};
use malachite_base::oracle_row;
use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::ecpp::random_point::random_point;
use malachite_nz::natural::factorization::ecpp::rng::EcppRng;
use malachite_nz::test_util::generators::ecpp_random_point_gen;
use std::str::FromStr;

#[test]
fn test_random_point() {
    // values from the demo, checked by the oracle
    let test = |a: &str, b: &str, n: &str, seed: u64, out: &str| {
        let a = Natural::from_str(a).unwrap();
        let b = Natural::from_str(b).unwrap();
        let n = Natural::from_str(n).unwrap();
        let result = random_point(&a, &b, &n, &mut EcppRng::new(seed));
        oracle_row!(
            "flint",
            "ecpp_random_point",
            "ecpp_random_point({a}, {b}, {n}, {seed}) = {result:?}"
        );
        assert_eq!(format!("{result:?}"), out);
    };
    // - a point found
    test("1", "1", "3", 0, "Some((0, 1))");
    test("18", "7", "19", 6144491118988595495, "Some((11, 4))");
    test("4", "5", "7", 427950131632079950, "Some((3, 3))");
    test("0", "0", "3", 0, "Some((1, 1))");
    test("0", "5", "7", 612523636783856318, "Some((5, 2))");
    // - no point found in 200 tries
    test("2", "2", "3", 0, "None");
    test("2", "2", "3", 3147874438823974250, "None");
    test("2", "0", "3", 0, "None");
    test("2", "0", "3", 478452539087837131, "None");
}

#[test]
fn random_point_properties() {
    ecpp_random_point_gen().test_properties(|(a, b, n, seed)| {
        if let Some((x, y)) = random_point(&a, &b, &n, &mut EcppRng::new(seed)) {
            assert!(x < n);
            assert!(y < n);
            let rhs = (&x)
                .mod_square(&n)
                .mod_add(&a, &n)
                .mod_mul(&x, &n)
                .mod_add(&b, &n);
            assert_eq!(y.mod_square(&n), rhs);
        }
    });
}

#[test]
fn test_random_point_composite() {
    // composite n, which the prover does not pass; not checked against FLINT
    let test = |a: &str, b: &str, n: &str, seed: u64, out: &str| {
        let a = Natural::from_str(a).unwrap();
        let b = Natural::from_str(b).unwrap();
        let n = Natural::from_str(n).unwrap();
        let result = random_point(&a, &b, &n, &mut EcppRng::new(seed));
        assert_eq!(format!("{result:?}"), out);
    };
    // - (rhs | n) = 1 but rhs has no square root modulo n
    test("1", "1", "10403", 8, "None");
}
